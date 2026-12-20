// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_inspector::V8Inspector_ManagedChannel;
use crate::include::v8_source_location::SourceLocation;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{V8Console, V8Console_CommandLineAPIScope_Data};

// PersistentBase always refers to the object as const object and defers to
// BasicPersistent on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase {
    pub raw_: *const rt::c_void,
    pub node_: *mut PersistentNode,
}

impl PersistentBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { raw_: std::ptr::null::<rt::c_void>(), node_: std::ptr::null_mut::<PersistentNode>() }
    }

    #[inline]
    pub unsafe fn new_void_ptr(raw: *const rt::c_void) -> Self {
        Self { raw_: raw, node_: std::ptr::null_mut::<PersistentNode>() }
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw_ }

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, value: *const rt::c_void) { (*this).raw_ = value; }

    #[inline]
    pub unsafe fn GetNode(this: *const Self) -> *mut PersistentNode { (*(this as *mut Self)).node_ }

    #[inline]
    pub unsafe fn SetNode(this: *mut Self, node: *mut PersistentNode) { (*this).node_ = node; }

    // Performs a shallow clear which assumes that internal persistent nodes are
    // destroyed elsewhere.
    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        (*(this as *mut Self)).raw_ = std::ptr::null::<rt::c_void>();
        (*(this as *mut Self)).node_ = std::ptr::null_mut::<PersistentNode>();
    }
}

// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_MicrotaskQueue_46a3 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_ConsoleDelegate_0828 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_MicrotaskQueue_8722 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_MicrotaskQueue_1c92 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_MicrotaskQueue_1c92 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_MicrotaskQueue_1c92) {
        BasicPersistent_MicrotaskQueue_1c92::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_V8Console_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Data_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_ManagedChannel_c866 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    // Null-state/sentinel constructors.
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    // Raw value constructors.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut MicrotaskQueue, loc: SourceLocation) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut V8Console_CommandLineAPIScope_Data, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut V8Inspector_ManagedChannel, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    // Move ctor. The heterogeneous move ctor is not supported since e.g.
    // persistent can't reuse persistent node from weak persistent.
    #[inline]
    pub unsafe fn ctor_BasicPersistent_MicrotaskQueue_1c92_ref(this: *mut Self, other: *mut Self, loc: SourceLocation) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    // Move assignment.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return this;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        this
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::include::v8_microtask_queue::MicrotaskQueue,
    ) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut ConsoleDelegate) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn op_assign_MicrotaskQueue_ptr(this: *mut Self, other: *mut MicrotaskQueue) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut V8Console) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    // Historically we allow implicit conversions to T*.
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_MicrotaskQueue_ptr(this: *const Self) -> *mut MicrotaskQueue { Self::Get(this) }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut MicrotaskQueue { Self::Get(this) }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut V8Console { Self::Get(this) }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut V8Console_CommandLineAPIScope_Data { Self::Get(this) }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut V8Inspector_ManagedChannel { Self::Get(this) }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::include::v8_microtask_queue::MicrotaskQueue {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::include::v8_microtask_queue::MicrotaskQueue
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut ConsoleDelegate {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut ConsoleDelegate
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut MicrotaskQueue {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MicrotaskQueue
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut MicrotaskQueue {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MicrotaskQueue
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut V8Console {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut V8Console
    }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut V8Console_CommandLineAPIScope_Data {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut V8Console_CommandLineAPIScope_Data
    }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut V8Inspector_ManagedChannel {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut V8Inspector_ManagedChannel
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_313b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_4897(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_5f88(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_4556(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_f2d3(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_dcd7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7ee9(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut crate::include::v8_microtask_queue::MicrotaskQueue) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_MicrotaskQueue_ptr_MicrotaskQueue_const_25_5f798()
            {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut ConsoleDelegate) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_ConsoleDelegate_ptr_ConsoleDelegate() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut MicrotaskQueue) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_MicrotaskQueue_ptr_MicrotaskQueue_const_25_d186d()
            {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut V8Console) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_V8Console_ptr_V8Console() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::ClearFromGC(this as *const PersistentBase);
        }
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::ClearFromGC(this as *const PersistentBase);
        }
    }
}

impl BasicPersistent_MicrotaskQueue_46a3 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::include::v8_microtask_queue::MicrotaskQueue {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::include::v8_microtask_queue::MicrotaskQueue
    }
}

impl BasicPersistent_ConsoleDelegate_0828 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut ConsoleDelegate {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut ConsoleDelegate
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut MicrotaskQueue {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MicrotaskQueue
    }
}

impl BasicPersistent_MicrotaskQueue_1c92 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut MicrotaskQueue {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MicrotaskQueue
    }
}

impl BasicPersistent_V8Console_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut V8Console {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut V8Console
    }
}

impl BasicPersistent_Data_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut V8Console_CommandLineAPIScope_Data {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut V8Console_CommandLineAPIScope_Data
    }
}

impl BasicPersistent_ManagedChannel_c866 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut V8Inspector_ManagedChannel {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut V8Inspector_ManagedChannel
    }
}
