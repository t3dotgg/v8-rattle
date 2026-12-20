// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::src::api::api::{
    AnnotateStrongRetainer, ClearWeak, DisposeGlobal, Eternalize, GlobalizeReference, MakeWeak, MakeWeak_usize_ptr,
    MoveGlobalReference,
};

/// *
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

    /// *
    /// Constructor for handling automatic up casting.
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, handle: Local<T>) {
        *(this as *mut IndirectHandleBase) = IndirectHandleBase::new();
        Self::Set::<T>(this, isolate, handle);
    }

    /// Can only be safely called if already set.
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        // The eternal handle will never go away, so as with the roots, we don't
        // even need to open a handle.
        Local::<T>::FromSlot(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase))
    }

    #[inline]
    pub unsafe fn Set<S: Copy>(this: *mut Self, isolate: *mut Isolate, handle: Local<S>) {
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Eternalize(isolate, Local::<Value>::op_deref(&Local::<S>::UnsafeAs::<Value>(&raw const handle)));
    }
}

/// *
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase<T> {
    pub base: IndirectHandleBase,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> PersistentBase<T> {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        Local::<T>::v8_New_Isolate_ptr_T_4951b(isolate, this)
    }

    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, that: *const Self) -> bool {
        HandleHelper::internal_EqualHandles_T_T_1881_5db53::<T>(this, that)
    }

    #[inline(always)]
    pub unsafe fn op_eq_125(this: *const Self, that: *const Local<T>) -> bool {
        HandleHelper::internal_EqualHandles_T_T_1881_aa173::<T>(this, that)
    }

    #[inline(always)]
    pub unsafe fn op_ne(this: *const Self, that: *const Local<T>) -> bool { !Self::op_eq_125(this, that) }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut T) -> *mut usize {
        if ValueHelper::IsEmpty::<T>(that) {
            return std::ptr::null_mut::<usize>();
        }
        GlobalizeReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress::<T>(that),
        )
    }

    /// * Returns true if the handle's reference is weak.
    #[inline(always)]
    pub unsafe fn IsWeak(this: *const Self) -> bool {
        if (*this).base.IsEmpty() {
            return false;
        }
        Internals::GetNodeState(*IndirectHandleBase::slot_const(this as *const IndirectHandleBase)) as i32
            == Internals::kNodeStateIsWeakValue
    }

    /// *
    /// If non-empty, destroy the underlying storage cell
    /// IsEmpty() will return true after this call.
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeGlobal(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        IndirectHandleBase::Clear(this as *mut IndirectHandleBase);
    }

    /// *
    /// If non-empty, destroy the underlying storage cell
    /// and create a new one with the contents of other if other is non empty
    #[inline(always)]
    pub unsafe fn v8_Reset_Isolate_ptr_T_465_379b9(this: *mut Self, isolate: *mut Isolate, other: *const Local<T>) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) = Self::New(isolate, Local::<T>::op_deref(other));
    }

    #[inline(always)]
    pub unsafe fn v8_Reset_Isolate_ptr_T_465_82bdb<S: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        other: *const Local<S>,
    ) {
        Self::Reset(this);
        if (*other).base.base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, Local::<S>::op_deref(other) as *mut T);
    }

    /// *
    /// If non-empty, destroy the underlying storage cell
    /// and create a new one with the contents of other if other is non empty
    #[inline(always)]
    pub unsafe fn Reset_Isolate_ptr_T_478(this: *mut Self, isolate: *mut Isolate, other: *const Self) {
        Self::Reset(this);
        if (*other).base.IsEmpty() {
            return;
        }
        *IndirectHandleBase::slot(this as *mut IndirectHandleBase) =
            Self::New(isolate, IndirectHandleBase::value::<T>(other as *const IndirectHandleBase));
    }

    /// *
    /// Install a finalization callback on this object.
    /// NOTE: There is no guarantee as to *when* or even *if* the callback is
    /// invoked. The invocation is performed solely on a best effort basis.
    /// As always, GC-based finalization should *not* be relied upon for any
    /// critical form of resource management!
    ///
    /// The callback is supposed to reset the handle. No further V8 API may be
    /// called in this callback. In case additional work involving V8 needs to be
    /// done, a second callback can be scheduled using
    /// WeakCallbackInfo<void>::SetSecondPassCallback.
    #[inline(always)]
    pub unsafe fn SetWeak_T<P: Copy>(
        this: *mut Self,
        parameter: *mut P,
        callback: Option<unsafe fn(*const WeakCallbackInfo<P, P>)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn SetWeak_void_ptr(
        this: *mut Self,
        parameter: *mut rt::c_void,
        callback: Option<unsafe fn(*const WeakCallbackInfo<(), rt::c_void>)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), parameter, callback, type_);
    }

    /// *
    /// Turns this handle into a weak phantom handle without finalization callback.
    /// The handle will be reset automatically when the garbage collector detects
    /// that the object is no longer reachable.
    #[inline(always)]
    pub unsafe fn SetWeak(this: *mut Self) { MakeWeak(IndirectHandleBase::slot(this as *mut IndirectHandleBase)); }

    #[inline(always)]
    pub unsafe fn ClearWeak(this: *mut Self) -> *mut rt::c_void {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
    }

    /// *
    /// Annotates the strong handle with the given label, which is then used by the
    /// heap snapshot generator as a name of the edge from the root to the handle.
    /// The function does not take ownership of the label and assumes that the
    /// label is valid as long as the handle is valid.
    #[inline(always)]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, label: *const i8) {
        AnnotateStrongRetainer(*IndirectHandleBase::slot(this as *mut IndirectHandleBase), label);
    }

    /// *
    /// Assigns a wrapper class ID to the handle.
    #[inline(always)]
    pub unsafe fn SetWrapperClassId(this: *mut Self, class_id: u16) {
        if (*this).base.IsEmpty() {
            return;
        }
        let addr = (*IndirectHandleBase::slot(this as *mut IndirectHandleBase) as *mut u8)
            .offset(Internals::kNodeClassIdOffset as isize);
        *(addr as *mut u16) = class_id;
    }
}

/// *
/// Default traits for Persistent. This class does not allow
/// use of the copy constructor or assignment operator.
/// At present kResetInDestructor is not set, but that will change in a future
/// version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonCopyablePersistentTraits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub const kResetInDestructor: bool = false;

/// *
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

impl<T: Copy> rt::Destroy for Persistent<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Persistent<T>) { Persistent::<T>::dtor(this) }
}

impl<T: Copy> Persistent<T> {
    /// *
    /// A Persistent with no storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Construct a Persistent from a Local with automatic up casting.
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Isolate_ptr(isolate: *mut Isolate, that: Local<T>) -> Self {
        Self {
            base: PersistentBase::<T>::new_usize_ptr(PersistentBase::<T>::New(
                isolate,
                IndirectHandleBase::value::<T>(&raw const that.base.base),
            )),
            _of: std::marker::PhantomData,
        }
    }

    /// *
    /// The destructor will dispose the Persistent based on the
    /// kResetInDestructor flags in the traits class.  Since not calling dispose
    /// can result in a memory leak, it is recommended to always set this flag.
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if kResetInDestructor {
            PersistentBase::<T>::Reset(this as *mut PersistentBase<T>);
        }
    }
}

/// *
/// A PersistentBase which has move semantics.
///
/// Note: Persistent class hierarchy is subject to future changes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global<T> {
    pub base: PersistentBase<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for Global<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Global<T>) { Global::<T>::dtor(this) }
}

impl<T: Copy> Global<T> {
    /// *
    /// A Global with no storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Construct a Global from a Local with automatic up casting.
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Isolate_ptr_T_367(isolate: *mut Isolate, that: Local<T>) -> Self {
        Self {
            base: PersistentBase::<T>::new_usize_ptr(PersistentBase::<T>::New(
                isolate,
                IndirectHandleBase::value::<T>(&raw const that.base.base),
            )),
            _of: std::marker::PhantomData,
        }
    }

    /// *
    /// Construct a Global from a PersistentBase with automatic up casting.
    /// When the Persistent is non-empty, a new storage cell is created
    /// pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_Isolate_ptr_T_378(isolate: *mut Isolate, that: *const PersistentBase<T>) -> Self {
        Self {
            base: PersistentBase::<T>::new_usize_ptr(PersistentBase::<T>::New(
                isolate,
                IndirectHandleBase::value::<T>(that as *const IndirectHandleBase),
            )),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { PersistentBase::<T>::Reset(this as *mut PersistentBase<T>); }

    /// *
    /// Pass allows returning uniques from functions, etc.
    #[inline]
    pub unsafe fn Pass(ret: *mut Self, this: *mut Self) { Self::ctor(ret, this); }

    /// *
    /// Move constructor.
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase<T>) =
            PersistentBase::<T>::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }

    /// *
    /// Move via assignment.
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            PersistentBase::<T>::Reset(this as *mut PersistentBase<T>);
            if !(*rhs).base.base.IsEmpty() {
                *IndirectHandleBase::slot(&raw mut (*this).base.base) =
                    *IndirectHandleBase::slot(&raw mut (*rhs).base.base);
                MoveGlobalReference(
                    IndirectHandleBase::slot(&raw mut (*rhs).base.base),
                    IndirectHandleBase::slot(&raw mut (*this).base.base),
                );
                IndirectHandleBase::Clear(&raw mut (*rhs).base.base);
            }
        }
        this
    }
}

/// *
/// Interface for iterating through all the persistent handles in the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitor_vtable {
    pub destroy: unsafe fn(*mut PersistentHandleVisitor),
    pub delete: unsafe fn(*mut PersistentHandleVisitor),
    pub VisitPersistentHandle: unsafe fn(*mut PersistentHandleVisitor, *mut Persistent<Value>, u16),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitor {
    pub vptr: *const rt::Table,
}

pub static PersistentHandleVisitor_VTABLE: rt::Const<(rt::VTable<PersistentHandleVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentHandleVisitor_vtable {
            destroy: PersistentHandleVisitor::dtor,
            delete: |p0| unsafe {
                PersistentHandleVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPersistentHandle: PersistentHandleVisitor::VisitPersistentHandle,
        },
    },));

impl PersistentHandleVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const PersistentHandleVisitor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn VisitPersistentHandle(this: *mut Self, value: *mut Persistent<Value>, class_id: u16) {}
}
