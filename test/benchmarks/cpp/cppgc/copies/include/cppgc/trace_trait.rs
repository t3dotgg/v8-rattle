// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitFromInnerAddressImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::Holder;

// *
// Trait specifying how the garbage collector processes an object of type T.
//
// Advanced users may override handling by creating a specialization for their
// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_TreeNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Holder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Mixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_TinyObject {
    pub _empty: u8,
}

impl TraceTraitBase_TreeNode {
    // *
    // Accessor for retrieving a TraceDescriptor to process an object of type T.
    //
    // \param self The object to be processed.
    // \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_TreeNode_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithMixin {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithMixin_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Holder {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Holder_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Mixin {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Mixin_1::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_TreeNode {
    // *
    // Function invoking the tracing for an object of type T.
    //
    // \param visitor The visitor to dispatch to.
    // \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        TreeNode::Trace(self_ as *const TreeNode, visitor);
    }
}

impl TraceTraitBase_GCedWithMixin {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Holder {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder::Trace(self_ as *const Holder, visitor);
    }
}

impl TraceTraitBase_LargeObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_TinyObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_TreeNode_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithMixin_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Holder_0 {
    pub _empty: u8,
}

impl TraceTraitImpl_TreeNode_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_TreeNode::Trace) }
    }
}

impl TraceTraitImpl_GCedWithMixin_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithMixin::Trace) }
    }
}

impl TraceTraitImpl_Holder_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Holder::Trace) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Mixin_1 {
    pub _empty: u8,
}

impl TraceTraitImpl_Mixin_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}
