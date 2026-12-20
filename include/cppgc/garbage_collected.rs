// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/garbage-collected.h

use crate::include::cppgc::visitor::Visitor;

// *
// Base class for managed objects. Only descendent types of `GarbageCollected`
// can be constructed using `MakeGarbageCollected()`. Must be inherited from as
// left-most base class.
//
// Types inheriting from GarbageCollected must provide a method of
// signature `void Trace(cppgc::Visitor*) const` that dispatchs all managed
// pointers to the visitor and delegates to garbage-collected base classes.
// The method must be virtual if the type is not directly a child of
// GarbageCollected and marked as final.
//
// \code
// // Example using final class.
// class FinalType final : public GarbageCollected<FinalType> {
// public:
//  void Trace(cppgc::Visitor* visitor) const {
//    // Dispatch using visitor->Trace(...);
//  }
// };
//
// // Example using non-final base class.
// class NonFinalBase : public GarbageCollected<NonFinalBase> {
// public:
//  virtual void Trace(cppgc::Visitor*) const {}
// };
//
// class FinalChild final : public NonFinalBase {
// public:
//  void Trace(cppgc::Visitor* visitor) const final {
//    // Dispatch using visitor->Trace(...);
//    NonFinalBase::Trace(visitor);
//  }
// };
// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_MicrotaskQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_Wrappable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_V8Console {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_ManagedChannel {
    pub _empty: u8,
}

pub static GarbageCollected_MicrotaskQueue_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N5cppgc16GarbageCollectedIN2v814MicrotaskQueueEEE"));

pub static GarbageCollected_Wrappable_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N5cppgc16GarbageCollectedIN2v86Object9WrappableEEE"));

impl GarbageCollected_MicrotaskQueue {
    // The garbage collector is taking care of reclaiming the object. Also,
    // virtual destructor requires an unambiguous, accessible 'operator delete'.
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_Wrappable {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_V8Console {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_ManagedChannel {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

// *
// Base class for managed mixin objects. Such objects cannot be constructed
// directly but must be mixed into the inheritance hierarchy of a
// GarbageCollected object.
//
// Types inheriting from GarbageCollectedMixin must override a virtual method
// of signature `void Trace(cppgc::Visitor*) const` that dispatchs all managed
// pointers to the visitor and delegates to base classes.
//
// \code
// class Mixin : public GarbageCollectedMixin {
// public:
//  void Trace(cppgc::Visitor* visitor) const override {
//    // Dispatch using visitor->Trace(...);
//  }
// };
// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedMixin_vtable {
    pub Trace: unsafe fn(*const GarbageCollectedMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedMixin {
    pub vptr: *const rt::Table,
}

pub static GarbageCollectedMixin_VTABLE: rt::Const<(rt::VTable<GarbageCollectedMixin_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GarbageCollectedMixin_vtable { Trace: GarbageCollectedMixin::Trace },
    },));

impl GarbageCollectedMixin {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GarbageCollectedMixin_VTABLE.0.0.slots as *const rt::Table } }

    // *
    // This Trace method must be overriden by objects inheriting from
    // GarbageCollectedMixin.
    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}
