// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-context.h

use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, ValueHelper, ValueHelper_kEmpty};
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_object::Object;

// Defined using gn arg `v8_embedder_data_array_size`.

/// *
/// A container for extension names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionConfiguration {
    pub name_count_: i32,
    pub names_: *mut *const i8,
}

impl ExtensionConfiguration {
    #[inline]
    pub unsafe fn new() -> Self { Self { name_count_: 0, names_: std::ptr::null_mut::<*const i8>() } }

    #[inline]
    pub unsafe fn new_i32(name_count: i32, names: *mut *const i8) -> Self {
        Self { name_count_: name_count, names_: names }
    }

    #[inline]
    pub unsafe fn begin(self) -> *mut *const i8 { self.names_.add(0) }

    #[inline]
    pub unsafe fn end(self) -> *mut *const i8 { self.names_.offset(self.name_count_ as isize) }
}

/// *
/// A sandboxed execution context with its own set of built-in objects
/// and functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
    pub _empty: u8,
}

/// *
/// Delegate to help with Deep freezing embedder-specific objects (such as
/// JSApiObjects) that can not be frozen natively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context_DeepFreezeDelegate_vtable {
    pub FreezeEmbedderObjectAndGetChildren:
        unsafe fn(*mut Context_DeepFreezeDelegate, usize, *mut LocalVector<Object>) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context_DeepFreezeDelegate {
    pub vptr: *const rt::Table,
}

pub static Context_DeepFreezeDelegate_VTABLE: rt::Const<(rt::VTable<Context_DeepFreezeDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Context_DeepFreezeDelegate_vtable {
            FreezeEmbedderObjectAndGetChildren: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl Context_DeepFreezeDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Context_DeepFreezeDelegate_VTABLE.0.0.slots as *const rt::Table }
    }
}

/// *
/// Stack-allocated class which sets the execution context for all
/// operations executed within a local scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context_Scope {
    pub context_: Local<Context>,
}

impl rt::Destroy for Context_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Context_Scope) { Context_Scope::dtor(this) }
}

impl Context_Scope {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, context: Local<Context>) {
        (*this).context_ = context;
        Context::Enter(Local::<Context>::op_arrow(&raw const (*this).context_));
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { Context::Exit(Local::<Context>::op_arrow(&raw const (*this).context_)); }
}

/// *
/// Stack-allocated class to support the backup incumbent settings object
/// stack.
/// https://html.spec.whatwg.org/multipage/webappapis.html#backup-incumbent-settings-object-stack
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context_BackupIncumbentScope {
    pub backup_incumbent_context_: Local<Context>,
    pub js_stack_comparable_address_: usize,
    pub prev_: *const Context_BackupIncumbentScope,
}

impl rt::Destroy for Context_BackupIncumbentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Context_BackupIncumbentScope) { Context_BackupIncumbentScope::dtor(this) }
}

impl Context_BackupIncumbentScope {
    #[inline]
    pub unsafe fn JSStackComparableAddressPrivate(this: *const Self) -> usize { (*this).js_stack_comparable_address_ }
}

impl Context {
    /// *
    /// Gets the embedder data with the given index, which must have been set by a
    /// previous call to SetEmbedderData with the same index.
    #[inline(always)]
    pub unsafe fn GetEmbedderDataV2(this: *mut Self, index: i32) -> Local<Data> {
        let ctx = ValueHelper::ValueAsAddress::<Self>(this);
        let embedder_data = Internals::ReadTaggedPointerField(ctx, Internals::kNativeContextEmbedderDataOffset);
        let value_offset =
            Internals::kEmbedderDataArrayHeaderSize.wrapping_add(Internals::kEmbedderDataSlotSize.wrapping_mul(index));
        // The tagged payload lives in the low kTaggedSize half of the slot (at
        // kTaggedPayloadOffset == 0). Read it as a 32-bit field so the correct half
        // is picked on both little and big endian targets. A full-width read plus
        // truncation would return the CppHeap pointer half on big endian.
        let compressed = Internals::ReadRawField::<u32>(embedder_data, value_offset);
        let value = Internals::DecompressTaggedField(embedder_data, compressed);
        let isolate = Internals::GetCurrentIsolate();
        Local::<Data>::New_usize(isolate, value)
    }

    /// *
    /// Return data that was previously attached to the context snapshot via
    /// SnapshotCreator, and removes the reference to it.
    /// Repeated call with the same index returns an empty MaybeLocal.
    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_579<T: Copy>(this: *mut Self, index: usize) -> MaybeLocal<T> {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal::<T>::v8_new_T_741_65e77(Local::<T>::FromRepr(repr));
        }
        MaybeLocal::<T>::new()
    }
}
