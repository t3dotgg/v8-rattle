// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_data::Data;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::__atomic::atomic::__atomic_base_usize_ptr_0;
use crate::lib::__atomic::memory_order::{memory_order, memory_order_relaxed, memory_order_release};
use crate::src::api::api::{CopyTracedReference, DisposeTracedReference, GlobalizeTracedReference, MoveTracedReference};

pub type TracedReferenceStoreMode = i32;
pub mod traced_reference_store_mode {
    pub const kInitializingStore: i32 = 0;
    pub const kAssigningStore: i32 = 1;
}

pub type TracedReferenceHandling = i32;
pub mod traced_reference_handling {
    /// See EmbedderRootsHandler::IsRoot().
    pub const kDefault: i32 = 0;
    pub const kDroppable: i32 = 1;
}

/// *
/// An indirect handle, where the indirect pointer points to a GlobalHandles
/// node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceBase {
    pub base: IndirectHandleBase,
}

impl TracedReferenceBase {
    /// *
    /// Construct a Local<Data> from this handle.
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local<Data> {
        if (*this).base.IsEmpty() {
            return Local::<Data>::new();
        }
        Local::<Data>::v8_New_Isolate_ptr_T_59e63(
            isolate,
            IndirectHandleBase::value::<Data>(this as *const IndirectHandleBase),
        )
    }

    /// *
    /// Returns true if this TracedReference is empty, i.e., has not been
    /// assigned an object. This version of IsEmpty is thread-safe.
    #[inline]
    pub unsafe fn IsEmptyThreadSafe(this: *const Self) -> bool { Self::GetSlotThreadSafe(this).is_null() }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }

    /// *
    /// Update this reference in a thread-safe way.
    #[inline]
    pub unsafe fn SetSlotThreadSafe(this: *mut Self, new_val: *mut usize, order: memory_order) {
        __atomic_base_usize_ptr_0::store(
            IndirectHandleBase::slot(this as *mut IndirectHandleBase) as *mut __atomic_base_usize_ptr_0,
            new_val,
            order,
        );
    }

    /// *
    /// Get this reference in a thread-safe way
    #[inline]
    pub unsafe fn GetSlotThreadSafe(this: *const Self) -> *const usize {
        __atomic_base_usize_ptr_0::__Cr_load_memory_order_const_a0a8f(
            IndirectHandleBase::slot_const(this as *const IndirectHandleBase) as *const __atomic_base_usize_ptr_0,
            memory_order_relaxed,
        )
    }
}

/// *
/// A traced handle with copy and move semantics. The handle is to be used
/// together as part of GarbageCollected objects (see v8-cppgc.h) or from stack
/// and specifies edges from C++ objects to JavaScript.
///
/// The exact semantics are:
/// - Tracing garbage collections using CppHeap.
/// - Non-tracing garbage collections refer to
///  |v8::EmbedderRootsHandler::IsRoot()| whether the handle should
/// be treated as root or not.
///
/// Note that the base class cannot be instantiated itself, use |TracedReference|
/// instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference<T> {
    pub base: TracedReferenceBase,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> BasicTracedReference<T> {
    /// *
    /// Construct a Local<T> from this handle.
    #[inline]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        Local::<T>::v8_New_Isolate_ptr_T_92ee1(isolate, this)
    }

    /// *
    /// An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new(), _of: std::marker::PhantomData } }

    /// --- Implementation ---
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut T,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress::<T>(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

/// *
/// A traced handle without destructor that clears the handle. The embedder needs
/// to ensure that the handle is not accessed once the V8 object has been
/// reclaimed. For more details see BasicTracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference<T> {
    pub base: BasicTracedReference<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TracedReference<T> {
    /// *
    /// An empty TracedReference without storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Construct a TracedReference from a Local.
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, that: Local<T>) {
        *(this as *mut BasicTracedReference<T>) = BasicTracedReference::<T>::new();
        if that.base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference::<T>::NewFromNonEmptyValue(
                isolate,
                Local::<T>::op_deref(&raw const that),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kInitializingStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }

    #[inline(always)]
    pub unsafe fn As<S: Copy>(this: *const Self) -> *mut TracedReference<S> { this as *mut TracedReference<S> }

    /// *
    /// Always resets the reference. Creates a new reference from `other` if it is
    /// non-empty.
    #[inline(always)]
    pub unsafe fn v8_Reset_Isolate_ptr_T_358_bf12d(this: *mut Self, isolate: *mut Isolate, other: *const Local<T>) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference::<T>::NewFromNonEmptyValue(
                isolate,
                Local::<T>::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }

    #[inline(always)]
    pub unsafe fn v8_Reset_Isolate_ptr_T_358_86e21<S: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        other: *const Local<S>,
    ) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference::<T>::NewFromNonEmptyValue(
                isolate,
                Local::<S>::op_deref(other) as *mut T,
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }

    /// *
    /// Move assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn v8_op_assign_T_fe425(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            MoveTracedReference(
                IndirectHandleBase::slot(&raw mut (*rhs).base.base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
            );
        }
        this
    }

    /// *
    /// Copy assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn v8_op_assign_T_0fc3d(this: *mut Self, rhs: *const Self) -> *mut Self {
        if this as *const Self != rhs {
            TracedReferenceBase::Reset(&raw mut (*this).base.base);
            if !(*rhs).base.base.base.IsEmpty() {
                CopyTracedReference(
                    IndirectHandleBase::slot_const(&raw const (*rhs).base.base.base) as *const *const usize,
                    IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                );
            }
        }
        this
    }
}

impl TracedReferenceBase {
    /// *
    /// If non-empty, destroy the underlying storage cell. |IsEmpty| will return
    /// true after this call.
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeTracedReference(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        Self::SetSlotThreadSafe(this, std::ptr::null_mut::<usize>(), memory_order_relaxed);
    }
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn op_eq(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool {
    HandleHelper::EqualHandles_fc40(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn op_ne(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool { !op_eq(lhs, rhs) }
