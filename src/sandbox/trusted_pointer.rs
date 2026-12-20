// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-inl.h, src/sandbox/trusted-pointer.h

use crate::include::v8_internal::{TagRange, kHeapObjectTag, kNullAddress, kNullTrustedPointerHandle};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__atomic::memory_order::{memory_order_, memory_order_acquire, memory_order_release};
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::common::globals::{AcquireLoadTag, kAcquireLoad};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    TryCast_c22b, internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_Code_BytecodeArray, Tagged_Union_Smi_WasmFunctionData,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{Union_Code_BytecodeArray_Undefined, internal_Union_e13b5};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{
    TrustedPointerTag, kBytecodeArrayTrustedPointerTag, kRegExpDataTrustedPointerTag,
    kWasmCapiFunctionDataTrustedPointerTag,
};
use crate::src::wasm::wasm_objects::{WasmFunctionData, WasmInternalFunction};

// Include the non-inl header before the rest of the headers.

/// Initialize the 'self' trusted pointer that contains a reference back to the
/// owning object through its trusted pointer table entry.
///
/// Only available when the sandbox is enabled.
#[inline(always)]
pub unsafe fn InitSelfTrustedPointerField(
    field_address: usize,
    mut isolate: IsolateForSandbox,
    host: Tagged_HeapObject,
    tag: TrustedPointerTag,
    opt_publishing_scope: *mut TrustedPointerPublishingScope,
) {
    let space = IsolateForSandbox::GetTrustedPointerTableSpaceFor(&raw mut isolate, TagRange::new(tag), host.address());
    let handle = TrustedPointerTable::AllocateAndInitializeEntry(
        IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange::new(tag)),
        space,
        host.base.ptr(),
        tag,
        opt_publishing_scope,
    );
    // Use a Release_Store to ensure that the store of the pointer into the table
    // is not reordered after the store of the handle. Otherwise, other threads
    // may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomicImpl::<i32>::Release_Store_u32(location, handle);
}

#[inline(always)]
pub unsafe fn internal_ResolveTrustedPointerHandle_u32_IsolateForSandbox_51_deb59<const N: u16>(
    handle: u32,
    mut isolate: IsolateForSandbox,
) -> Tagged_Object {
    let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange { first: N, last: N })
        as *const TrustedPointerTable;
    Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, TagRange { first: N, last: N }))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_12_13(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 },
    ) as *const TrustedPointerTable;
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 },
    ))
}

#[inline(always)]
pub unsafe fn internal_ResolveTrustedPointerHandle_u32_IsolateForSandbox_51_1f24b<const N: u16>(
    handle: u32,
    mut isolate: IsolateForSandbox,
) -> Tagged_Object {
    let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange { first: N, last: N })
        as *const TrustedPointerTable;
    Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, TagRange { first: N, last: N }))
}

#[inline(always)]
pub unsafe fn ResolveTrustedPointerHandle_8_9(handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
    let table = IsolateForSandbox::GetTrustedPointerTableFor(
        &raw mut isolate,
        TagRange { first: 8, last: kWasmCapiFunctionDataTrustedPointerTag },
    ) as *const TrustedPointerTable;
    Tagged_Object::new_usize(TrustedPointerTable::Get(
        table,
        handle,
        TagRange { first: 8, last: kWasmCapiFunctionDataTrustedPointerTag },
    ))
}

#[inline(always)]
pub unsafe fn internal_ReadTrustedPointerHandle_u32_IsolateForSandbox_59_11127<const N: u16>(
    handle: u32,
    isolate: IsolateForSandbox,
) -> Tagged_Object {
    internal_ResolveTrustedPointerHandle_u32_IsolateForSandbox_51_deb59::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_12_13(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_12_13(handle, isolate)
}

#[inline(always)]
pub unsafe fn internal_ReadTrustedPointerHandle_u32_IsolateForSandbox_59_4ba57<const N: u16>(
    handle: u32,
    isolate: IsolateForSandbox,
) -> Tagged_Object {
    internal_ResolveTrustedPointerHandle_u32_IsolateForSandbox_51_1f24b::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn ReadTrustedPointerHandle_8_9(handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
    ResolveTrustedPointerHandle_8_9(handle, isolate)
}

/// Reads the TrustedPointerHandle from the field and loads the Object
/// referenced by this handle from the trusted pointer table. The given
/// TrustedPointerTagRange specifies the expected type of object.
///
/// Only available when the sandbox is enabled.
#[inline(always)]
pub unsafe fn internal_ReadTrustedPointerField_usize_IsolateForSandbox_AcquireLoadTag_67_3e6db<const N: u16>(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomicImpl::<i32>::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    internal_ReadTrustedPointerHandle_u32_IsolateForSandbox_59_11127::<N>(handle, isolate)
}

#[inline(always)]
pub unsafe fn internal_ReadTrustedPointerField_usize_IsolateForSandbox_AcquireLoadTag_67_15d97<const N: u16>(
    field_address: usize,
    isolate: IsolateForSandbox,
    p3: AcquireLoadTag,
) -> Tagged_Object {
    // Load the trusted pointer handle from the object.
    // Technically, we could use memory_order_consume here as the loads are
    // dependent, but that appears to be deprecated in favor of acquire ordering.
    let location = field_address as *mut u32;
    let handle = AsAtomicImpl::<i32>::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    internal_ReadTrustedPointerHandle_u32_IsolateForSandbox_59_4ba57::<N>(handle, isolate)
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
    let handle = AsAtomicImpl::<i32>::Acquire_Load_u32(location);
    if handle == kNullTrustedPointerHandle {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    ReadTrustedPointerHandle_8_9(handle, isolate)
}

impl TrustedPointerField {
    #[inline]
    pub unsafe fn internal_ReadTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_ad783<
        T: Copy,
        const N: u16,
    >(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        let object =
            Self::internal_ReadMaybeEmptyTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_afd2d::<
                T,
                N,
            >(host, offset, isolate, acquire_load)
            .base;
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<T>(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn internal_ReadTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_9e837<
        T: Copy,
        const N: u16,
    >(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        let object =
            Self::internal_ReadMaybeEmptyTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_45be9::<
                T,
                N,
            >(host, offset, isolate, acquire_load)
            .base;
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<T>(object, SourceLocation::CurrentIfDebug())
    }

    /// Like ReadTrustedPointerField, but if the field is cleared, this will
    /// return Smi::zero().
    #[inline]
    pub unsafe fn internal_ReadMaybeEmptyTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_afd2d<
        T: Copy,
        const N: u16,
    >(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object> {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address = HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = internal_ReadTrustedPointerField_usize_IsolateForSandbox_AcquireLoadTag_67_3e6db::<N>(
            field_address,
            isolate,
            kAcquireLoad,
        );
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f::<T>(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn internal_ReadMaybeEmptyTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_45be9<
        T: Copy,
        const N: u16,
    >(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        p4: AcquireLoadTag,
    ) -> internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object> {
        // Reading a TrustedPointer field is just a ReadTrustedPointerField with the
        // proper tag.
        let field_address = HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = internal_ReadTrustedPointerField_usize_IsolateForSandbox_AcquireLoadTag_67_15d97::<N>(
            field_address,
            isolate,
            kAcquireLoad,
        );
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f::<T>(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ReadTrustedPointerField_8_9(
        host: Tagged_HeapObject,
        offset: usize,
        isolate: IsolateForSandbox,
        acquire_load: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<WasmFunctionData, Tagged_HeapObject> {
        let object = Self::ReadMaybeEmptyTrustedPointerField_8_9(host, offset, isolate, acquire_load).base;
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmFunctionData>(
            object,
            SourceLocation::CurrentIfDebug(),
        )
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
        let field_address = HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize);
        let object = ReadTrustedPointerField_8_9(field_address, isolate, kAcquireLoad);
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f::<WasmFunctionData>(
            object,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn IsTrustedPointerFieldUnpublished_IsolateForSandbox(
        host: Tagged_HeapObject,
        offset: usize,
        tag_range: TagRange,
        mut isolate: IsolateForSandbox,
    ) -> bool {
        let handle = AsAtomicImpl::<i32>::Acquire_Load_u32(
            HeapObject::ptr(host.op_arrow()).wrapping_add(offset).wrapping_sub(kHeapObjectTag as usize) as *mut u32,
        );
        if handle == kNullTrustedPointerHandle {
            return false;
        }
        let table =
            IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, tag_range) as *const TrustedPointerTable;
        TrustedPointerTable::IsUnpublished(table, handle)
    }
}

impl TrustedPointerMember<RegExpData> {
    /// Currently, trusted pointer loads/stores always use acquire/release
    /// semantics as the under-the-hood indirect pointer loads/stores use
    /// acquire/release loads/stores anyway.
    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_RegExpData(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_c3d49<RegExpData, Tagged_HeapObject>,
    ) {
        Self::ctor_AllocationWitness_ref_Tagged_RegExpData_WriteBa(
            this,
            witness,
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_RegExpData_WriteBa(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_c3d49<RegExpData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        (*this).handle_ =
            __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(kNullTrustedPointerHandle);
        Self::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<{ kRegExpDataTrustedPointerTag }>(
            this,
            AllocationWitness::object(witness),
            value,
            mode,
        );
    }
}

impl TrustedPointerMember<WasmInternalFunction> {
    #[inline]
    pub unsafe fn internal_ctor_AllocationWitness_ref_Tagged_WasmInternalFuncti_4e04f(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_c3d49<WasmInternalFunction, Tagged_HeapObject>,
    ) {
        Self::internal_ctor_AllocationWitness_ref_Tagged_WasmInternalFuncti_a27fa(
            this,
            witness,
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AllocationWitness_ref_Tagged_WasmInternalFuncti_a27fa(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_c3d49<WasmInternalFunction, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        (*this).handle_ =
            __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(kNullTrustedPointerHandle);
        Self::internal_store_HeapObject_ptr_T_WriteBarrierMode_7faff::<3>(
            this,
            AllocationWitness::object(witness),
            value,
            mode,
        );
    }
}

impl TrustedPointerMember_Union_Code_BytecodeArray_12_13 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        maybe_value: internal_Tagged_351e1<Union_Code_BytecodeArray_Undefined, Tagged_HeapObject>,
    ) {
        Self::ctor_WriteBarrierMode(this, witness, maybe_value, AllocationWitness::write_barrier_mode(witness));
    }

    #[inline]
    pub unsafe fn ctor_WriteBarrierMode(
        this: *mut Self,
        witness: *const AllocationWitness,
        maybe_value: internal_Tagged_351e1<Union_Code_BytecodeArray_Undefined, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        (*this).handle_ =
            __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(kNullTrustedPointerHandle);
        let mut value = Tagged_Union_Code_BytecodeArray::internal_new_2bde7();
        if TryCast_c22b(maybe_value, &raw mut value) {
            Self::store_Tagged_Union_Code_BytecodeArray(this, AllocationWitness::object(witness), value, mode);
        } else {
            Self::clear(this, AllocationWitness::object(witness));
        }
    }

    #[inline]
    pub unsafe fn store_Tagged_Union_Code_BytecodeArray(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Code_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_Tagged_Union_Code_BytecodeArray(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn Acquire_Load_maybe_empty(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        let handle = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).handle_.base.base,
            memory_order_::acquire,
        );
        if handle == kNullTrustedPointerHandle {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        ReadTrustedPointerHandle_12_13(handle, isolate)
    }

    #[inline]
    pub unsafe fn Release_Store_Tagged_Union_Code_BytecodeArray(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Code_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<Code, BytecodeArray>,
                    ExposedTrustedObject,
                >(value, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::ForTrustedPointer_Union_Code_BytecodeArray_12_13(host, this, value, mode);
    }
}

impl<T: Copy> TrustedPointerMember<T> {
    /// Both load/store and Acquire_Load/Release_Store are provided to override the
    /// corresponding TaggedMember base class methods.
    #[inline]
    pub unsafe fn internal_load_IsolateForSandbox_const_10bbf<const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        Self::internal_Acquire_Load_IsolateForSandbox_const_3d039::<N>(this, isolate)
    }

    #[inline]
    pub unsafe fn internal_load_IsolateForSandbox_const_69df5<const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        Self::internal_Acquire_Load_IsolateForSandbox_const_89c8d::<N>(this, isolate)
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b<const N: u16>(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_feb2d::<N>(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_7faff<const N: u16>(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_c3407::<N, N>(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_IsolateForSandbox_const_3d039<const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<T>(
            internal_ReadTrustedPointerHandle_u32_IsolateForSandbox_59_11127::<N>(
                __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).handle_.base.base,
                    memory_order_::acquire,
                ),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_IsolateForSandbox_const_89c8d<const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<T>(
            internal_ReadTrustedPointerHandle_u32_IsolateForSandbox_59_4ba57::<N>(
                __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).handle_.base.base,
                    memory_order_::acquire,
                ),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_feb2d<const N: u16>(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                internal_Cast_T_SourceLocation_520_d1ea1::<T, ExposedTrustedObject>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::internal_ForTrustedPointer_HeapObject_ptr_T_T_WriteBarrierMode_284_3b801::<T, N>(
            host, this, value, mode,
        );
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_c3407<const N: u16, const M: u16>(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).handle_.base.base,
            ExposedTrustedObject::self_trusted_pointer_handle(
                internal_Cast_T_SourceLocation_520_d1ea1::<T, ExposedTrustedObject>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            memory_order_release,
        );
        WriteBarrier::internal_ForTrustedPointer_HeapObject_ptr_T_T_WriteBarrierMode_284_fd2bf::<T, N, M>(
            host, this, value, mode,
        );
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).handle_.base.base,
            memory_order_acquire,
        ) == kNullTrustedPointerHandle
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, host: *mut HeapObject) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).handle_.base.base,
            kNullTrustedPointerHandle,
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).handle_ as usize }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            handle_: __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(
                kNullTrustedPointerHandle,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl TrustedPointerMember<ExposedTrustedObject> {
    #[inline]
    pub unsafe fn load_if_published(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        Self::Acquire_Load_if_published(this, isolate)
    }

    #[inline]
    pub unsafe fn Acquire_Load_if_published(this: *const Self, mut isolate: IsolateForSandbox) -> Tagged_Object {
        let handle = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).handle_.base.base,
            memory_order_::acquire,
        );
        if handle == kNullTrustedPointerHandle {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange { first: 8, last: 13 })
            as *const TrustedPointerTable;
        let pointer = TrustedPointerTable::GetIfPublished(table, handle, TagRange { first: 8, last: 13 });
        if pointer == kNullAddress {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        Tagged_Object::new_usize(pointer)
    }

    #[inline]
    pub unsafe fn is_unpublished(this: *const Self, mut isolate: IsolateForSandbox) -> bool {
        let handle = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).handle_.base.base,
            memory_order_acquire,
        );
        if handle == kNullTrustedPointerHandle {
            return false;
        }
        let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, TagRange { first: 8, last: 13 })
            as *const TrustedPointerTable;
        TrustedPointerTable::IsUnpublished(table, handle)
    }
}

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
    pub handle_: __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    pub _of: std::marker::PhantomData<T>,
}

pub type TrustedPointerMember_Union_Code_BytecodeArray_12_13 =
    TrustedPointerMember<internal_Union_e13b5<Code, BytecodeArray>>;
