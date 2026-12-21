// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-inl.h, src/sandbox/trusted-pointer.h

use std::marker::PhantomData;
use crate::include::v8_internal::{CppHeapPointerTagRange, HEAP_OBJECT_TAG, NULL_ADDRESS, NULL_TRUSTED_POINTER_HANDLE};
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __atomic_base, atomic, memory_order_};
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::common::globals::{ACQUIRE_LOAD, AcquireLoadTag};
use crate::src::handles::handles::UncheckedCast;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImplUnion, cast, trusted_cast, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::UncompiledData;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{Union, Union3};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_tag::{
    BYTECODE_ARRAY_TRUSTED_POINTER_TAG, TrustedPointerTag, UNCOMPILED_DATA_TRUSTED_POINTER_TAG,
    WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::wasm::wasm_objects::{WasmCapiFunctionData, WasmExportedFunctionData, WasmFunctionData};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG};

/// TrustedPointerField provides static methods for reading and writing trusted
/// pointers from HeapObjects.
///
/// A pointer to a trusted object. When the sandbox is enabled, these are
/// indirect pointers using the TrustedPointerTable (TPT). When the sandbox
/// is disabled, they are regular tagged pointers. They must always point to an
/// ExposedTrustedObject as (only) these objects can be referenced through the
/// trusted pointer table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerField {
    pub _empty: u8,
}

/// TrustedPointerMember is a type wrapping a trusted pointer.
///
/// This is a member version of TrustedPointerField, similar to TaggedMember vs.
/// TaggedField.
///
/// TODO(leszeks): Remove TrustedPointerField (and update these comments) when
/// all objects are ported.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember<T> {
    pub handle: atomic<u32, __atomic_base<u32>>,
    pub _of: PhantomData<T>,
}

pub type CodePointerMember = TrustedPointerMember<Code>;

impl<T: Copy> TrustedPointerMember<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle: atomic::from_value(NULL_TRUSTED_POINTER_HANDLE), _of: PhantomData } }

    /// Currently, trusted pointer loads/stores always use acquire/release
    /// semantics as the under-the-hood indirect pointer loads/stores use
    /// acquire/release loads/stores anyway.
    #[inline]
    pub unsafe fn construct<const N: u16>(&self, witness: Ptr<AllocationWitness>, value: Tagged<T>) {
        self.construct_with_mode::<N>(witness, value, witness.write_barrier_mode());
    }

    #[inline]
    pub unsafe fn construct_with_mode<const N: u16>(
        &self,
        witness: Ptr<AllocationWitness>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        self.m().handle = atomic::<u32, __atomic_base<u32>>::from_value(NULL_TRUSTED_POINTER_HANDLE);
        self.store_2::<N>(witness.object(), value, mode);
    }

    /// Both load/store and Acquire_Load/Release_Store are provided to override the
    /// corresponding TaggedMember base class methods.
    #[inline]
    pub unsafe fn load_2<const N: u16>(&self, isolate: IsolateForSandbox) -> Tagged<T> {
        self.acquire_load_2::<N>(isolate)
    }

    #[inline]
    pub unsafe fn load<const N: u16>(&self, isolate: IsolateForSandbox) -> Tagged<T> { self.acquire_load::<N>(isolate) }

    #[inline]
    pub unsafe fn store<U: Copy, const N: u16>(&self, host: Ptr<HeapObject>, value: U, mode: WriteBarrierMode)
    where
        U: UncheckedCast<Tagged<ExposedTrustedObject>, ExposedTrustedObject, T>,
        WriteBarrier: ForTrustedPointer<T, U, N>,
    {
        self.release_store_2::<U, N>(host, value, mode);
    }

    #[inline]
    pub unsafe fn store_2<const N: u16>(&self, host: Ptr<HeapObject>, value: Tagged<T>, mode: WriteBarrierMode) {
        self.release_store::<N, N>(host, value, mode);
    }

    #[inline]
    pub unsafe fn acquire_load_2<const N: u16>(&self, isolate: IsolateForSandbox) -> Tagged<T> {
        trusted_cast::<T, Object, _, _>(read_trusted_pointer_handle::<N>(
            self.handle.load(memory_order_::ACQUIRE),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn acquire_load<const N: u16>(&self, isolate: IsolateForSandbox) -> Tagged<T> {
        trusted_cast::<T, Object, _, _>(read_trusted_pointer_handle_2::<N>(
            self.handle.load(memory_order_::ACQUIRE),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn release_store_2<U: Copy, const N: u16>(&self, host: Ptr<HeapObject>, value: U, mode: WriteBarrierMode)
    where
        U: UncheckedCast<Tagged<ExposedTrustedObject>, ExposedTrustedObject, T>,
        WriteBarrier: ForTrustedPointer<T, U, N>,
    {
        self.handle.store(
            cast::<ExposedTrustedObject, T, U, Tagged<ExposedTrustedObject>>(value).self_trusted_pointer_handle(),
            MEMORY_ORDER_RELEASE,
        );
        <WriteBarrier as ForTrustedPointer<T, U, N>>::for_trusted_pointer(host, self.p(), value, mode);
    }

    #[inline]
    pub unsafe fn release_store<const N: u16, const M: u16>(
        &self,
        host: Ptr<HeapObject>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        self.handle.store(
            cast::<ExposedTrustedObject, T, _, Tagged<ExposedTrustedObject>>(value).self_trusted_pointer_handle(),
            MEMORY_ORDER_RELEASE,
        );
        WriteBarrier::for_trusted_pointer_ptr_ptr::<_, N, M>(host, self.p(), value, mode);
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.handle.load(MEMORY_ORDER_ACQUIRE) == NULL_TRUSTED_POINTER_HANDLE }

    #[inline]
    pub unsafe fn clear(&self, host: Ptr<HeapObject>) {
        self.handle.store(NULL_TRUSTED_POINTER_HANDLE, MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn storage_address(&self) -> usize { self.handle.p().raw() as usize }
}

// Include the non-inl header before the rest of the headers.

/// Initialize the 'self' trusted pointer that contains a reference back to the
/// owning object through its trusted pointer table entry.
///
/// Only available when the sandbox is enabled.
#[inline(always)]
pub unsafe fn init_self_trusted_pointer_field(
    field_address: usize,
    isolate: IsolateForSandbox,
    host: TaggedHeapObject,
    tag: TrustedPointerTag,
    opt_publishing_scope: Ptr<TrustedPointerPublishingScope>,
) {
    rt::dcheck!(tag != TRUSTED_POINTER_NULL_TAG);
    let space = isolate.get_trusted_pointer_table_space_for(CppHeapPointerTagRange::new(tag), host.address());
    let handle = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange::new(tag)).allocate_and_initialize_entry(
        space,
        host.base.ptr(),
        tag,
        opt_publishing_scope,
    );
    // Use a release_store to ensure that the store of the pointer into the table
    // is not reordered after the store of the handle. Otherwise, other threads
    // may access an uninitialized table entry and crash.
    let location = Ptr::new(field_address as *mut u32);
    AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(location, handle);
}

#[inline(always)]
pub unsafe fn resolve_trusted_pointer_handle<const N: u16>(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange { first: N, last: N });
    TaggedObject::with_usize(table.get(handle, CppHeapPointerTagRange { first: N, last: N }))
}

#[inline(always)]
pub unsafe fn resolve_trusted_pointer_handle_12_13(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    let table = isolate
        .get_trusted_pointer_table_for(CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 });
    TaggedObject::with_usize(
        table.get(handle, CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 }),
    )
}

#[inline(always)]
pub unsafe fn resolve_trusted_pointer_handle_2<const N: u16>(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange { first: N, last: N });
    TaggedObject::with_usize(table.get(handle, CppHeapPointerTagRange { first: N, last: N }))
}

#[inline(always)]
pub unsafe fn resolve_trusted_pointer_handle_8_9(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange {
        first: 8,
        last: WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
    });
    TaggedObject::with_usize(
        table.get(handle, CppHeapPointerTagRange { first: 8, last: WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG }),
    )
}

#[inline(always)]
pub unsafe fn read_trusted_pointer_handle<const N: u16>(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    resolve_trusted_pointer_handle::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn read_trusted_pointer_handle_12_13(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    resolve_trusted_pointer_handle_12_13(handle, isolate)
}

#[inline(always)]
pub unsafe fn read_trusted_pointer_handle_2<const N: u16>(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    resolve_trusted_pointer_handle_2::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn read_trusted_pointer_handle_8_9(handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
    resolve_trusted_pointer_handle_8_9(handle, isolate)
}

/// Reads the TrustedPointerHandle from the field and loads the Object
/// referenced by this handle from the trusted pointer table. The given
/// TrustedPointerTagRange specifies the expected type of object.
///
/// Only available when the sandbox is enabled.
#[inline(always)]
pub unsafe fn read_trusted_pointer_field<const N: u16>(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> TaggedObject {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = Ptr::new(field_address as *mut u32);
    let handle = AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(location);
    if handle == NULL_TRUSTED_POINTER_HANDLE {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    read_trusted_pointer_handle::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn read_trusted_pointer_field_2<const N: u16>(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> TaggedObject {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = Ptr::new(field_address as *mut u32);
    let handle = AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(location);
    if handle == NULL_TRUSTED_POINTER_HANDLE {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    read_trusted_pointer_handle_2::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn read_trusted_pointer_field_8_9(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> TaggedObject {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = Ptr::new(field_address as *mut u32);
    let handle = AsAtomic32::acquire_load::<_, AsAtomicImplCastHelper<i32, u32>>(location);
    if handle == NULL_TRUSTED_POINTER_HANDLE {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    read_trusted_pointer_handle_8_9(handle, isolate)
}

impl TrustedPointerField {
    #[inline]
    pub unsafe fn read_trusted_pointer_field<T: Copy>(
        host: TaggedHeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> Tagged<T>
    where
        Self: ReadMaybeEmptyTrustedPointerField<T>,
    {
        let object = <Self as ReadMaybeEmptyTrustedPointerField<T>>::read_maybe_empty_trusted_pointer_field(
            host,
            offset,
            isolate,
            acquire_load,
        )
        .base;
        trusted_cast::<T, Object, _, _>(object)
    }

    /// Like read_trusted_pointer_field, but if the field is cleared, this will
    /// return Smi::zero().
    #[inline]
    pub unsafe fn read_maybe_empty_trusted_pointer_field<T: Copy, const N: u16>(
        host: TaggedHeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, T>, TaggedObject> {
        // Reading a trusted_pointer field is just a read_trusted_pointer_field with the
        // proper tag.
        let field_address = host.ptr().wrapping_add(offset).wrapping_sub(HEAP_OBJECT_TAG as usize);
        let object = read_trusted_pointer_field::<N>(field_address, isolate, ACQUIRE_LOAD);
        trusted_cast::<Union<Smi, T>, Object, _, _>(object)
    }

    #[inline]
    pub unsafe fn read_maybe_empty_trusted_pointer_field_2<T: Copy, const N: u16>(
        host: TaggedHeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, T>, TaggedObject> {
        // Reading a trusted_pointer field is just a read_trusted_pointer_field with the
        // proper tag.
        let field_address = host.ptr().wrapping_add(offset).wrapping_sub(HEAP_OBJECT_TAG as usize);
        let object = read_trusted_pointer_field_2::<N>(field_address, isolate, ACQUIRE_LOAD);
        trusted_cast::<Union<Smi, T>, Object, _, _>(object)
    }
}

pub trait ReadMaybeEmptyTrustedPointerField<T>: Sized {
    unsafe fn read_maybe_empty_trusted_pointer_field(
        host: TaggedHeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, T>, TaggedObject>;
}

impl TrustedPointerField {
    #[inline]
    pub unsafe fn read_maybe_empty_trusted_pointer_field_8_9(
        host: TaggedHeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, WasmFunctionData>, TaggedObject> {
        // Reading a trusted_pointer field is just a read_trusted_pointer_field with the
        // proper tag.
        let field_address = host.ptr().wrapping_add(offset).wrapping_sub(HEAP_OBJECT_TAG as usize);
        let object = read_trusted_pointer_field_8_9(field_address, isolate, ACQUIRE_LOAD);
        trusted_cast::<Union<Smi, WasmFunctionData>, Object, _, _>(object)
    }
}

rt::forward!(TrustedPointerField as ReadMaybeEmptyTrustedPointerField<UncompiledData>: read_maybe_empty_trusted_pointer_field(host: TaggedHeapObject, offset: usize, isolate: IsolateForSandbox, p4: AcquireLoadTag) -> TaggedUnion<Union<Smi, UncompiledData>, TaggedObject> = Self::read_maybe_empty_trusted_pointer_field::<UncompiledData, { UNCOMPILED_DATA_TRUSTED_POINTER_TAG }>);
rt::forward!(TrustedPointerField as ReadMaybeEmptyTrustedPointerField<WasmCapiFunctionData>: read_maybe_empty_trusted_pointer_field(host: TaggedHeapObject, offset: usize, isolate: IsolateForSandbox, p4: AcquireLoadTag) -> TaggedUnion<Union<Smi, WasmCapiFunctionData>, TaggedObject> = Self::read_maybe_empty_trusted_pointer_field::<WasmCapiFunctionData, { WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG }>);
rt::forward!(TrustedPointerField as ReadMaybeEmptyTrustedPointerField<Code>: read_maybe_empty_trusted_pointer_field(host: TaggedHeapObject, offset: usize, isolate: IsolateForSandbox, p4: AcquireLoadTag) -> TaggedUnion<Union<Smi, Code>, TaggedObject> = Self::read_maybe_empty_trusted_pointer_field_2::<Code, 13>);
rt::forward!(TrustedPointerField as ReadMaybeEmptyTrustedPointerField<WasmExportedFunctionData>: read_maybe_empty_trusted_pointer_field(host: TaggedHeapObject, offset: usize, isolate: IsolateForSandbox, p4: AcquireLoadTag) -> TaggedUnion<Union<Smi, WasmExportedFunctionData>, TaggedObject> = Self::read_maybe_empty_trusted_pointer_field_2::<WasmExportedFunctionData, 8>);
rt::forward!(TrustedPointerField as ReadMaybeEmptyTrustedPointerField<WasmFunctionData>: read_maybe_empty_trusted_pointer_field(host: TaggedHeapObject, offset: usize, isolate: IsolateForSandbox, p4: AcquireLoadTag) -> TaggedUnion<Union<Smi, WasmFunctionData>, TaggedObject> = Self::read_maybe_empty_trusted_pointer_field_8_9);

impl TrustedPointerField {
    #[inline]
    pub unsafe fn is_trusted_pointer_field_unpublished(
        host: TaggedHeapObject,
        offset: usize,
        tag_range: CppHeapPointerTagRange,
        isolate: IsolateForSandbox,
    ) -> bool {
        let handle = AsAtomic32::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(Ptr::new(
            host.ptr().wrapping_add(offset).wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut u32,
        ));
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return false;
        }
        let table = isolate.get_trusted_pointer_table_for(tag_range);
        table.is_unpublished(handle)
    }
}

impl TrustedPointerMember<Union<Code, BytecodeArray>> {
    #[inline]
    pub unsafe fn construct_with_maybe_value(
        &self,
        witness: Ptr<AllocationWitness>,
        maybe_value: TaggedUnion<Union3<Code, BytecodeArray, Undefined>>,
    ) {
        self.construct_with_maybe_value_and_mode(witness, maybe_value, witness.write_barrier_mode());
    }

    #[inline]
    pub unsafe fn construct_with_maybe_value_and_mode(
        &self,
        witness: Ptr<AllocationWitness>,
        maybe_value: TaggedUnion<Union3<Code, BytecodeArray, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.m().handle = atomic::<u32, __atomic_base<u32>>::from_value(NULL_TRUSTED_POINTER_HANDLE);
        let mut value = <TaggedUnion<Union<Code, BytecodeArray>>>::new();
        if try_cast::<
            Union<Code, BytecodeArray>,
            Union3<Code, BytecodeArray, Undefined>,
            _,
            _,
            CastTraitsImplUnion<Union<Code, BytecodeArray>>,
            (),
            (),
            false,
            (),
            (),
            (),
            (),
            (),
            (),
        >(maybe_value, value.p())
        {
            self.store::<_, 0>(witness.object(), value, mode);
        } else {
            // DCHECK(IsUndefined(maybe_value));
            self.clear(witness.object());
        }
    }

    #[inline]
    pub unsafe fn acquire_load_maybe_empty(&self, isolate: IsolateForSandbox) -> TaggedObject {
        let handle = self.handle.load(memory_order_::ACQUIRE);
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        read_trusted_pointer_handle_12_13(handle, isolate)
    }
}

impl TrustedPointerMember<ExposedTrustedObject> {
    #[inline]
    pub unsafe fn load_if_published(&self, isolate: IsolateForSandbox) -> TaggedObject {
        self.acquire_load_if_published(isolate)
    }

    #[inline]
    pub unsafe fn acquire_load_if_published(&self, isolate: IsolateForSandbox) -> TaggedObject {
        let handle = self.handle.load(memory_order_::ACQUIRE);
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange { first: 8, last: 13 });
        let pointer = table.get_if_published(handle, CppHeapPointerTagRange { first: 8, last: 13 });
        if pointer == NULL_ADDRESS {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        TaggedObject::with_usize(pointer)
    }

    #[inline]
    pub unsafe fn is_unpublished(&self, isolate: IsolateForSandbox) -> bool {
        let handle = self.handle.load(MEMORY_ORDER_ACQUIRE);
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return false;
        }
        let table = isolate.get_trusted_pointer_table_for(CppHeapPointerTagRange { first: 8, last: 13 });
        table.is_unpublished(handle)
    }
}

pub trait ForTrustedPointer<T, U, const N: u16>: Sized {
    unsafe fn for_trusted_pointer(
        host: Ptr<HeapObject>,
        slot: Ptr<TrustedPointerMember<T>>,
        value: U,
        mode: WriteBarrierMode,
    );
}
