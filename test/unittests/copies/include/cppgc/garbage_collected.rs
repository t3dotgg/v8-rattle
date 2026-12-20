// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/garbage-collected.h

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
pub struct GarbageCollected_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_131072 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCed_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_SimpleGCedBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_BaseWithoutName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_CompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected_GCedWithWeakMember {
    pub _empty: u8,
}

impl GarbageCollected_ClassWithName {
    // The garbage collector is taking care of reclaiming the object. Also,
    // virtual destructor requires an unambiguous, accessible 'operator delete'.
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_LargeFinalizable {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_NormalFinalizable {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_128 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_131072 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_1 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_240 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_256 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_32 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_64 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCed_8 {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_SimpleGCedBase {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_SuperClass {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_ConsoleImpl {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_BaseWithoutName {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCedWithDynamicName {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_WrappedContext {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_CompactableGCed {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}

impl GarbageCollected_GCedWithWeakMember {
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}
