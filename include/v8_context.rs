// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-context.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, VALUE_HELPER_EMPTY, ValueHelper};
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_object::Object;

// Defined using gn arg `v8_embedder_data_array_size`.

/// A container for extension names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionConfiguration {
    pub name_count: i32,
    pub names: *mut *const i8,
}

impl ExtensionConfiguration {
    #[inline]
    pub unsafe fn new() -> Self { Self { name_count: 0, names: std::ptr::null_mut::<*const i8>() } }

    #[inline]
    pub unsafe fn with_name_count(name_count: i32, names: *mut *const i8) -> Self { Self { name_count, names } }

    #[inline]
    pub unsafe fn begin(self) -> *mut *const i8 { self.names.add(0) }

    #[inline]
    pub unsafe fn end(self) -> *mut *const i8 { self.names.offset(self.name_count as isize) }
}

/// A sandboxed execution context with its own set of built-in objects
/// and functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
    pub _empty: u8,
}

/// Delegate to help with Deep freezing embedder-specific objects (such as
/// JSApiObjects) that can not be frozen natively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepFreezeDelegate {
    pub vptr: *const rt::Table,
}

#[cfg(not(feature = "libv8.so"))]
impl DeepFreezeDelegate {
    /// Performs embedder-specific operations to freeze the provided embedder
    /// object. The provided object *will* be frozen by deep_freeze after this
    /// function returns, so only embedder-specific objects need to be frozen.
    /// This function *may not* create new JS objects or perform JS allocations.
    /// Any v8 objects reachable from the provided embedder object that should
    /// also be considered for freezing should be added to the children_out
    /// parameter. Returns true if the operation completed successfully.
    #[inline(always)]
    pub unsafe fn freeze_embedder_object_and_get_children(
        this: *mut Self,
        obj: Local<Object>,
        children_out: *mut LocalVector<Object>,
    ) -> bool {
        ((**(this as *const *const DeepFreezeDelegateVtable)).freeze_embedder_object_and_get_children)(
            this,
            rt::same_bytes(obj),
            children_out,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepFreezeDelegateVtable {
    pub freeze_embedder_object_and_get_children:
        unsafe fn(*mut DeepFreezeDelegate, usize, *mut LocalVector<Object>) -> bool,
}

/// Stack-allocated class which sets the execution context for all
/// operations executed within a local scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextScope {
    pub context: Local<Context>,
}

impl ContextScope {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, context: Local<Context>) {
        (*this).context = context;
        Context::enter(Local::<Context>::arrow(&raw const (*this).context));
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) { Context::exit(Local::<Context>::arrow(&raw const (*this).context)); }
}

impl rt::Destroy for ContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextScope) { ContextScope::destroy(this) }
}

/// Stack-allocated class to support the backup incumbent settings object
/// stack.
/// https://html.spec.whatwg.org/multipage/webappapis.html#backup-incumbent-settings-object-stack
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackupIncumbentScope {
    pub backup_incumbent_context: Local<Context>,
    pub js_stack_comparable_address: usize,
    pub prev: *const BackupIncumbentScope,
}

impl BackupIncumbentScope {
    #[inline]
    pub unsafe fn js_stack_comparable_address_private(this: *const Self) -> usize {
        (*this).js_stack_comparable_address
    }
}

impl rt::Destroy for BackupIncumbentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackupIncumbentScope) { BackupIncumbentScope::destroy(this) }
}

impl DeepFreezeDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(DEEP_FREEZE_DELEGATE_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static DEEP_FREEZE_DELEGATE_VTABLE: rt::Const<(rt::VTable<DeepFreezeDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeepFreezeDelegateVtable { freeze_embedder_object_and_get_children: |p0, p1, p2| rt::pure_virtual() },
    },));

rt::forward!(ContextScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Context {
    /// Gets the embedder data with the given index, which must have been set by a
    /// previous call to set_embedder_data with the same index.
    #[inline(always)]
    pub unsafe fn get_embedder_data_v2(this: *mut Self, index: i32) -> Local<Data> {
        let ctx = ValueHelper::value_as_address::<Self>(this);
        let embedder_data = Internals::read_tagged_pointer_field(ctx, Internals::NATIVE_CONTEXT_EMBEDDER_DATA_OFFSET);
        let value_offset = Internals::EMBEDDER_DATA_ARRAY_HEADER_SIZE
            .wrapping_add(Internals::EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(index));
        // The tagged payload lives in the low TAGGED_SIZE half of the slot (at
        // TAGGED_PAYLOAD_OFFSET == 0). Read it as a 32-bit field so the correct half
        // is picked on both little and big endian targets. A full-width read plus
        // truncation would return the CppHeap pointer half on big endian.
        let compressed = Internals::read_raw_field::<u32>(embedder_data, value_offset);
        let value = Internals::decompress_tagged_field(embedder_data, compressed);
        let isolate = Internals::get_current_isolate();
        Local::<Data>::make_usize(isolate, value)
    }

    /// Return data that was previously attached to the context snapshot via
    /// SnapshotCreator, and removes the reference to it.
    /// Repeated call with the same index returns an empty MaybeLocal.
    #[inline(always)]
    pub unsafe fn get_data_from_snapshot_once_as<T: Copy>(this: *mut Self, index: usize) -> MaybeLocal<T> {
        let repr = Self::get_data_from_snapshot_once(this, index);
        if repr != *VALUE_HELPER_EMPTY.p() {
            return MaybeLocal::from_local(Local::<T>::from_repr(repr));
        }
        MaybeLocal::new()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_context.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
