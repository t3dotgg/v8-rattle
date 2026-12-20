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
pub struct GarbageCollected_D8Console {
    pub _empty: u8,
}

impl GarbageCollected_D8Console {
    // The garbage collector is taking care of reclaiming the object. Also,
    // virtual destructor requires an unambiguous, accessible 'operator delete'.
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void) {}
}
