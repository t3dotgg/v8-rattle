// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::New;
use crate::include::v8_util::ClearWeak;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::NewWithIsolate;
use crate::src::api::api::{
    annotate_strong_retainer, clear_weak, dispose_global, eternalize, globalize_reference, make_weak, make_weak_usize,
    move_global_reference,
};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_api::WeakCallbackDataType;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;

/// Eternal handles are set-once handles that live for the lifetime of the
/// isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Eternal<T> {
    pub base: IndirectHandleBase,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] Eternal<T>, base: IndirectHandleBase);

impl<T: Copy> Eternal<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: PhantomData } }

    /// Constructor for handling automatic up casting.
    #[inline(always)]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, handle: Local<T>) {
        *self.p().cast::<IndirectHandleBase>().m() = IndirectHandleBase::new();
        self.set(isolate, handle);
    }

    /// Can only be safely called if already set.
    #[inline(always)]
    pub unsafe fn get(&self, isolate: Ptr<Isolate>) -> Local<T> {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local::from_slot(*self.slot())
    }

    #[inline]
    pub unsafe fn set<S: Copy>(&self, isolate: Ptr<Isolate>, handle: Local<S>) {
        *self.slot_mut().m() = eternalize(isolate, handle.unsafe_as::<Value>().deref());
    }
}

/// An object reference that is independent of any handle scope.  Where
/// a Local handle only lives as long as the HandleScope in which it was
/// allocated, a PersistentBase handle remains valid until it is explicitly
/// disposed using Reset().
///
/// A persistent handle contains a reference to a storage cell within
/// the V8 engine which holds an object value and which is updated by
/// the garbage collector whenever the object is moved.  A new storage
/// cell can be created using the constructor or PersistentBase::Reset and
/// existing handles can be disposed using PersistentBase::Reset.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase<T> {
    pub base: IndirectHandleBase,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] PersistentBase<T>, base: IndirectHandleBase);

impl<T: Copy> PersistentBase<T> {
    #[inline(always)]
    pub unsafe fn get(&self, isolate: Ptr<Isolate>) -> Local<T> { Local::make_persistent_base(isolate, self.p()) }

    #[inline(always)]
    pub unsafe fn eq(&self, that: Ptr<Self>) -> bool {
        HandleHelper::equal_handles_persistent_base_persistent_base(self.p(), that)
    }

    #[inline(always)]
    pub unsafe fn eq_local(&self, that: Ptr<Local<T>>) -> bool { HandleHelper::equal_handles_local(self.p(), that) }

    #[inline(always)]
    pub unsafe fn ne_local(&self, that: Ptr<Local<T>>) -> bool { !self.eq_local(that) }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn with_location(location: Ptr<usize>) -> Self {
        Self { base: IndirectHandleBase::with_location(location), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn make(isolate: Ptr<Isolate>, that: Ptr<T>) -> Ptr<usize> {
        if ValueHelper::is_empty(that) {
            return Ptr::null();
        }
        globalize_reference(isolate.cast(), ValueHelper::value_as_address(that))
    }

    /// Returns true if the handle's reference is weak.
    #[inline(always)]
    pub unsafe fn is_weak(&self) -> bool {
        if self.is_empty() {
            return false;
        }
        Internals::get_node_state(*self.slot()) as i32 == Internals::NODE_STATE_IS_WEAK_VALUE
    }

    /// If non-empty, destroy the underlying storage cell
    /// is_empty() will return true after this call.
    #[inline(always)]
    pub unsafe fn reset(&self) {
        if self.is_empty() {
            return;
        }
        dispose_global(*self.slot_mut());
        self.clear();
    }

    /// If non-empty, destroy the underlying storage cell
    /// and create a new one with the contents of other if other is non empty
    #[inline(always)]
    pub unsafe fn reset_with_isolate(&self, isolate: Ptr<Isolate>, other: Ptr<Local<T>>) {
        self.reset();
        if other.base.is_empty() {
            return;
        }
        *self.slot_mut().m() = Self::make(isolate, (*other).deref());
    }

    #[inline(always)]
    pub unsafe fn reset_with_isolate_2<S: Copy>(&self, isolate: Ptr<Isolate>, other: Ptr<Local<S>>) {
        self.reset();
        if other.base.is_empty() {
            return;
        }
        *self.slot_mut().m() = Self::make(isolate, (*other).deref().cast());
    }

    /// If non-empty, destroy the underlying storage cell
    /// and create a new one with the contents of other if other is non empty
    #[inline(always)]
    pub unsafe fn reset_with_isolate_persistent_base(&self, isolate: Ptr<Isolate>, other: Ptr<Self>) {
        self.reset();
        if other.is_empty() {
            return;
        }
        *self.slot_mut().m() = Self::make(isolate, other.value::<T>());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Install a finalization callback on this object.
    /// NOTE: There is no guarantee as to *when* or even *if* the callback is
    /// invoked. The invocation is performed solely on a best effort basis.
    /// As always, GC-based finalization should *not* be relied upon for any
    /// critical form of resource management!
    ///
    /// The callback is supposed to reset the handle. No further V8 API may be
    /// called in this callback. In case additional work involving V8 needs to be
    /// done, a second callback can be scheduled using
    /// WeakCallbackInfo<void>::set_second_pass_callback.
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter<P: Copy>(
        &self,
        parameter: Ptr<P>,
        callback: Option<unsafe fn(*const WeakCallbackInfo<P>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(*self.slot_mut(), parameter.cast(), rt::bit_cast(callback), type_);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter_void(
        &self,
        parameter: Ptr<rt::c_void>,
        callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(*self.slot_mut(), parameter, callback, type_);
    }

    /// Turns this handle into a weak phantom handle without finalization callback.
    /// The handle will be reset automatically when the garbage collector detects
    /// that the object is no longer reachable.
    #[inline(always)]
    pub unsafe fn set_weak(&self) { make_weak(self.slot_mut()); }

    #[inline(always)]
    pub unsafe fn clear_weak(&self) -> Ptr<rt::c_void> { clear_weak(*self.slot_mut()) }

    /// Annotates the strong handle with the given label, which is then used by the
    /// heap snapshot generator as a name of the edge from the root to the handle.
    /// The function does not take ownership of the label and assumes that the
    /// label is valid as long as the handle is valid.
    #[inline(always)]
    pub unsafe fn annotate_strong_retainer(&self, label: Ptr<i8>) { annotate_strong_retainer(*self.slot_mut(), label); }

    /// Assigns a wrapper class ID to the handle.
    #[inline(always)]
    pub unsafe fn set_wrapper_class_id(&self, class_id: u16) {
        if self.is_empty() {
            return;
        }
        let addr = (*self.slot_mut()).cast::<u8>().offset(Internals::NODE_CLASS_ID_OFFSET as isize);
        *addr.cast::<u16>().m() = class_id;
    }
}

/// Default traits for Persistent. This class does not allow
/// use of the copy constructor or assignment operator.
/// At present RESET_IN_DESTRUCTOR is not set, but that will change in a future
/// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub const RESET_IN_DESTRUCTOR: bool = false;

/// A PersistentBase which allows copy and assignment.
///
/// Copy, assignment and destructor behavior is controlled by the traits
/// class M.
///
/// CAVEAT: Persistent objects do not have proper destruction behavior by default
/// and as such will leak the object without explicit clear. Consider using
/// `v8::Global` instead which has proper destruction and move semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Persistent<T> {
    pub base: PersistentBase<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] Persistent<T>, base: PersistentBase<T>);

impl<T: Copy> Persistent<T> {
    /// A Persistent with no storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::new(), _of: PhantomData } }

    /// Construct a Persistent from a Local with automatic up casting.
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn with_isolate(isolate: Ptr<Isolate>, that: Local<T>) -> Self {
        Self {
            base: PersistentBase::with_location(PersistentBase::make(isolate, that.base.value::<T>())),
            _of: PhantomData,
        }
    }

    /// The destructor will dispose the Persistent based on the
    /// RESET_IN_DESTRUCTOR flags in the traits class.  Since not calling dispose
    /// can result in a memory leak, it is recommended to always set this flag.
    #[inline(always)]
    pub unsafe fn destroy(&self) {
        if RESET_IN_DESTRUCTOR {
            self.reset();
        }
    }
}

impl<T: Copy> rt::Destroy for Persistent<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent<T>) { Persistent::<T>::destroy(&*this) }
}

/// A PersistentBase which has move semantics.
///
/// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global<T> {
    pub base: PersistentBase<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] Global<T>, base: PersistentBase<T>);

impl<T: Copy> Global<T> {
    /// A Global with no storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::new(), _of: PhantomData } }

    /// Construct a Global from a Local with automatic up casting.
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn with_isolate(isolate: Ptr<Isolate>, that: Local<T>) -> Self {
        Self {
            base: PersistentBase::with_location(PersistentBase::make(isolate, that.base.value::<T>())),
            _of: PhantomData,
        }
    }

    /// Construct a Global from a PersistentBase with automatic up casting.
    /// When the Persistent is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn with_isolate_persistent_base(isolate: Ptr<Isolate>, that: Ptr<PersistentBase<T>>) -> Self {
        Self { base: PersistentBase::with_location(PersistentBase::make(isolate, that.value::<T>())), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn destroy(&self) { self.reset(); }

    /// Pass allows returning uniques from functions, etc.
    #[inline]
    pub unsafe fn pass(&self, ret: Ptr<Self>) { ret.construct_move(self.p()); }

    /// Move constructor.
    #[inline(always)]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<PersistentBase<T>>().m() = PersistentBase::with_location(*other.slot_mut());
        if !other.is_empty() {
            move_global_reference(other.slot_mut(), self.slot_mut());
            other.clear();
        }
    }

    /// Move via assignment.
    #[inline(always)]
    pub unsafe fn assign(&self, rhs: Ptr<Self>) -> Ptr<Self> {
        if self.p() != rhs {
            self.reset();
            if !rhs.is_empty() {
                *self.slot_mut().m() = *rhs.slot_mut();
                move_global_reference(rhs.slot_mut(), self.slot_mut());
                rhs.clear();
            }
        }
        self.p()
    }
}

impl<T: Copy> rt::Destroy for Global<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global<T>) { Global::<T>::destroy(&*this) }
}

impl<T: Copy> New for Global<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Global::<T>::new() }
}

impl<T: Copy> NewWithIsolate<Ptr<Isolate>, Local<T>, T> for Global<T> {
    #[inline(always)]
    unsafe fn new(isolate: Ptr<Isolate>, that: Local<T>) -> Self { Global::<T>::with_isolate(isolate, that) }
}

/// Interface for iterating through all the persistent handles in the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl PersistentHandleVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PERSISTENT_HANDLE_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_persistent_handle(&self, value: Ptr<Persistent<Value>>, class_id: u16) {
        ((*self.p().cast::<Ptr<PersistentHandleVisitorVtable>>()).visit_persistent_handle)(
            self.p().raw(),
            value.raw(),
            class_id,
        )
    }

    #[inline]
    pub unsafe fn visit_persistent_handle(&self, value: Ptr<Persistent<Value>>, class_id: u16) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitorVtable {
    pub destroy: unsafe fn(*mut PersistentHandleVisitor),
    pub delete: unsafe fn(*mut PersistentHandleVisitor),
    pub visit_persistent_handle: unsafe fn(*mut PersistentHandleVisitor, *mut Persistent<Value>, u16),
}

#[cfg(not(feature = "libv8.so"))]
pub static PERSISTENT_HANDLE_VISITOR_VTABLE: rt::Const<(rt::VTable<PersistentHandleVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentHandleVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_persistent_handle: |p0, p1, p2| unsafe { (*p0).visit_persistent_handle(Ptr::new(p1), p2) },
        },
    },));

#[cfg(feature = "cctest")]
rt::forward!(PersistentBase<Object> as ClearWeak<WeakCallbackDataType, WeakCallbackDataType>: clear_weak(&self) -> Ptr<WeakCallbackDataType> = Self::clear_weak_weak_callback_data_type);

impl<T: Copy> ClearWeak<rt::c_void, ()> for PersistentBase<T> {
    #[inline(always)]
    unsafe fn clear_weak(&self) -> Ptr<rt::c_void> { PersistentBase::<T>::clear_weak(self) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_persistent_handle.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
