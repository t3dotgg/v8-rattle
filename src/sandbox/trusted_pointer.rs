// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-inl.h, src/sandbox/trusted-pointer.h

use crate::include::v8_internal::{kHeapObjectTag, kNullAddress, kNullTrustedPointerHandle};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::{memory_order_, memory_order_acquire, memory_order_release};
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::common::globals::{AcquireLoadTag, kAcquireLoad};
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    Cast_0e66, Cast_4034, Cast_4a42, Cast_4dd3, Cast_4e8e, Cast_8ed2, Cast_ExposedTrustedObject_Code_Tagged, Cast_d47d,
    Cast_f962, TrustedCast_0b64, TrustedCast_0b78, TrustedCast_2566, TrustedCast_2958, TrustedCast_4f52,
    TrustedCast_66ff, TrustedCast_94da, TrustedCast_BytecodeArray_Object_Tagged, TrustedCast_Code_Object_Tagged,
    TrustedCast_RegExpData_Object_Tagged, TrustedCast_UncompiledData_Object_Tagged,
    TrustedCast_Union_Smi_Code_Object_Tagged, TrustedCast_WasmDispatchTable_Object_Tagged,
    TrustedCast_WasmFunctionData_Object_Tagged, TrustedCast_e2a8, TrustedCast_eb33, TryCast_c22b,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_1cd4, Tagged_BytecodeArray, Tagged_Code, Tagged_ExposedTrustedObject, Tagged_HeapObject, Tagged_Object,
    Tagged_RegExpData, Tagged_UncompiledData, Tagged_Union_Code_BytecodeArray, Tagged_Union_Smi_Code,
    Tagged_Union_Smi_UncompiledData, Tagged_Union_Smi_WasmCapiFunctionData, Tagged_Union_Smi_WasmFunctionData,
    Tagged_WasmCapiFunctionData, Tagged_WasmDispatchTable, Tagged_WasmExportedFunctionData, Tagged_WasmFunctionData,
    Tagged_WasmInternalFunction, Tagged_WasmSuspenderObject, Tagged_WasmTrustedInstanceData,
    internal_Tagged_f805_8f805,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{
    TrustedPointerTag, kBytecodeArrayTrustedPointerTag, kRegExpDataTrustedPointerTag, kUncompiledDataTrustedPointerTag,
    kWasmCapiFunctionDataTrustedPointerTag, kWasmDispatchTableTrustedPointerTag, kWasmSuspenderTrustedPointerTag,
    kWasmTrustedInstanceDataTrustedPointerTag,
};

#[inline(always)]
pub unsafe fn InitSelfTrustedPointerField(
    field_address: usize,
    mut isolate: IsolateForSandbox,
    host: Tagged_HeapObject,
    tag: TrustedPointerTag,
    opt_publishing_scope: *mut TrustedPointerPublishingScope,
) {
    let space = IsolateForSandbox::GetTrustedPointerTableSpaceFor(
        &raw mut isolate,
        TrustedPointerTagRange::new(tag),
        host.address(),
    );
    let handle = TrustedPointerTable::AllocateAndInitializeEntry(
        IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TrustedPointerTagRange::new(tag)),
        space,
        host.base.ptr(),
        tag,
        opt_publishing_scope,
    );
    // Use a Release_Store to ensure that the store of the pointer into the table
    // is not reordered after the store of the handle. Otherwise, other threads
    // may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_11_11(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange { first: kUncompiledDataTrustedPointerTag, last: kUncompiledDataTrustedPointerTag },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange { first: kUncompiledDataTrustedPointerTag, last: kUncompiledDataTrustedPointerTag },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_12_12(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange { first: kBytecodeArrayTrustedPointerTag, last: kBytecodeArrayTrustedPointerTag },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange { first: kBytecodeArrayTrustedPointerTag, last: kBytecodeArrayTrustedPointerTag },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_12_13(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_13_13(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable =
        IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TrustedPointerTagRange { first: 13, last: 13 });
    Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, TrustedPointerTagRange { first: 13, last: 13 }))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_3_3(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable =
        IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TrustedPointerTagRange { first: 3, last: 3 });
    Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, TrustedPointerTagRange { first: 3, last: 3 }))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_4_4(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange {
            first: kWasmTrustedInstanceDataTrustedPointerTag,
            last: kWasmTrustedInstanceDataTrustedPointerTag,
        },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange {
            first: kWasmTrustedInstanceDataTrustedPointerTag,
            last: kWasmTrustedInstanceDataTrustedPointerTag,
        },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_5_5(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange {
            first: kWasmDispatchTableTrustedPointerTag,
            last: kWasmDispatchTableTrustedPointerTag,
        },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange {
            first: kWasmDispatchTableTrustedPointerTag,
            last: kWasmDispatchTableTrustedPointerTag,
        },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_6_6(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange { first: kWasmSuspenderTrustedPointerTag, last: kWasmSuspenderTrustedPointerTag },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange { first: kWasmSuspenderTrustedPointerTag, last: kWasmSuspenderTrustedPointerTag },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_7_7(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_8_8(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable =
        IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TrustedPointerTagRange { first: 8, last: 8 });
    Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, TrustedPointerTagRange { first: 8, last: 8 }))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_8_9(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange { first: 8, last: kWasmCapiFunctionDataTrustedPointerTag },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange { first: 8, last: kWasmCapiFunctionDataTrustedPointerTag },
    ))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_9_9(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TrustedPointerTagRange {
            first: kWasmCapiFunctionDataTrustedPointerTag,
            last: kWasmCapiFunctionDataTrustedPointerTag,
        },
    );
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TrustedPointerTagRange {
            first: kWasmCapiFunctionDataTrustedPointerTag,
            last: kWasmCapiFunctionDataTrustedPointerTag,
        },
    ))
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_11_11(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_11_11(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_12_12(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_12_12(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_12_13(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_12_13(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_13_13(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_13_13(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_3_3(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_3_3(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_4_4(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_4_4(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_5_5(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_5_5(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_6_6(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_6_6(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_7_7(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_7_7(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_8_8(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_8_8(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_8_9(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_8_9(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_9_9(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_9_9(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerField_11_11(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomic32::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    ReadTrustedPointerHandle_11_11(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerField_13_13(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomic32::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    ReadTrustedPointerHandle_13_13(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerField_8_8(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomic32::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    ReadTrustedPointerHandle_8_8(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerField_8_9(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomic32::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    ReadTrustedPointerHandle_8_9(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerField_9_9(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomic32::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    ReadTrustedPointerHandle_9_9(handle, isolate)
}

impl TrustedPointerField {
    #[inline]
    pub unsafe fn ReadTrustedPointerField_11_11(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> Tagged_UncompiledData {
        let object = Self::ReadMaybeEmptyTrustedPointerField_11_11(host, offset, isolate, acquire_load).base;
        TrustedCast_UncompiledData_Object_Tagged(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadTrustedPointerField_13_13(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> Tagged_Code {
        let object = Self::ReadMaybeEmptyTrustedPointerField_13_13(host, offset, isolate, acquire_load).base;
        TrustedCast_Code_Object_Tagged(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadTrustedPointerField_8_8(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> Tagged_WasmExportedFunctionData {
        let object = Self::ReadMaybeEmptyTrustedPointerField_8_8(host, offset, isolate, acquire_load).base;
        TrustedCast_2566(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadTrustedPointerField_8_9(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> Tagged_WasmFunctionData {
        let object = Self::ReadMaybeEmptyTrustedPointerField_8_9(host, offset, isolate, acquire_load).base;
        TrustedCast_WasmFunctionData_Object_Tagged(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadTrustedPointerField_9_9(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> Tagged_WasmCapiFunctionData {
        let object = Self::ReadMaybeEmptyTrustedPointerField_9_9(host, offset, isolate, acquire_load).base;
        TrustedCast_0b64(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadMaybeEmptyTrustedPointerField_11_11(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> Tagged_Union_Smi_UncompiledData {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address: usize =
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = ReadTrustedPointerField_11_11(field_address, isolate, kAcquireLoad);
        TrustedCast_e2a8(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadMaybeEmptyTrustedPointerField_13_13(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> Tagged_Union_Smi_Code {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address: usize =
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = ReadTrustedPointerField_13_13(field_address, isolate, kAcquireLoad);
        TrustedCast_Union_Smi_Code_Object_Tagged(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadMaybeEmptyTrustedPointerField_8_8(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> Tagged_1cd4 {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address: usize =
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = ReadTrustedPointerField_8_8(field_address, isolate, kAcquireLoad);
        TrustedCast_0b78(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadMaybeEmptyTrustedPointerField_8_9(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> Tagged_Union_Smi_WasmFunctionData {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address: usize =
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = ReadTrustedPointerField_8_9(field_address, isolate, kAcquireLoad);
        TrustedCast_2958(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadMaybeEmptyTrustedPointerField_9_9(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> Tagged_Union_Smi_WasmCapiFunctionData {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address: usize =
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = ReadTrustedPointerField_9_9(field_address, isolate, kAcquireLoad);
        TrustedCast_4f52(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn IsTrustedPointerFieldUnpublished_IsolateForSandbox(
        host: Tagged_HeapObject,
        offset: usize,
        tag_range: TrustedPointerTagRange,
        mut isolate: IsolateForSandbox,
    ) -> bool {
        let handle = AsAtomic32::Acquire_Load_u32(
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize) as *mut u32,
        );
        if handle == kNullTrustedPointerHandle {
            return false;
        }
        let table: *const TrustedPointerTable =
            IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, tag_range);
        TrustedPointerTable::IsUnpublished(table, handle)
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    // Currently, trusted pointer loads/stores always use acquire/release
    // semantics as the under-the-hood indirect pointer loads/stores use
    // acquire/release loads/stores anyway.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_RegExpData) {
        Self::ctor_WriteBarrierMode(this, witness, value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_WasmInternalFunction) {
        Self::ctor_WriteBarrierMode(this, witness, value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn ctor_WriteBarrierMode(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_RegExpData,
        mode: WriteBarrierMode,
    ) {
        (*this).handle_ = atomic_u32::new_u32(kNullTrustedPointerHandle);
        Self::store(this, AllocationWitness::object(witness), value, mode);
    }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn ctor_WriteBarrierMode(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        (*this).handle_ = atomic_u32::new_u32(kNullTrustedPointerHandle);
        Self::store(this, AllocationWitness::object(witness), value, mode);
    }
}

impl TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, maybe_value: internal_Tagged_f805_8f805) {
        Self::ctor_WriteBarrierMode(this, witness, maybe_value, AllocationWitness::write_barrier_mode(witness));
    }

    #[inline]
    pub unsafe fn ctor_WriteBarrierMode(
        this: *mut Self,
        witness: *const AllocationWitness,
        maybe_value: internal_Tagged_f805_8f805,
        mode: WriteBarrierMode,
    ) {
        (*this).handle_ = atomic_u32::new_u32(kNullTrustedPointerHandle);
        let mut value = Tagged_Union_Code_BytecodeArray::new();
        if TryCast_c22b(maybe_value, &raw mut value) {
            Self::store(this, AllocationWitness::object(witness), value, mode);
        } else {
            Self::clear(this, AllocationWitness::object(witness));
        }
    }
}

impl TrustedPointerMember_BytecodeArray_12_12 {
    // Both load/store and Acquire_Load/Release_Store are provided to override the
    // corresponding TaggedMember base class methods.
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_BytecodeArray {
        Self::Acquire_Load(this, isolate)
    }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        Self::Acquire_Load(this, isolate)
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_RegExpData {
        Self::Acquire_Load(this, isolate)
    }
}

impl TrustedPointerMember_WasmDispatchTable_5_5 {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmDispatchTable {
        Self::Acquire_Load(this, isolate)
    }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmInternalFunction {
        Self::Acquire_Load(this, isolate)
    }
}

impl TrustedPointerMember_WasmSuspenderObject_6_6 {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmSuspenderObject {
        Self::Acquire_Load(this, isolate)
    }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmTrustedInstanceData {
        Self::Acquire_Load(this, isolate)
    }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn load_if_published(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        Self::Acquire_Load_if_published(this, isolate)
    }
}

impl TrustedPointerMember_BytecodeArray_12_12 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_BytecodeArray, mode: WriteBarrierMode) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Code, mode: WriteBarrierMode) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_RegExpData, mode: WriteBarrierMode) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Code_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_WasmDispatchTable_5_5 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmDispatchTable,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_WasmSuspenderObject_6_6 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmSuspenderObject,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store(this, host, value, mode);
    }
}

impl TrustedPointerMember_BytecodeArray_12_12 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_BytecodeArray {
        TrustedCast_BytecodeArray_Object_Tagged(
            ReadTrustedPointerHandle_12_12(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        TrustedCast_Code_Object_Tagged(
            ReadTrustedPointerHandle_13_13(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_RegExpData {
        TrustedCast_RegExpData_Object_Tagged(
            ReadTrustedPointerHandle_7_7(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPointerMember_WasmDispatchTable_5_5 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmDispatchTable {
        TrustedCast_WasmDispatchTable_Object_Tagged(
            ReadTrustedPointerHandle_5_5(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmInternalFunction {
        TrustedCast_66ff(
            ReadTrustedPointerHandle_3_3(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPointerMember_WasmSuspenderObject_6_6 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmSuspenderObject {
        TrustedCast_eb33(
            ReadTrustedPointerHandle_6_6(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmTrustedInstanceData {
        TrustedCast_94da(
            ReadTrustedPointerHandle_4_4(
                __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    #[inline]
    pub unsafe fn Acquire_Load_maybe_empty(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        let handle = __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire);
        if handle == kNullTrustedPointerHandle {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        ReadTrustedPointerHandle_12_13(handle, isolate)
    }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn Acquire_Load_if_published(this: *const Self, mut isolate: IsolateForSandbox) -> Tagged_Object {
        let handle = __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_::acquire);
        if handle == kNullTrustedPointerHandle {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
            &raw mut isolate,
            TrustedPointerTagRange { first: 8, last: 13 },
        );
        let pointer = TrustedPointerTable::GetIfPublished(table, handle, TrustedPointerTagRange { first: 8, last: 13 });
        if pointer == kNullAddress {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        Tagged_Object::new_usize(pointer)
    }
}

impl TrustedPointerMember_BytecodeArray_12_12 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_d47d(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_BytecodeArray_12_12(host, this, value, mode);
    }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Code, mode: WriteBarrierMode) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_ExposedTrustedObject_Code_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_Code_13_13(host, this, value, mode);
    }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ExposedTrustedObject,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_4e8e(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_ExposedTrustedObject_8_13(host, this, value, mode);
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_RegExpData,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_0e66(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_RegExpData_7_7(host, this, value, mode);
    }
}

impl TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Code_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_4dd3(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_Union_Code_BytecodeArray_12_13(host, this, value, mode);
    }
}

impl TrustedPointerMember_WasmDispatchTable_5_5 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmDispatchTable,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_8ed2(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_WasmDispatchTable_5_5(host, this, value, mode);
    }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_4a42(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_WasmInternalFunction_3_3(host, this, value, mode);
    }
}

impl TrustedPointerMember_WasmSuspenderObject_6_6 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmSuspenderObject,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_f962(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_WasmSuspenderObject_6_6(host, this, value, mode);
    }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                Cast_4034(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_WasmTrustedInstanceData_4_4(host, this, value, mode);
    }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_acquire)
            == kNullTrustedPointerHandle
    }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_acquire)
            == kNullTrustedPointerHandle
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_acquire)
            == kNullTrustedPointerHandle
    }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_acquire)
            == kNullTrustedPointerHandle
    }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn is_unpublished(this: *const Self, mut isolate: IsolateForSandbox) -> bool {
        let handle = __atomic_base_u32_0::load(&raw const (*this).handle_.base.base, memory_order_acquire);
        if handle == kNullTrustedPointerHandle {
            return false;
        }
        let table: *const TrustedPointerTable = IsolateForSandbox::GetTrustedPointerTableFor(
            &raw mut isolate,
            TrustedPointerTagRange { first: 8, last: 13 },
        );
        TrustedPointerTable::IsUnpublished(table, handle)
    }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn clear(this: *mut Self, host: *mut HeapObject) {
        __atomic_base_u32_0::store(&raw mut (*this).handle_.base.base, kNullTrustedPointerHandle, memory_order_release);
    }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn clear(this: *mut Self, host: *mut HeapObject) {
        __atomic_base_u32_0::store(&raw mut (*this).handle_.base.base, kNullTrustedPointerHandle, memory_order_release);
    }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self, host: *mut HeapObject) {
        __atomic_base_u32_0::store(&raw mut (*this).handle_.base.base, kNullTrustedPointerHandle, memory_order_release);
    }
}

impl TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    #[inline]
    pub unsafe fn clear(this: *mut Self, host: *mut HeapObject) {
        __atomic_base_u32_0::store(&raw mut (*this).handle_.base.base, kNullTrustedPointerHandle, memory_order_release);
    }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self, host: *mut HeapObject) {
        __atomic_base_u32_0::store(&raw mut (*this).handle_.base.base, kNullTrustedPointerHandle, memory_order_release);
    }
}

impl TrustedPointerMember_BytecodeArray_12_12 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

impl TrustedPointerMember_WasmDispatchTable_5_5 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

impl TrustedPointerMember_WasmInternalFunction_3_3 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

impl TrustedPointerMember_WasmSuspenderObject_6_6 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

impl TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }
}

// TrustedPointerField provides static methods for reading and writing trusted
// pointers from HeapObjects.
//
// A pointer to a trusted object. When the sandbox is enabled, these are
// indirect pointers using the TrustedPointerTable (TPT). When the sandbox
// is disabled, they are regular tagged pointers. They must always point to an
// ExposedTrustedObject as (only) these objects can be referenced through the
// trusted pointer table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerField {
    pub _empty: u8,
}

// TrustedPointerMember is a type wrapping a trusted pointer.
//
// This is a member version of TrustedPointerField, similar to TaggedMember vs.
// TaggedField.
//
// TODO(leszeks): Remove TrustedPointerField (and update these comments) when
// all objects are ported.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_BytecodeArray_12_12 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePointerMember {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_ExposedTrustedObject_8_13 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_RegExpData_7_7 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_WasmDispatchTable_5_5 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_WasmInternalFunction_3_3 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_WasmSuspenderObject_6_6 {
    pub handle_: atomic_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerMember_WasmTrustedInstanceData_4_4 {
    pub handle_: atomic_u32,
}

impl TrustedPointerMember_BytecodeArray_12_12 {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle_: atomic_u32::new_u32(kNullTrustedPointerHandle) } }
}

impl CodePointerMember {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle_: atomic_u32::new_u32(kNullTrustedPointerHandle) } }
}

impl TrustedPointerMember_ExposedTrustedObject_8_13 {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle_: atomic_u32::new_u32(kNullTrustedPointerHandle) } }
}

impl TrustedPointerMember_RegExpData_7_7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { handle_: atomic_u32::new_u32(kNullTrustedPointerHandle) } }
}
