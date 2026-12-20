// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/garbage-collected.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::visitor::Visitor;

/// Base class for managed objects. Only descendent types of `GarbageCollected`
/// can be constructed using `MakeGarbageCollected()`. Must be inherited from as
/// left-most base class.
///
/// Types inheriting from GarbageCollected must provide a method of
/// signature `void Trace(cppgc::Visitor*) const` that dispatchs all managed
/// pointers to the visitor and delegates to garbage-collected base classes.
/// The method must be virtual if the type is not directly a child of
/// GarbageCollected and marked as final.
///
/// \code
/// // Example using final class.
/// class FinalType final : public GarbageCollected<FinalType> {
/// public:
///  void Trace(cppgc::Visitor* visitor) const {
///    // Dispatch using visitor->Trace(...);
///  }
/// };
///
/// // Example using non-final base class.
/// class NonFinalBase : public GarbageCollected<NonFinalBase> {
/// public:
///  virtual void Trace(cppgc::Visitor*) const {}
/// };
///
/// class FinalChild final : public NonFinalBase {
/// public:
///  void Trace(cppgc::Visitor* visitor) const final {
///    // Dispatch using visitor->Trace(...);
///    NonFinalBase::Trace(visitor);
///  }
/// };
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollected<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> GarbageCollected<T> {
    /// The garbage collector is taking care of reclaiming the object. Also,
    /// virtual destructor requires an unambiguous, accessible 'operator delete'.
    #[inline]
    pub unsafe fn operator_delete(p1: *mut rt::c_void) {}
}

/// Base class for managed mixin objects. Such objects cannot be constructed
/// directly but must be mixed into the inheritance hierarchy of a
/// GarbageCollected object.
///
/// Types inheriting from GarbageCollectedMixin must override a virtual method
/// of signature `void Trace(cppgc::Visitor*) const` that dispatchs all managed
/// pointers to the visitor and delegates to base classes.
///
/// \code
/// class Mixin : public GarbageCollectedMixin {
/// public:
///  void Trace(cppgc::Visitor* visitor) const override {
///    // Dispatch using visitor->Trace(...);
///  }
/// };
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedMixin {
    pub vptr: *const rt::Table,
}

impl GarbageCollectedMixin {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(GARBAGE_COLLECTED_MIXIN_VTABLE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_trace(this: *const Self, p1: *mut Visitor) {
        ((**(this as *const *const GarbageCollectedMixinVtable)).trace)(this, p1)
    }

    /// This Trace method must be overriden by objects inheriting from
    /// GarbageCollectedMixin.
    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedMixinVtable {
    pub trace: unsafe fn(*const GarbageCollectedMixin, *mut Visitor),
}

#[cfg(not(feature = "libv8.so"))]
pub static GARBAGE_COLLECTED_MIXIN_VTABLE: rt::Const<(rt::VTable<GarbageCollectedMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GarbageCollectedMixinVtable { trace: GarbageCollectedMixin::trace },
    },));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/garbage_collected.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
