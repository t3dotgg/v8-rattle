// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Destroy, New};
use crate::include::v8_util::ClearWeak;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::NewWithIsolate;
use crate::src::api::api::{
    annotate_strong_retainer, clear_weak, dispose_global, eternalize, globalize_reference, make_weak, make_weak_usize,
    move_global_reference,
};
use crate::src::execution::isolate;
use crate::src::heap::memory_pool::ConstructMove;
use crate::test_::unittests::heap::heap_utils::Get;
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Eternal<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: std::marker::PhantomData } }

    /// Constructor for handling automatic up casting.
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, handle: Local<T>) {
        *(this as *mut IndirectHandleBase) = IndirectHandleBase::new();
        Self::set::<T>(this, isolate, handle);
    }

    /// Can only be safely called if already set.
    #[inline(always)]
    pub unsafe fn get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local::from_slot(*IndirectHandleBase::slot(this as *const IndirectHandleBase))
    }

    #[inline]
    pub unsafe fn set<S: Copy>(this: *mut Self, isolate: *mut Isolate, handle: Local<S>) {
        *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase) =
            eternalize(isolate, Local::<Value>::deref(&Local::<S>::unsafe_as::<Value>(&raw const handle)));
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> PersistentBase<T> {
    #[inline(always)]
    pub unsafe fn get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        Local::<T>::make_persistent_base(isolate, this)
    }

    #[inline(always)]
    pub unsafe fn eq(this: *const Self, that: *const Self) -> bool {
        HandleHelper::equal_handles_persistent_base_persistent_base::<T>(this, that)
    }

    #[inline(always)]
    pub unsafe fn eq_local(this: *const Self, that: *const Local<T>) -> bool {
        HandleHelper::equal_handles_local::<T>(this, that)
    }

    #[inline(always)]
    pub unsafe fn ne_local(this: *const Self, that: *const Local<T>) -> bool { !Self::eq_local(this, that) }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn with_location(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::with_location(location), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn make(isolate: *mut Isolate, that: *mut T) -> *mut usize {
        if ValueHelper::is_empty::<T>(that) {
            return std::ptr::null_mut::<usize>();
        }
        globalize_reference(isolate as *mut isolate::Isolate, ValueHelper::value_as_address::<T>(that))
    }

    /// Returns true if the handle's reference is weak.
    #[inline(always)]
    pub unsafe fn is_weak(this: *const Self) -> bool {
        if (*this).base.is_empty() {
            return false;
        }
        Internals::get_node_state(*IndirectHandleBase::slot(this as *const IndirectHandleBase)) as i32
            == Internals::NODE_STATE_IS_WEAK_VALUE
    }

    /// If non-empty, destroy the underlying storage cell
    /// IsEmpty() will return true after this call.
    #[inline(always)]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).base.is_empty() {
            return;
        }
        dispose_global(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase));
        IndirectHandleBase::clear(this as *mut IndirectHandleBase);
    }

    /// If non-empty, destroy the underlying storage cell
    /// and create a new one with the contents of other if other is non empty
    #[inline(always)]
    pub unsafe fn reset_with_isolate(this: *mut Self, isolate: *mut Isolate, other: *const Local<T>) {
        Self::reset(this);
        if (*other).base.base.is_empty() {
            return;
        }
        *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase) = Self::make(isolate, Local::<T>::deref(other));
    }

    #[inline(always)]
    pub unsafe fn reset_with_isolate_2<S: Copy>(this: *mut Self, isolate: *mut Isolate, other: *const Local<S>) {
        Self::reset(this);
        if (*other).base.base.is_empty() {
            return;
        }
        *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase) =
            Self::make(isolate, Local::<S>::deref(other) as *mut T);
    }

    /// If non-empty, destroy the underlying storage cell
    /// and create a new one with the contents of other if other is non empty
    #[inline(always)]
    pub unsafe fn reset_with_isolate_persistent_base(this: *mut Self, isolate: *mut Isolate, other: *const Self) {
        Self::reset(this);
        if (*other).base.is_empty() {
            return;
        }
        *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase) =
            Self::make(isolate, IndirectHandleBase::value::<T>(other as *const IndirectHandleBase));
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
        this: *mut Self,
        parameter: *mut P,
        callback: Option<unsafe fn(*const WeakCallbackInfo<P>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(
            *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase), parameter, callback, type_);
    }

    /// Turns this handle into a weak phantom handle without finalization callback.
    /// The handle will be reset automatically when the garbage collector detects
    /// that the object is no longer reachable.
    #[inline(always)]
    pub unsafe fn set_weak(this: *mut Self) {
        make_weak(IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase));
    }

    #[inline(always)]
    pub unsafe fn clear_weak(this: *mut Self) -> *mut rt::c_void {
        clear_weak(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase))
    }

    /// Annotates the strong handle with the given label, which is then used by the
    /// heap snapshot generator as a name of the edge from the root to the handle.
    /// The function does not take ownership of the label and assumes that the
    /// label is valid as long as the handle is valid.
    #[inline(always)]
    pub unsafe fn annotate_strong_retainer(this: *mut Self, label: *const i8) {
        annotate_strong_retainer(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase), label);
    }

    /// Assigns a wrapper class ID to the handle.
    #[inline(always)]
    pub unsafe fn set_wrapper_class_id(this: *mut Self, class_id: u16) {
        if (*this).base.is_empty() {
            return;
        }
        let addr = (*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase) as *mut u8)
            .offset(Internals::NODE_CLASS_ID_OFFSET as isize);
        *(addr as *mut u16) = class_id;
    }
}

impl<T: Copy> Get<T> for PersistentBase<T> {
    #[inline(always)]
    unsafe fn get(this: *const Self, isolate: *mut Isolate) -> Local<T> { PersistentBase::<T>::get(this, isolate) }
}

/// Default traits for Persistent. This class does not allow
/// use of the copy constructor or assignment operator.
/// At present RESET_IN_DESTRUCTOR is not set, but that will change in a future
/// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Persistent<T> {
    /// A Persistent with no storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::<T>::new(), _of: std::marker::PhantomData } }

    /// Construct a Persistent from a Local with automatic up casting.
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn with_isolate(isolate: *mut Isolate, that: Local<T>) -> Self {
        Self {
            base: PersistentBase::<T>::with_location(PersistentBase::<T>::make(
                isolate,
                IndirectHandleBase::value::<T>(&raw const that.base.base),
            )),
            _of: std::marker::PhantomData,
        }
    }

    /// The destructor will dispose the Persistent based on the
    /// RESET_IN_DESTRUCTOR flags in the traits class.  Since not calling dispose
    /// can result in a memory leak, it is recommended to always set this flag.
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        if RESET_IN_DESTRUCTOR {
            PersistentBase::<T>::reset(this as *mut PersistentBase<T>);
        }
    }
}

impl<T: Copy> rt::Destroy for Persistent<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent<T>) { Persistent::<T>::destroy(this) }
}

/// A PersistentBase which has move semantics.
///
/// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global<T> {
    pub base: PersistentBase<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Global<T> {
    /// A Global with no storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::<T>::new(), _of: std::marker::PhantomData } }

    /// Construct a Global from a Local with automatic up casting.
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn with_isolate(isolate: *mut Isolate, that: Local<T>) -> Self {
        Self {
            base: PersistentBase::<T>::with_location(PersistentBase::<T>::make(
                isolate,
                IndirectHandleBase::value::<T>(&raw const that.base.base),
            )),
            _of: std::marker::PhantomData,
        }
    }

    /// Construct a Global from a PersistentBase with automatic up casting.
    /// When the Persistent is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn with_isolate_persistent_base(isolate: *mut Isolate, that: *const PersistentBase<T>) -> Self {
        Self {
            base: PersistentBase::<T>::with_location(PersistentBase::<T>::make(
                isolate,
                IndirectHandleBase::value::<T>(that as *const IndirectHandleBase),
            )),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) { PersistentBase::<T>::reset(this as *mut PersistentBase<T>); }

    /// Pass allows returning uniques from functions, etc.
    #[inline]
    pub unsafe fn pass(ret: *mut Self, this: *mut Self) { Self::construct_move(ret, this); }

    /// Move constructor.
    #[inline(always)]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase<T>) =
            PersistentBase::<T>::with_location(*IndirectHandleBase::slot_mut(&raw mut (*other).base.base));
        if !(*other).base.base.is_empty() {
            move_global_reference(
                IndirectHandleBase::slot_mut(&raw mut (*other).base.base),
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base),
            );
            IndirectHandleBase::clear(&raw mut (*other).base.base);
        }
    }

    /// Move via assignment.
    #[inline(always)]
    pub unsafe fn assign(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase::<T>::reset(this as *mut PersistentBase<T>);
            if !(*rhs).base.base.is_empty() {
                *IndirectHandleBase::slot_mut(&raw mut (*this).base.base) =
                    *IndirectHandleBase::slot_mut(&raw mut (*rhs).base.base);
                move_global_reference(
                    IndirectHandleBase::slot_mut(&raw mut (*rhs).base.base),
                    IndirectHandleBase::slot_mut(&raw mut (*this).base.base),
                );
                IndirectHandleBase::clear(&raw mut (*rhs).base.base);
            }
        }
        this
    }
}

impl<T: Copy> rt::Destroy for Global<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global<T>) { Global::<T>::destroy(this) }
}

impl<T: Copy> New for Global<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Global::<T>::new() }
}

impl<T: Copy> NewWithIsolate<*mut Isolate, Local<T>, T> for Global<T> {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, that: Local<T>) -> Self { Global::<T>::with_isolate(isolate, that) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for Global<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Global::<T>::destroy(this) }
}

/// Interface for iterating through all the persistent handles in the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitor {
    pub vptr: *const rt::Table,
}

impl PersistentHandleVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PERSISTENT_HANDLE_VISITOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_persistent_handle(this: *mut Self, value: *mut Persistent<Value>, class_id: u16) {
        ((**(this as *const *const PersistentHandleVisitorVtable)).visit_persistent_handle)(this, value, class_id)
    }

    #[inline]
    pub unsafe fn visit_persistent_handle(this: *mut Self, value: *mut Persistent<Value>, class_id: u16) {}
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
        type_info: std::ptr::null(),
        slots: PersistentHandleVisitorVtable {
            destroy: PersistentHandleVisitor::destroy,
            delete: |p0| unsafe {
                PersistentHandleVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_persistent_handle: PersistentHandleVisitor::visit_persistent_handle,
        },
    },));

#[cfg(feature = "cctest")]
rt::forward!(PersistentBase<Object> as ClearWeak<WeakCallbackDataType, WeakCallbackDataType>: clear_weak(this: *mut Self) -> *mut WeakCallbackDataType = PersistentBase::<Object>::clear_weak_weak_callback_data_type);

impl<T: Copy> ClearWeak<rt::c_void, ()> for PersistentBase<T> {
    #[inline(always)]
    unsafe fn clear_weak(this: *mut Self) -> *mut rt::c_void { PersistentBase::<T>::clear_weak(this) }
}

impl<T: Copy> ConstructMove<*mut Global<T>, 0, (), (), (), (), (), (), (), (), (), ()> for Global<T> {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { Global::<T>::construct_move(this, other) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_persistent_handle.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
