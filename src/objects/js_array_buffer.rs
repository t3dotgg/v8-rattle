// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-array-buffer-inl.h, src/objects/js-array-buffer.cc, src/objects/js-array-buffer.h

use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView};
use crate::include::v8_internal::{
    kArrayBufferExtensionTag, kHeapObjectTag, kMaxSafeBufferSizeForSandbox, kNullAddress, kNullExternalPointerHandle,
};
use crate::include::v8_maybe::{Just_bool_148, Maybe_ShouldThrow, Maybe_bool, Nothing_bool, kNullMaybe};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_908c5;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::bit_field::{
    BitField_ImmutableFlag_5_1, BitField_bool_0_1, BitField_bool_1_1, BitField_bool_1_1_usize, BitField_bool_2_1,
    BitField_u8_0_1_usize, BitField_usize_2_62_usize,
};
use crate::src::base::logging::{CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::RoundDown_usize;
use crate::src::base::strong_alias::{ImmutableFlag, InitializedFlag, ResizableFlag, SharedFlag};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    AcquireLoadTag, ExternalArrayType, PtrComprCageBase, ReleaseStoreTag, ShouldThrow, TypedArrayAccessMode,
    allocation_type, kDontThrow, kEmbedderDataSlotSize, kExternalBigInt64Array, kExternalBigUint64Array,
    kExternalFloat16Array, kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array,
    kExternalInt8Array, kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray,
    kReleaseStore, typed_array_access_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::common::ptr_compr::GetPtrComprCageBase_Tagged_HeapObject;
use crate::src::copies::base::logging::{CmpEQImpl_Age_Age, CmpEQImpl_GcState_GcState, CmpNEImpl_GcState_GcState};
use crate::src::copies::lib::__atomic::atomic::{
    __Cr___atomic_base_Bits_0_0f223, __Cr___atomic_base_Bits_0_6f306, __Cr_atomic_Bits_2f9d3, __Cr_atomic_Bits_3ea7b,
    __atomic_base_GcState_0, atomic_GcState,
};
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_MessageTemplate};
use crate::src::copies::lib::__utility::pair::pair_ExternalArrayType_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Cell, DirectHandle_JSAny, DirectHandle_JSArrayBuffer, DirectHandle_JSObject,
    DirectHandle_JSTypedArray, DirectHandle_Map, DirectHandle_Object, DirectHandle_String_, HandleScope,
    Handle_JSArrayBuffer, Handle_Object,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSTypedArray;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bit_field_group::{internal_BitFieldGroup_Bits_u32_3370d, internal_BitFieldGroup_Bits_u32_b32ab};
use crate::src::objects::casting::{
    Cast_17bb, Cast_Cell_HeapObject_Tagged, Cast_JSArrayBuffer_6400, Cast_JSArrayBuffer_Object_Tagged,
    Cast_JSTypedArray_HeapObject_Tagged, Cast_JSTypedArray_Object_DirectHandle, Cast_JSTypedArray_Object_Tagged,
    Cast_String__Name_DirectHandle,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, ElementsKindToByteSize, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS,
    FLOAT64_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS,
    UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::{
    HeapObject, IsCell_Tagged_HeapObject, IsJSTypedArray, IsJSTypedArray_Tagged_HeapObject, IsString,
};
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::{JSAPIObjectWithEmbedderSlots, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::{MapUpdater, map_updater_instance_type_change};
use crate::src::objects::objects::{
    GetShouldThrow, IsMinusZero, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    enforce_define_semantics,
};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak_JSArrayBufferView, Tagged_Cell, Tagged_FixedArrayBase, Tagged_HeapObject, Tagged_JSArrayBuffer,
    Tagged_JSArrayBufferView, Tagged_JSObject, Tagged_JSTypedArray, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_Union_Smi_ByteArray, Tagged_ac1b,
};
use crate::src::objects::tagged_field::{
    TaggedMember_JSArrayBuffer, TaggedMember_Union_Smi_ByteArray, TaggedMember_f77a, UnalignedValueMember_usize,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::ExternalPointerMember_97_97;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_ManagedResource};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::EmptyBackingStoreBuffer;
use crate::src::utils::allocation::{AllocatePageSize, Malloced};
use crate::src::utils::utils::RoundUpToPageSize;
use std::mem::offset_of;

impl JSArrayBuffer {
    #[inline]
    pub unsafe fn views_or_detach_key(this: *const Self) -> Tagged_ac1b { (*this).views_or_detach_key_.load() }

    #[inline]
    pub unsafe fn set_views_or_detach_key(this: *mut Self, value: Tagged_ac1b, mode: WriteBarrierMode) {
        TaggedMember_f77a::store(
            &raw mut (*this).views_or_detach_key_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize { Self::byte_length_unchecked(this) }

    #[inline]
    pub unsafe fn byte_length_unchecked(this: *const Self) -> usize {
        HeapObject::ReadBoundedSizeField(&raw const (*this).base.base.base.base, offset_of!(Self, raw_byte_length_))
    }

    #[inline]
    pub unsafe fn set_byte_length(this: *mut Self, value: usize) {
        HeapObject::WriteBoundedSizeField(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_byte_length_),
            value,
        );
    }

    #[inline]
    pub unsafe fn max_byte_length(this: *const Self) -> usize {
        HeapObject::ReadBoundedSizeField(&raw const (*this).base.base.base.base, offset_of!(Self, raw_max_byte_length_))
    }

    #[inline]
    pub unsafe fn set_max_byte_length(this: *mut Self, value: usize) {
        HeapObject::WriteBoundedSizeField(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_max_byte_length_),
            value,
        );
    }

    #[inline]
    pub unsafe fn backing_store(this: *const Self) -> *mut rt::c_void {
        Self::backing_store_PtrComprCageBase(
            this,
            GetPtrComprCageBase_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(
                &raw const (*this).base.base.base.base,
            )),
        )
    }

    #[inline]
    pub unsafe fn backing_store_PtrComprCageBase(this: *const Self, cage_base: PtrComprCageBase) -> *mut rt::c_void {
        let value = HeapObject::ReadSandboxedPointerField(
            &raw const (*this).base.base.base.base,
            offset_of!(Self, backing_store_),
            cage_base,
        );
        value as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn set_backing_store(this: *mut Self, isolate: *mut Isolate, value: *mut rt::c_void) {
        let addr = value as usize;
        HeapObject::WriteSandboxedPointerField(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, backing_store_),
            isolate,
            addr,
        );
    }

    #[inline]
    pub unsafe fn GetBackingStore(this: *const Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        let ext = Self::extension(this);
        if ext.is_null() {
            __Cr_shared_ptr_BackingStore_908c5::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            ArrayBufferExtension::backing_store(ext)
        }
    }

    #[inline]
    pub unsafe fn GetByteLength(this: *const Self) -> usize {
        let is_shared_ = Self::is_shared(this);
        let is_resizable = Self::is_resizable_by_js(this);
        let ext = Self::extension(this);
        if *SharedFlag::to_bool_ref(&raw const is_shared_) && *ResizableFlag::to_bool_ref(&raw const is_resizable) {
            // The extension might be null if the byte length is read after allocation
            // but before the backing store is attached (e.g., during memory
            // measurement).
            if ext.is_null() {
                return 0;
            }
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(
                *SharedFlag::to_bool_ref(&ArrayBufferExtension::is_shared(ext))
                    && *ResizableFlag::to_bool_ref(&ArrayBufferExtension::is_resizable_by_js(ext)),
                V8_Fatal,
                c"ext->is_shared() && ext->is_resizable_by_js()"
            );
            return BackingStore::byte_length(
                rt::scoped(ArrayBufferExtension::backing_store(ext)).0.op_arrow(),
                memory_order_seq_cst,
            );
        }
        Self::byte_length(this)
    }

    #[inline]
    pub unsafe fn init_extension(this: *mut Self) {
        // The extension field is lazily-initialized, so set it to null initially.
        AsAtomic32::Relaxed_Store_u32(Self::extension_handle_location(this), kNullExternalPointerHandle);
    }

    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut ArrayBufferExtension {
        HeapObject::ReadExternalPointerField_97_97(
            &raw const (*this).base.base.base.base,
            offset_of!(Self, extension_),
            IsolateForSandbox::new_Isolate(Isolate::Current()),
        ) as *mut ArrayBufferExtension
    }

    #[inline]
    pub unsafe fn set_extension_Isolate(this: *mut Self, isolate: *mut Isolate, extension: *mut ArrayBufferExtension) {
        HeapObject::InitExternalPointerField_97(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, extension_),
            IsolateForSandbox::new_Isolate(isolate),
            extension as usize,
            UPDATE_WRITE_BARRIER,
        );
        WriteBarrier::ForArrayBufferExtension_Isolate(
            isolate,
            Tagged_JSArrayBuffer::new_JSArrayBuffer_ptr(this),
            extension,
        );
    }

    #[inline]
    pub unsafe fn extract_extension(
        this: *mut Self,
        isolate: *mut Isolate,
        disallow_gc: DisallowGarbageCollection,
    ) -> *mut ArrayBufferExtension {
        let handle = AsAtomic32::Relaxed_Load_u32(Self::extension_handle_location(this));
        if handle == kNullExternalPointerHandle {
            return std::ptr::null_mut::<ArrayBufferExtension>();
        }
        ExternalPointerTable::Exchange(
            Isolate::external_pointer_table(isolate),
            handle,
            kNullAddress,
            kArrayBufferExtensionTag,
        ) as *mut ArrayBufferExtension
    }

    #[inline]
    pub unsafe fn extension_handle_location(this: *const Self) -> *mut u32 {
        ExternalPointerMember_97_97::storage_address(&raw const (*this).extension_) as *mut u32
    }

    #[inline]
    pub unsafe fn views(this: *const Self) -> Tagged_MaybeObject {
        if Self::has_detach_key(this) {
            return Tagged_MaybeObject::new_Smi(Self::kManyViews);
        }
        let res = Tagged_MaybeObject::new_0de9(Self::views_or_detach_key(this));
        res
    }

    #[inline]
    pub unsafe fn set_views(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        Self::set_views_or_detach_key(this, Cast_17bb(value, SourceLocation::CurrentIfDebug()), mode);
    }

    #[inline]
    pub unsafe fn detach_key(this: *const Self) -> Tagged_Cell {
        Cast_Cell_HeapObject_Tagged(
            Self::views_or_detach_key(this).base.GetHeapObjectAssumeStrong(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_detach_key(this: *mut Self, value: Tagged_Cell, mode: WriteBarrierMode) {
        Self::set_views_or_detach_key(this, Tagged_ac1b::new_Cell(value), mode);
    }

    #[inline]
    pub unsafe fn has_detach_key(this: *const Self) -> bool {
        let value = Tagged_MaybeObject::new_0de9(Self::views_or_detach_key(this));
        value.base.IsStrong() && IsCell_Tagged_HeapObject(value.base.GetHeapObjectAssumeStrong())
    }

    #[inline]
    pub unsafe fn DetachKey(this: *mut Self, isolate: *mut Isolate) -> Tagged_Object {
        if !Self::has_detach_key(this) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        Cell::value(Self::detach_key(this).op_arrow())
    }

    #[inline]
    pub unsafe fn AttachView(this: *mut Self, new_view: Tagged_JSArrayBufferView) {
        if !(*v8_flags.p()).track_array_buffer_views.to_bool() {
            return;
        }
        if *SharedFlag::to_bool_ref(&Self::is_shared(this)) || Self::has_detach_key(this) {
            return;
        }
        let current_views = Self::views(this);
        if current_views.base.op_eq_1_usize(Self::kManyViews.base) {
            return;
        }
        if current_views.base.IsCleared() || current_views.base.op_eq_1_usize(Self::kNoView.base) {
            Self::set_views(
                this,
                Tagged_MaybeObject::new_Weak_JSArrayBufferView(MakeWeak_JSArrayBufferView(new_view)),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        Self::set_views(this, Tagged_MaybeObject::new_Smi(Self::kManyViews), UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, bits: JSArrayBuffer_Bits) {
        __Cr___atomic_base_Bits_0_0f223::store(&raw mut (*this).bit_field_.base, bits, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> JSArrayBuffer_Bits {
        __Cr___atomic_base_Bits_0_0f223::load(&raw const (*this).bit_field_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn is_detachable(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn set_is_detachable(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_1_1(value));
    }

    #[inline]
    pub unsafe fn was_detached(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> SharedFlag { Self::bit_field(this).is_shared() }

    #[inline]
    pub unsafe fn set_is_shared(this: *mut Self, value: SharedFlag) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_shared(value));
    }

    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> ResizableFlag { Self::bit_field(this).is_resizable_by_js() }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(this: *mut Self, value: ResizableFlag) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_resizable_by_js(value));
        let extension = Self::extension(this);
        if !extension.is_null() {
            ArrayBufferExtension::set_is_resizable_by_js(extension, value);
        }
    }

    #[inline]
    pub unsafe fn is_immutable(this: *const Self) -> bool {
        *ImmutableFlag::base_value_be7c9(&mut Self::bit_field(this).is_immutable())
    }

    #[inline]
    pub unsafe fn set_is_immutable(this: *mut Self, value: ImmutableFlag) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_immutable(value));
    }

    #[inline]
    pub unsafe fn was_detached_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> bool {
        __Cr___atomic_base_Bits_0_0f223::load(&raw const (*this).bit_field_.base, memory_order_acquire).was_detached()
    }

    #[inline]
    pub unsafe fn set_was_detached(this: *mut Self, value: bool, p2: ReleaseStoreTag) {
        __Cr___atomic_base_Bits_0_0f223::store(
            &raw mut (*this).bit_field_.base,
            Self::bit_field(this).with_was_detached(value),
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let mut backing_store = Self::GetBackingStore(this);
        let _backing_store = rt::guard(&raw mut backing_store);
        let is_empty: bool = !backing_store.to_bool() || BackingStore::IsEmpty(backing_store.op_arrow());
        is_empty
    }
}

impl JSArrayBufferView {
    #[inline]
    pub unsafe fn buffer(this: *const Self) -> Tagged_JSArrayBuffer { (*this).buffer_.load() }

    #[inline]
    pub unsafe fn set_buffer(this: *mut Self, value: Tagged_JSArrayBuffer, mode: WriteBarrierMode) {
        TaggedMember_JSArrayBuffer::store(&raw mut (*this).buffer_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> JSArrayBufferView_Bits {
        __Cr___atomic_base_Bits_0_6f306::load(&raw const (*this).bit_field_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: JSArrayBufferView_Bits) {
        __Cr___atomic_base_Bits_0_6f306::store(&raw mut (*this).bit_field_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn byte_offset(this: *const Self) -> usize {
        HeapObject::ReadBoundedSizeField(&raw const (*this).base.base.base.base, offset_of!(Self, raw_byte_offset_))
    }

    #[inline]
    pub unsafe fn set_byte_offset(this: *mut Self, value: usize) {
        HeapObject::WriteBoundedSizeField(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_byte_offset_),
            value,
        );
    }

    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize {
        HeapObject::ReadBoundedSizeField(&raw const (*this).base.base.base.base, offset_of!(Self, raw_byte_length_))
    }

    #[inline]
    pub unsafe fn set_byte_length(this: *mut Self, value: usize) {
        HeapObject::WriteBoundedSizeField(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_byte_length_),
            value,
        );
    }

    #[inline]
    pub unsafe fn WasDetached(this: *const Self) -> bool { JSArrayBuffer::was_detached(Self::buffer(this).op_arrow()) }

    #[inline]
    pub unsafe fn IsDetachedOrOutOfBounds(this: *const Self) -> bool {
        let backing_buffer = Self::buffer(this);
        if JSArrayBuffer::was_detached(backing_buffer.op_arrow()) {
            return true;
        }
        if !Self::is_backed_by_rab(this) {
            // TypedArrays backed by GSABs or regular AB/SABs are never out of bounds.
            // This shortcut is load-bearing; this enables determining
            // IsDetachedOrOutOfBounds without consulting the BackingStore.
            return false;
        }
        let buffer_byte_length = BackingStore::byte_length(
            rt::scoped(JSArrayBuffer::GetBackingStore(backing_buffer.op_arrow())).0.op_arrow(),
            memory_order_relaxed,
        );
        // Length-tracking ArrayBufferViews have byte_length() == 0, so this math
        // works.
        Self::byte_offset(this).wrapping_add(Self::byte_length(this)) > buffer_byte_length
    }

    #[inline]
    pub unsafe fn is_length_tracking(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn set_is_length_tracking(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn is_backed_by_rab(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn set_is_backed_by_rab(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_1_1(value));
    }

    #[inline]
    pub unsafe fn IsVariableLength(this: *const Self) -> bool {
        Self::is_length_tracking(this) || Self::is_backed_by_rab(this)
    }
}

impl JSTypedArray {
    // static
    #[inline]
    pub unsafe fn TypeAndElementSizeFor(kind: ElementsKind) -> pair_ExternalArrayType_usize {
        match kind {
            UINT8_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint8Array, size_of::<u8>())
            }
            INT8_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalInt8Array, size_of::<i8>())
            }
            UINT16_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint16Array, size_of::<u16>())
            }
            INT16_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalInt16Array, size_of::<i16>())
            }
            UINT32_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint32Array, size_of::<u32>())
            }
            INT32_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalInt32Array, size_of::<i32>())
            }
            BIGUINT64_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalBigUint64Array, size_of::<usize>())
            }
            BIGINT64_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalBigInt64Array, size_of::<isize>())
            }
            UINT8_CLAMPED_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint8ClampedArray, size_of::<u8>())
            }
            FLOAT32_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalFloat32Array, size_of::<f32>())
            }
            FLOAT64_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalFloat64Array, size_of::<f64>())
            }
            FLOAT16_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalFloat16Array, size_of::<u16>())
            }
            RAB_GSAB_UINT8_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint8Array, size_of::<u8>())
            }
            RAB_GSAB_INT8_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalInt8Array, size_of::<i8>())
            }
            RAB_GSAB_UINT16_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint16Array, size_of::<u16>())
            }
            RAB_GSAB_INT16_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalInt16Array, size_of::<i16>())
            }
            RAB_GSAB_UINT32_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint32Array, size_of::<u32>())
            }
            RAB_GSAB_INT32_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalInt32Array, size_of::<i32>())
            }
            RAB_GSAB_BIGUINT64_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalBigUint64Array, size_of::<usize>())
            }
            RAB_GSAB_BIGINT64_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalBigInt64Array, size_of::<isize>())
            }
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalUint8ClampedArray, size_of::<u8>())
            }
            RAB_GSAB_FLOAT32_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalFloat32Array, size_of::<f32>())
            }
            RAB_GSAB_FLOAT64_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalFloat64Array, size_of::<f64>())
            }
            RAB_GSAB_FLOAT16_ELEMENTS => {
                pair_ExternalArrayType_usize::new_ExternalArrayType_usize_0(kExternalFloat16Array, size_of::<u16>())
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn base_pointer(this: *const Self) -> Tagged_Union_Smi_ByteArray { (*this).base_pointer_.load() }

    #[inline]
    pub unsafe fn base_pointer_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_Union_Smi_ByteArray {
        TaggedMember_Union_Smi_ByteArray::Acquire_Load(&raw const (*this).base_pointer_)
    }

    #[inline]
    pub unsafe fn set_base_pointer(
        this: *mut Self,
        value: Tagged_Union_Smi_ByteArray,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_ByteArray::Release_Store(
            &raw mut (*this).base_pointer_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn external_pointer(this: *const Self) -> usize {
        Self::external_pointer_PtrComprCageBase(
            this,
            GetPtrComprCageBase_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(
                &raw const (*this).base.base.base.base.base,
            )),
        )
    }

    #[inline]
    pub unsafe fn external_pointer_PtrComprCageBase(this: *const Self, cage_base: PtrComprCageBase) -> usize {
        HeapObject::ReadSandboxedPointerField(
            &raw const (*this).base.base.base.base.base,
            offset_of!(Self, external_pointer_),
            cage_base,
        )
    }

    #[inline]
    pub unsafe fn set_external_pointer(this: *mut Self, isolate: *mut Isolate, value: usize) {
        HeapObject::WriteSandboxedPointerField(
            &raw mut (*this).base.base.base.base.base,
            offset_of!(Self, external_pointer_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn GetLengthOrOutOfBounds(this: *const Self, out_of_bounds: *mut bool) -> usize {
        if JSArrayBufferView::WasDetached(this as *const JSArrayBufferView) {
            return 0;
        }
        if JSArrayBufferView::IsVariableLength(this as *const JSArrayBufferView) {
            return Self::GetVariableLengthOrOutOfBounds(this, out_of_bounds);
        }
        rt::div(JSArrayBufferView::byte_length(this as *const JSArrayBufferView), Self::element_size(this))
    }

    #[inline]
    pub unsafe fn GetLength(this: *const Self) -> usize {
        let mut out_of_bounds: bool = false;
        Self::GetLengthOrOutOfBounds(this, &raw mut out_of_bounds)
    }

    #[inline]
    pub unsafe fn GetByteLength(this: *const Self) -> usize {
        if JSArrayBufferView::WasDetached(this as *const JSArrayBufferView) {
            return 0;
        }
        if JSArrayBufferView::IsVariableLength(this as *const JSArrayBufferView) {
            let mut out_of_bounds: bool = false;
            return Self::GetVariableByteLengthOrOutOfBounds(this, &raw mut out_of_bounds);
        }
        JSArrayBufferView::byte_length(this as *const JSArrayBufferView)
    }

    #[inline]
    pub unsafe fn IsOutOfBounds(this: *const Self) -> bool {
        let mut out_of_bounds: bool = false;
        Self::GetLengthOrOutOfBounds(this, &raw mut out_of_bounds);
        out_of_bounds
    }

    // static
    #[inline]
    pub unsafe fn ForFixedTypedArray(
        array_type: ExternalArrayType,
        element_size: *mut usize,
        element_kind: *mut ElementsKind,
    ) {
        match array_type {
            kExternalUint8Array => {
                *element_size = size_of::<u8>();
                *element_kind = UINT8_ELEMENTS;
                return;
            }
            kExternalInt8Array => {
                *element_size = size_of::<i8>();
                *element_kind = INT8_ELEMENTS;
                return;
            }
            kExternalUint16Array => {
                *element_size = size_of::<u16>();
                *element_kind = UINT16_ELEMENTS;
                return;
            }
            kExternalInt16Array => {
                *element_size = size_of::<i16>();
                *element_kind = INT16_ELEMENTS;
                return;
            }
            kExternalUint32Array => {
                *element_size = size_of::<u32>();
                *element_kind = UINT32_ELEMENTS;
                return;
            }
            kExternalInt32Array => {
                *element_size = size_of::<i32>();
                *element_kind = INT32_ELEMENTS;
                return;
            }
            kExternalBigUint64Array => {
                *element_size = size_of::<usize>();
                *element_kind = BIGUINT64_ELEMENTS;
                return;
            }
            kExternalBigInt64Array => {
                *element_size = size_of::<isize>();
                *element_kind = BIGINT64_ELEMENTS;
                return;
            }
            kExternalUint8ClampedArray => {
                *element_size = size_of::<u8>();
                *element_kind = UINT8_CLAMPED_ELEMENTS;
                return;
            }
            kExternalFloat32Array => {
                *element_size = size_of::<f32>();
                *element_kind = FLOAT32_ELEMENTS;
                return;
            }
            kExternalFloat64Array => {
                *element_size = size_of::<f64>();
                *element_kind = FLOAT64_ELEMENTS;
                return;
            }
            kExternalFloat16Array => {
                *element_size = size_of::<u16>();
                *element_kind = FLOAT16_ELEMENTS;
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ExternalPointerCompensationForOnHeapArray(cage_base: PtrComprCageBase) -> usize {
        cage_base.address()
    }

    #[inline]
    pub unsafe fn InitOnHeapDataPtrAfterDeserialization(this: *mut Self, isolate: *mut Isolate) {
        let offset: usize = (ByteArray::OffsetOfDataStart_ByteArray().wrapping_sub(kHeapObjectTag) as usize)
            .wrapping_add(JSArrayBufferView::byte_offset(this as *const JSArrayBufferView));
        Self::set_external_pointer(
            this,
            isolate,
            offset.wrapping_add(Self::ExternalPointerCompensationForOnHeapArray(PtrComprCageBase::new_Isolate_ptr(
                isolate,
            ))),
        );
    }

    #[inline]
    pub unsafe fn DataPtr(this: *mut Self) -> *mut rt::c_void {
        // Zero-extend Tagged_t to Address according to current compression scheme
        // so that the addition with |external_pointer| (which already contains
        // compensated offset value) will decompress the tagged value.
        // See JSTypedArray::ExternalPointerCompensationForOnHeapArray() for details.
        Self::external_pointer(this).wrapping_add(Self::base_pointer(this).base.base.ptr() as u32 as usize)
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn SetOffHeapDataPtr(this: *mut Self, isolate: *mut Isolate, base: *mut rt::c_void, offset: usize) {
        let address: usize = (base as usize).wrapping_add(offset);
        Self::set_external_pointer(this, isolate, address);
        // This is the only spot in which the `base_pointer` field can be mutated
        // after object initialization. Note this can happen at most once, when
        // `JSTypedArray::GetBuffer` transitions from an on- to off-heap
        // representation.
        // To play well with Turbofan concurrency requirements, `base_pointer` is set
        // with a release store, after external_pointer has been set.
        Self::set_base_pointer(
            this,
            Tagged_Union_Smi_ByteArray::new_Smi(Smi::zero()),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn is_on_heap(this: *const Self) -> bool {
        // Keep synced with `is_on_heap(AcquireLoadTag)`.
        Self::base_pointer(this).base.base.op_ne_1_usize(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn is_on_heap_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> bool {
        // Keep synced with `is_on_heap()`.
        // Note: For Turbofan concurrency requirements, it's important that this
        // function reads only `base_pointer`.
        Self::base_pointer_AcquireLoadTag(this, tag).base.base.op_ne_1_usize(Smi::zero().base)
    }

    // static
    #[inline]
    pub unsafe fn Validate(
        isolate: *mut Isolate,
        receiver: DirectHandle_Object,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> MaybeDirectHandle_JSTypedArray {
        if !IsJSTypedArray(receiver.op_deref()) {
            let message: MessageTemplate = message_template::kNotTypedArray;
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate__), message).op_deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSTypedArray::new(kNullMaybe);
        }
        // All errors throw the same message. In theory we could be more specific
        // here. However, many of the fast-paths do not distinguish and we'd rather be
        // consistent.
        let message: MessageTemplate = if access_mode == typed_array_access_mode::kWrite {
            message_template::kTypedArrayValidateWriteErrorOperation
        } else {
            message_template::kTypedArrayValidateErrorOperation
        };
        let array = Cast_JSTypedArray_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
        if JSArrayBufferView::WasDetached(array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView) {
            let operation = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                method_name,
                allocation_type::kYoung,
            ));
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_String_(Isolate::factory(isolate___2), message, operation)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSTypedArray::new(kNullMaybe);
        }
        if access_mode == typed_array_access_mode::kWrite
            && JSArrayBuffer::is_immutable(
                Cast_JSArrayBuffer_6400(
                    JSArrayBufferView::buffer(array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            method_name,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSTypedArray::new(kNullMaybe);
        }
        if JSArrayBufferView::IsVariableLength(array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView)
            && Self::IsOutOfBounds(array.op_arrow().op_arrow().op_arrow())
        {
            let operation = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                method_name,
                allocation_type::kYoung,
            ));
            let isolate___4 = isolate;
            Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_String_(Isolate::factory(isolate___4), message, operation)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSTypedArray::new(kNullMaybe);
        }
        // spec describes to return `buffer`, but it may disrupt current
        // implementations, and it's much useful to return array for now.
        MaybeDirectHandle_JSTypedArray::new_JSTypedArray(array)
    }
}

impl JSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn data_pointer(this: *const Self) -> *mut rt::c_void {
        Self::data_pointer_PtrComprCageBase(
            this,
            GetPtrComprCageBase_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(
                &raw const (*this).base.base.base.base.base,
            )),
        )
    }

    #[inline]
    pub unsafe fn data_pointer_PtrComprCageBase(this: *const Self, cage_base: PtrComprCageBase) -> *mut rt::c_void {
        let value = HeapObject::ReadSandboxedPointerField(
            &raw const (*this).base.base.base.base.base,
            offset_of!(Self, data_pointer_),
            cage_base,
        );
        value as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn set_data_pointer(this: *mut Self, isolate: *mut Isolate, ptr: *mut rt::c_void) {
        let value = ptr as usize;
        HeapObject::WriteSandboxedPointerField(
            &raw mut (*this).base.base.base.base.base,
            offset_of!(Self, data_pointer_),
            isolate,
            value,
        );
    }
}

impl JSRabGsabDataView {
    #[inline]
    pub unsafe fn GetByteLength(this: *const Self) -> usize {
        if Self::IsOutOfBounds(this) {
            return 0;
        }
        if JSArrayBufferView::is_length_tracking(&raw const (*this).base.base) {
            return JSArrayBuffer::GetByteLength(JSArrayBufferView::buffer(&raw const (*this).base.base).op_arrow())
                .wrapping_sub(JSArrayBufferView::byte_offset(&raw const (*this).base.base));
        }
        JSArrayBufferView::byte_length(&raw const (*this).base.base)
    }

    #[inline]
    pub unsafe fn IsOutOfBounds(this: *const Self) -> bool {
        if !JSArrayBufferView::is_backed_by_rab(&raw const (*this).base.base) {
            return false;
        }
        if JSArrayBufferView::is_length_tracking(&raw const (*this).base.base) {
            return JSArrayBufferView::byte_offset(&raw const (*this).base.base)
                > JSArrayBuffer::GetByteLength(JSArrayBufferView::buffer(&raw const (*this).base.base).op_arrow());
        }
        JSArrayBufferView::byte_offset(&raw const (*this).base.base)
            .wrapping_add(JSArrayBufferView::byte_length(&raw const (*this).base.base))
            > JSArrayBuffer::GetByteLength(JSArrayBufferView::buffer(&raw const (*this).base.base).op_arrow())
    }
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn Mark(this: *mut Self) {
        let state = ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::load(&raw const (*this).accounting_state_.base.base, memory_order_relaxed),
        };
        if state.is_marked() {
            return;
        }
        let previous_state = ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_1::fetch_or(
                &raw mut (*this).accounting_state_.base,
                BitField_bool_1_1_usize::kMask,
                memory_order_relaxed,
            ),
        };
        if !previous_state.is_marked() {
            Heap::AccountMarkedArrayBufferExtension((*this).heap_, previous_state.accounting_length());
        }
    }

    #[inline]
    pub unsafe fn YoungMark(this: *mut Self) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_Age_Age(array_buffer_extension_age::kYoung, Self::age(this));
        rt::check!(_cmp, V8_Fatal, c"ArrayBufferExtension::Age::kYoung == age()");
        let old_state = Self::set_young_gc_state(this, array_buffer_extension_gc_state::Copied);
        if (*v8_flags.p()).minor_ms.to_bool() {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpNEImpl_GcState_GcState(old_state, array_buffer_extension_gc_state::Promoted);
            rt::check!(_cmp, V8_Fatal, c"old_state != GcState::Promoted");
        } else {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_GcState_GcState(old_state, array_buffer_extension_gc_state::Dead);
            rt::check!(_cmp, V8_Fatal, c"old_state == GcState::Dead");
        }
        // Safe since minor and major GCs are not interleaved.
        Self::Mark(this);
    }

    #[inline]
    pub unsafe fn YoungMarkPromoted(this: *mut Self) {
        // When iterating promoted pages the extension object is already set as
        // being promoted which happens before the page iteration. This may even run
        // racefully between AB sweeping and page iteration.
        let old_state = Self::set_young_gc_state(this, array_buffer_extension_gc_state::Promoted);
        if (*v8_flags.p()).minor_ms.to_bool() {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpNEImpl_GcState_GcState(old_state, array_buffer_extension_gc_state::Promoted);
            rt::check!(_cmp, V8_Fatal, c"old_state != GcState::Promoted");
        } else {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_Age_Age(array_buffer_extension_age::kYoung, Self::age(this));
            rt::check!(_cmp, V8_Fatal, c"ArrayBufferExtension::Age::kYoung == age()");
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_GcState_GcState(old_state, array_buffer_extension_gc_state::Dead);
            rt::check!(_cmp, V8_Fatal, c"old_state == GcState::Dead");
            // Safe since minor and major GCs are not interleaved.
            Self::Mark(this);
        }
    }
}

// https://tc39.es/ecma262/#sec-canonicalnumericindexstring
// Returns true if the lookup_key represents a valid index string.
pub unsafe fn CanonicalNumericIndexString(
    isolate: *mut Isolate,
    lookup_key: *const PropertyKey,
    is_minus_zero: *mut bool,
) -> bool {
    *is_minus_zero = false;
    if (*lookup_key).is_element() {
        return true;
    }
    let key = Cast_String__Name_DirectHandle((*lookup_key).name(), SourceLocation::CurrentIfDebug());
    // 3. Let n be ! ToNumber(argument).
    let result = DirectHandle_Object::new_Number_DirectHandle_Number(String_::ToNumber_DirectHandle(isolate, key));
    if IsMinusZero(result.op_deref()) {
        // 2. If argument is "-0", return -0𝔽.
        // We are not performing SaveValue check for -0 because it'll be rejected
        // anyway.
        *is_minus_zero = true;
    } else {
        // 4. If SameValue(! ToString(n), argument) is false, return undefined.
        let str_: DirectHandle_String_ = Object::ToString_Object_DirectHandle(isolate, result).ToHandleChecked();
        // Avoid treating strings like "2E1" and "20" as the same key.
        if !Object::SameValue(
            Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        ) {
            return false;
        }
    }
    true
}

impl JSArrayBuffer {
    pub unsafe fn Setup(
        this: *mut Self,
        shared: SharedFlag,
        resizable: ResizableFlag,
        mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
        isolate: *mut Isolate,
        views: Tagged_MaybeObject,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        let finish_setup = JSArrayBuffer_Setup_Lambda { shared, isolate };
        Self::init_extension(this);
        Self::set_views_or_detach_key(this, Cast_17bb(views, SourceLocation::CurrentIfDebug()), UPDATE_WRITE_BARRIER);
        Self::set_bit_field(this, JSArrayBuffer_Bits::new(0));
        Self::set_is_shared(this, shared);
        Self::set_is_resizable_by_js(this, resizable);
        Self::set_is_detachable(this, !*SharedFlag::to_bool_ref(&raw const shared));
        CppHeapPointerMember::SetupLazilyInitialized(&raw mut (*this).base.cpp_heap_wrappable_);
        for i in 0..ArrayBufferBase::kEmbedderFieldCount {
            JSObject::SetEmbedderField(&raw mut (*this).base.base, i, Smi::zero());
        }
        if !backing_store.to_bool() {
            Self::set_backing_store(this, isolate, EmptyBackingStoreBuffer());
            Self::set_byte_length(this, 0);
            Self::set_max_byte_length(this, 0);
            JSArrayBuffer_Setup_Lambda::call(&raw const finish_setup);
            return;
        }
        let backing_store_buffer = BackingStore::buffer_start(backing_store.op_arrow());
        Self::set_backing_store(this, isolate, backing_store_buffer);
        // GSABs need to read their byte_length from the BackingStore. Maintain the
        // invariant that their byte_length field is always 0.
        let byte_len: usize = if *SharedFlag::to_bool_ref(&Self::is_shared(this))
            && *ResizableFlag::to_bool_ref(&Self::is_resizable_by_js(this))
        {
            0
        } else {
            BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed)
        };
        let _cmp = CmpLEImpl_usize_usize(
            BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            Self::kMaxByteLength,
        );
        rt::check!(_cmp, V8_Fatal, c"backing_store->byte_length() <= kMaxByteLength");
        Self::set_byte_length(this, byte_len);
        // For Wasm memories, it is possible for the backing store maximum to be
        // different from the JSArrayBuffer maximum. The maximum pages allowed on a
        // Wasm memory are tracked on the Wasm memory object, and not the
        // JSArrayBuffer associated with it.
        let max_byte_len: usize = if *ResizableFlag::to_bool_ref(&Self::is_resizable_by_js(this)) {
            BackingStore::max_byte_length(backing_store.op_arrow())
        } else {
            BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed)
        };
        Self::set_max_byte_length(this, max_byte_len);
        if BackingStore::is_wasm_memory(backing_store.op_arrow()) {
            Self::set_is_detachable(this, false);
        }
        Self::CreateExtension(
            this,
            isolate,
            __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut backing_store),
        );
        JSArrayBuffer_Setup_Lambda::call(&raw const finish_setup);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer_Setup_Lambda {
    pub shared: SharedFlag,
    pub isolate: *mut Isolate,
}

impl JSArrayBuffer_Setup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Count usage may lead to a blink allocation, through the callback, which
        // may trigger a GC. It is important to delay this, until the array buffer
        // is properly initialized.
        if *SharedFlag::to_bool_ref(&raw const (*this).shared) {
            Isolate::CountUsage((*this).isolate, crate::include::v8_isolate::Isolate::kSharedArrayBufferConstructed);
        }
    }
}

impl JSArrayBuffer {
    pub unsafe fn Detach(
        buffer: DirectHandle_JSArrayBuffer,
        force_for_wasm_memory: bool,
        maybe_key: DirectHandle_Object,
    ) -> Maybe_bool {
        let isolate = Isolate::Current();
        let mut key_mismatch: bool = false;
        let key = Self::DetachKey(buffer.op_arrow().op_arrow().op_arrow(), isolate);
        if !IsUndefined(key) {
            key_mismatch = maybe_key.is_null() || !Object::StrictEquals(maybe_key.op_deref(), key);
        } else {
            // Detach key is undefined; allow not passing maybe_key but disallow passing
            // something else than undefined.
            key_mismatch = !maybe_key.is_null() && !IsUndefined(maybe_key.op_deref());
        }
        if key_mismatch {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory(isolate__),
                        message_template::kArrayBufferDetachKeyDoesntMatch,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        if Self::is_immutable(buffer.op_arrow().op_arrow().op_arrow()) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTypedArrayImmutableBufferErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"DetachArrayBuffer".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        if Self::was_detached(buffer.op_arrow().op_arrow().op_arrow()) {
            return Just_bool_148(true);
        }
        if !force_for_wasm_memory {
            if !Self::is_detachable(buffer.op_arrow().op_arrow().op_arrow()) {
                // Not detachable, do nothing.
                return Just_bool_148(true);
            }
        }
        Self::DetachInternal(buffer, force_for_wasm_memory, isolate);
        Just_bool_148(true)
    }

    // static
    pub unsafe fn SetDetachKey(
        array_buffer: DirectHandle_JSArrayBuffer,
        key: DirectHandle_Object,
        isolate: *mut Isolate,
    ) {
        if IsUndefined(key.op_deref()) && !Self::has_detach_key(array_buffer.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        let cell = DirectHandle_Cell::new_Cell(Factory::NewCell(Isolate::factory(isolate)));
        Cell::set_value(cell.op_arrow().op_arrow().op_arrow(), key.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_detach_key(array_buffer.op_arrow().op_arrow().op_arrow(), cell.op_deref(), UPDATE_WRITE_BARRIER);
    }
}

impl JSTypedArray {
    // static
    #[inline]
    pub unsafe fn MarkDetached(typed_array: DirectHandle_JSTypedArray, isolate: *mut Isolate) {
        let current_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*typed_array.op_arrow().op_arrow().op_arrow()).base.base.base.base.base),
            isolate,
        );
        rt::large!(update, MapUpdater);
        MapUpdater::ctor(update, isolate, current_map);
        let new_map = MapUpdater::ChangeInstanceType(update, map_updater_instance_type_change::kTypedArrayDetaching);
        JSObject::MigrateToMap(isolate, DirectHandle_JSObject::new_JSTypedArray(typed_array), new_map, 0);
        HeapObject::WriteBoundedSizeField(
            &raw mut (*typed_array.op_arrow().op_arrow().op_arrow()).base.base.base.base.base,
            offset_of!(Self, raw_length_),
            0,
        );
        HeapObject::WriteBoundedSizeField(
            &raw mut (*typed_array.op_arrow().op_arrow().op_arrow()).base.base.base.base.base,
            offset_of!(JSArrayBufferView, raw_byte_length_),
            0,
        );
    }
}

impl JSArrayBuffer {
    // static
    pub unsafe fn TryDetachViews(array_buffer: DirectHandle_JSArrayBuffer, isolate: *mut Isolate) -> bool {
        if !(*v8_flags.p()).track_array_buffer_views.to_bool() {
            return false;
        }
        let views = Self::views(array_buffer.op_arrow().op_arrow().op_arrow());
        if views.base.op_eq_1_usize(Self::kNoView.base) {
            return true;
        }
        if views.base.op_eq_1_usize(Self::kManyViews.base) {
            return false;
        }
        let mut view_heap_object = Tagged_HeapObject::new();
        if !views.base.GetHeapObjectIfWeak(&raw mut view_heap_object) {
            return true;
        }
        if IsJSTypedArray_Tagged_HeapObject(view_heap_object) {
            let typed_array = DirectHandle_JSTypedArray::new_Tagged_JSTypedArray(
                Cast_JSTypedArray_HeapObject_Tagged(view_heap_object, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            JSTypedArray::MarkDetached(typed_array, isolate);
            Self::set_views(
                array_buffer.op_arrow().op_arrow().op_arrow(),
                Tagged_MaybeObject::new_Smi(Self::kNoView),
                UPDATE_WRITE_BARRIER,
            );
            return true;
        }
        // No need to track further if we failed to update the view.
        Self::set_views(
            array_buffer.op_arrow().op_arrow().op_arrow(),
            Tagged_MaybeObject::new_Smi(Self::kManyViews),
            UPDATE_WRITE_BARRIER,
        );
        false
    }

    // static
    pub unsafe fn DetachInternal(
        array_buffer: DirectHandle_JSArrayBuffer,
        force_for_wasm_memory: bool,
        isolate: *mut Isolate,
    ) {
        let disallow_gc = DisallowGarbageCollection::new();
        let extension = Self::extract_extension(array_buffer.op_arrow().op_arrow().op_arrow(), isolate, disallow_gc);
        if !extension.is_null() {
            Heap::DetachArrayBufferExtension(Isolate::heap(isolate), extension);
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(
                !*SharedFlag::to_bool_ref(&ArrayBufferExtension::is_shared(extension)),
                V8_Fatal,
                c"!extension->is_shared()"
            );
            let mut backing_store = ArrayBufferExtension::RemoveBackingStore(extension);
            let _backing_store = rt::guard(&raw mut backing_store);
            rt::check!(
                !force_for_wasm_memory || BackingStore::is_wasm_memory(backing_store.op_arrow()),
                V8_Fatal,
                c"force_for_wasm_memory implies backing_store->is_wasm_memory()"
            );
        }
        Self::set_was_detached(array_buffer.op_arrow().op_arrow().op_arrow(), true, kReleaseStore);
        if Protectors::IsArrayBufferDetachingIntact(isolate) && !Self::TryDetachViews(array_buffer, isolate) {
            Protectors::InvalidateArrayBufferDetaching(isolate);
        }
        Self::set_backing_store(array_buffer.op_arrow().op_arrow().op_arrow(), isolate, EmptyBackingStoreBuffer());
        Self::set_byte_length(array_buffer.op_arrow().op_arrow().op_arrow(), 0);
        if !Isolate::array_buffer_detach_callback(isolate).is_none() {
            if !CppHeapObjectWrapper::new(Tagged_JSObject::new_JSArrayBuffer(array_buffer.op_deref()))
                .GetCppHeapWrappable(IsolateForPointerCompression::new_Isolate(isolate), kAnyCppHeapPointer)
                .is_null()
            {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::known(Isolate::array_buffer_detach_callback(isolate))(
                    isolate as *mut crate::include::v8_isolate::Isolate,
                    rt::same_bytes(Utils::ToLocalUnshared(array_buffer)),
                );
            }
        }
    }

    pub unsafe fn MakeImmutable(this: *mut Self, isolate: *mut Isolate) {
        if Self::is_immutable(this) {
            return;
        }
        Self::set_is_immutable(this, ImmutableFlag::new(true));
        {
            let mut backing_store = Self::GetBackingStore(this);
            let _backing_store = rt::guard(&raw mut backing_store);
            if backing_store.to_bool() {
                BackingStore::set_is_immutable(backing_store.op_arrow(), true);
            }
        }
        if Protectors::IsArrayBufferMutableIntact(isolate) {
            Protectors::InvalidateArrayBufferMutable(isolate);
        }
    }

    pub unsafe fn GsabByteLength(isolate: *mut Isolate, raw_array_buffer: usize) -> usize {
        // TODO(v8:11111): Cache the last seen length in JSArrayBuffer and use it
        // in bounds checks to minimize the need for calling this function.
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let buffer = Cast_JSArrayBuffer_Object_Tagged(
            Tagged_Object::new_usize(raw_array_buffer),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            *ResizableFlag::to_bool_ref(&Self::is_resizable_by_js(buffer.op_arrow())),
            V8_Fatal,
            c"buffer->is_resizable_by_js()"
        );
        rt::check!(*SharedFlag::to_bool_ref(&Self::is_shared(buffer.op_arrow())), V8_Fatal, c"buffer->is_shared()");
        BackingStore::byte_length(
            rt::scoped(Self::GetBackingStore(buffer.op_arrow())).0.op_arrow(),
            memory_order_seq_cst,
        )
    }

    // static
    pub unsafe fn GetResizableBackingStorePageConfiguration(
        isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        should_throw: ShouldThrow,
        page_size: *mut usize,
        initial_pages: *mut usize,
        max_pages: *mut usize,
    ) -> Maybe_bool {
        *page_size = AllocatePageSize();
        if !RoundUpToPageSize(byte_length, *page_size, Self::kMaxByteLength, initial_pages) {
            if should_throw as i32 == kDontThrow as i32 {
                return Nothing_bool();
            }
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArrayBufferLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        if !RoundUpToPageSize(max_byte_length, *page_size, Self::kMaxByteLength, max_pages) {
            if should_throw as i32 == kDontThrow as i32 {
                return Nothing_bool();
            }
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(
                        Isolate::factory(isolate___2),
                        message_template::kInvalidArrayBufferMaxLength,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        Just_bool_148(true)
    }

    // static
    pub unsafe fn GetResizableBackingStorePageConfigurationImpl(
        isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        page_size: *mut usize,
        initial_pages: *mut usize,
        max_pages: *mut usize,
    ) -> optional_MessageTemplate {
        *page_size = AllocatePageSize();
        if !RoundUpToPageSize(byte_length, *page_size, Self::kMaxByteLength, initial_pages) {
            return optional_MessageTemplate::new_MessageTemplate_0(message_template::kInvalidArrayBufferLength);
        }
        if !RoundUpToPageSize(max_byte_length, *page_size, Self::kMaxByteLength, max_pages) {
            return optional_MessageTemplate::new_MessageTemplate_0(message_template::kInvalidArrayBufferMaxLength);
        }
        optional_MessageTemplate::new()
    }

    pub unsafe fn CreateExtension(
        this: *mut Self,
        isolate: *mut Isolate,
        mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
    ) -> *mut ArrayBufferExtension {
        let _backing_store = rt::guard(&raw mut backing_store);
        // `Heap::InYoungGeneration` during full GC with sticky markbits is generally
        // inaccurate. However, a full GC will sweep both lists and promote all to
        // old, so it doesn't matter which list initially holds the extension in this
        // case.
        let age: ArrayBufferExtension_Age =
            if TrustedHeapLayout::InYoungGeneration(Tagged_JSArrayBuffer::new_JSArrayBuffer_ptr(this).base) {
                array_buffer_extension_age::kYoung
            } else {
                array_buffer_extension_age::kOld
            };
        let extension: *mut ArrayBufferExtension = rt::new_at(
            Malloced::op_new(size_of::<ArrayBufferExtension>()) as *mut ArrayBufferExtension,
            ArrayBufferExtension::new(
                Isolate::heap(isolate),
                __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut backing_store),
                age,
                Self::is_shared(this),
                Self::is_resizable_by_js(this),
            ),
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"JSArrayBuffer::CreateExtension".as_ptr(), __size_: 30 },
        );
        Self::set_extension_Isolate(this, isolate, extension);
        Heap::AppendArrayBufferExtension(Isolate::heap(isolate), extension);
        extension
    }
}

impl JSTypedArray {
    pub unsafe fn GetBuffer(this: *mut Self, isolate: *mut Isolate) -> Handle_JSArrayBuffer {
        let self_ = DirectHandle_JSTypedArray::new_Tagged_JSTypedArray(
            Tagged_JSTypedArray::new_JSTypedArray_ptr(this),
            isolate,
        );
        let array_buffer = Handle_JSArrayBuffer::new_Tagged_JSArrayBuffer(
            Cast_JSArrayBuffer_6400(
                JSArrayBufferView::buffer(self_.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if !Self::is_on_heap(this) {
            // Already is off heap, so return the existing buffer.
            return array_buffer;
        }
        // Allocate a new backing store and attach it to the existing array buffer.
        let byte_length =
            JSArrayBufferView::byte_length(self_.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView);
        let mut backing_store = BackingStore::Allocate(
            isolate,
            byte_length,
            SharedFlag::base_new_bool_ref_758fd(false),
            InitializedFlag::new(false),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if !backing_store.to_bool() {
            Heap::FatalProcessOutOfMemory(Isolate::heap(isolate), c"JSTypedArray::GetBuffer".as_ptr());
        }
        // Copy the elements into the backing store of the array buffer.
        if byte_length > 0 {
            rt::memcpy(
                BackingStore::buffer_start(backing_store.op_arrow()),
                Self::DataPtr(self_.op_arrow().op_arrow().op_arrow()),
                byte_length,
            );
        }
        // Attach the backing store to the array buffer.
        JSArrayBuffer::Setup(
            array_buffer.op_arrow().op_arrow(),
            SharedFlag::base_new_bool_ref_758fd(false),
            ResizableFlag::new(false),
            __Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store),
            isolate,
            JSArrayBuffer::views(array_buffer.op_arrow().op_arrow()),
        );
        // Clear the elements of the typed array.
        JSObject::set_elements(
            &raw mut (*self_.op_arrow().op_arrow().op_arrow()).base.base.base,
            Tagged_FixedArrayBase::new_ReadOnly_ByteArray(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_byte_array()),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetOffHeapDataPtr(
            self_.op_arrow().op_arrow().op_arrow(),
            isolate,
            JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow()),
            0,
        );
        array_buffer
    }

    // https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-defineownproperty-p-desc
    // static
    pub unsafe fn DefineOwnProperty(
        isolate: *mut Isolate,
        o: DirectHandle_JSTypedArray,
        key: DirectHandle_Object,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        // 1. If Type(P) is String, then
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(&raw mut lookup_key, isolate, key);
        if lookup_key.is_element() || HeapObject::IsSmi_Object(key.op_deref()) || IsString(key.op_deref()) {
            // 1a. Let numericIndex be ! CanonicalNumericIndexString(P)
            // 1b. If numericIndex is not undefined, then
            let mut is_minus_zero: bool = false;
            if HeapObject::IsSmi_Object(key.op_deref())
                || CanonicalNumericIndexString(isolate, &raw const lookup_key, &raw mut is_minus_zero)
            {
                // IsValidIntegerIndex:
                let index: usize = lookup_key.index();
                let mut out_of_bounds: bool = false;
                let length = Self::GetLengthOrOutOfBounds(o.op_arrow().op_arrow().op_arrow(), &raw mut out_of_bounds);
                if JSArrayBufferView::WasDetached(o.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView)
                    || out_of_bounds
                    || index >= length
                {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError(
                                    Isolate::factory(isolate),
                                    message_template::kInvalidTypedArrayIndex,
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                if JSArrayBuffer::is_immutable(
                    Cast_JSArrayBuffer_6400(
                        JSArrayBufferView::buffer(o.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) {
                    let mut current_value = Handle_Object::new();
                    let mut it = rt::room!(LookupIterator);
                    LookupIterator::ctor(
                        &raw mut it,
                        isolate,
                        DirectHandle_JSAny::new_JSTypedArray_DirectHandle_JSTypedArray(o),
                        index,
                        LookupIterator::OWN,
                    );
                    if !Object::GetProperty(&raw mut it, false).To_Object(&raw mut current_value) {
                        return Nothing_bool();
                    }
                    if PropertyDescriptor::IsAccessorDescriptor(desc)
                        || (PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc))
                        || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
                        || (PropertyDescriptor::has_writable(desc) && PropertyDescriptor::writable(desc))
                        || (PropertyDescriptor::has_value(desc)
                            && !Object::SameValue(
                                PropertyDescriptor::value(desc).op_deref().base,
                                current_value.op_deref(),
                            ))
                    {
                        if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_Object(
                                        Isolate::factory(isolate),
                                        message_template::kRedefineDisallowed,
                                        key,
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    return Just_bool_148(true);
                }
                if !lookup_key.is_element() || is_minus_zero {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError(
                                    Isolate::factory(isolate),
                                    message_template::kInvalidTypedArrayIndex,
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                if PropertyDescriptor::IsAccessorDescriptor(desc) {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_DirectHandle_Object(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    key,
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                if (PropertyDescriptor::has_configurable(desc) && !PropertyDescriptor::configurable(desc))
                    || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
                    || (PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc))
                {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_DirectHandle_Object(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    key,
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                // 1b vi. If Desc has a [[Value]] field, perform
                // ? IntegerIndexedElementSet(O, numericIndex, Desc.[[Value]]).
                if PropertyDescriptor::has_value(desc) {
                    if !PropertyDescriptor::has_configurable(desc) {
                        PropertyDescriptor::set_configurable(desc, true);
                    }
                    if !PropertyDescriptor::has_enumerable(desc) {
                        PropertyDescriptor::set_enumerable(desc, true);
                    }
                    if !PropertyDescriptor::has_writable(desc) {
                        PropertyDescriptor::set_writable(desc, true);
                    }
                    let value = DirectHandle_Object::new_JSAny(PropertyDescriptor::value(desc));
                    let mut it = rt::room!(LookupIterator);
                    LookupIterator::ctor(
                        &raw mut it,
                        isolate,
                        DirectHandle_JSAny::new_JSTypedArray_DirectHandle_JSTypedArray(o),
                        index,
                        LookupIterator::OWN,
                    );
                    if JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                        &raw mut it,
                        value,
                        PropertyDescriptor::ToAttributes(desc),
                        JSObject::DONT_FORCE_FIELD,
                        enforce_define_semantics::kSet,
                    )
                    .IsEmpty()
                    {
                        return Nothing_bool();
                    }
                }
                // 1b vii. Return true.
                return Just_bool_148(true);
            }
        }
        // 4. Return ! OrdinaryDefineOwnProperty(O, P, Desc).
        JSReceiver::OrdinaryDefineOwnProperty(
            isolate,
            DirectHandle_JSObject::new_JSTypedArray(o),
            &raw const lookup_key,
            desc,
            should_throw,
        )
    }

    pub unsafe fn type_(this: *const Self) -> ExternalArrayType {
        Self::TypeAndElementSizeFor(Map::elements_kind(
            HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow(),
        ))
        .first
    }

    pub unsafe fn element_size(this: *const Self) -> usize {
        Self::TypeAndElementSizeFor(Map::elements_kind(
            HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow(),
        ))
        .second
    }

    pub unsafe fn LengthTrackingGsabBackedTypedArrayLength(isolate: *mut Isolate, raw_array: usize) -> usize {
        // TODO(v8:11111): Cache the last seen length in JSArrayBuffer and use it
        // in bounds checks to minimize the need for calling this function.
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let array =
            Cast_JSTypedArray_Object_Tagged(Tagged_Object::new_usize(raw_array), SourceLocation::CurrentIfDebug());
        rt::check!(
            JSArrayBufferView::is_length_tracking(array.op_arrow() as *const JSArrayBufferView),
            V8_Fatal,
            c"array->is_length_tracking()"
        );
        let buffer = JSArrayBufferView::buffer(array.op_arrow() as *const JSArrayBufferView);
        rt::check!(
            *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(buffer.op_arrow())),
            V8_Fatal,
            c"buffer->is_resizable_by_js()"
        );
        rt::check!(
            *SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow())),
            V8_Fatal,
            c"buffer->is_shared()"
        );
        let backing_byte_length = BackingStore::byte_length(
            rt::scoped(JSArrayBuffer::GetBackingStore(buffer.op_arrow())).0.op_arrow(),
            memory_order_seq_cst,
        );
        let _cmp = CmpGEImpl_usize_usize(
            backing_byte_length,
            JSArrayBufferView::byte_offset(array.op_arrow() as *const JSArrayBufferView),
        );
        rt::check!(_cmp, V8_Fatal, c"backing_byte_length >= array->byte_offset()");
        let element_byte_size =
            ElementsKindToByteSize(JSObject::GetElementsKind(&raw const (*array.op_arrow()).base.base.base));
        rt::div(
            backing_byte_length
                .wrapping_sub(JSArrayBufferView::byte_offset(array.op_arrow() as *const JSArrayBufferView)),
            element_byte_size as usize,
        )
    }

    pub unsafe fn GetVariableByteLengthOrOutOfBounds(this: *const Self, out_of_bounds: *mut bool) -> usize {
        let own_byte_offset = JSArrayBufferView::byte_offset(this as *const JSArrayBufferView);
        if JSArrayBufferView::is_length_tracking(this as *const JSArrayBufferView) {
            let own_element_size = Self::element_size(this);
            if JSArrayBufferView::is_backed_by_rab(this as *const JSArrayBufferView) {
                let buffer_byte_length =
                    JSArrayBuffer::byte_length(JSArrayBufferView::buffer(this as *const JSArrayBufferView).op_arrow());
                if own_byte_offset > buffer_byte_length {
                    *out_of_bounds = true;
                    return 0;
                }
                // Round down to the nearest multiple of element size.
                return RoundDown_usize(buffer_byte_length.wrapping_sub(own_byte_offset), own_element_size as isize);
            }
            // GSAB-backed TypedArrays can't be out of bounds.
            let buffer_byte_length = BackingStore::byte_length(
                rt::scoped(JSArrayBuffer::GetBackingStore(
                    JSArrayBufferView::buffer(this as *const JSArrayBufferView).op_arrow(),
                ))
                .0
                .op_arrow(),
                memory_order_seq_cst,
            );
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(own_byte_offset <= buffer_byte_length, V8_Fatal, c"own_byte_offset <= buffer_byte_length");
            // Round down to the nearest multiple of element size.
            return RoundDown_usize(buffer_byte_length.wrapping_sub(own_byte_offset), own_element_size as isize);
        }
        let own_byte_length = JSArrayBufferView::byte_length(this as *const JSArrayBufferView);
        let buffer_byte_length =
            JSArrayBuffer::byte_length(JSArrayBufferView::buffer(this as *const JSArrayBufferView).op_arrow());
        if own_byte_length > buffer_byte_length || own_byte_offset > buffer_byte_length.wrapping_sub(own_byte_length) {
            *out_of_bounds = true;
            return 0;
        }
        own_byte_length
    }

    pub unsafe fn GetVariableLengthOrOutOfBounds(this: *const Self, out_of_bounds: *mut bool) -> usize {
        rt::div(Self::GetVariableByteLengthOrOutOfBounds(this, out_of_bounds), Self::element_size(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer {
    pub base: JSAPIObjectWithEmbedderSlots,
    pub views_or_detach_key_: TaggedMember_f77a,
    pub raw_byte_length_: UnalignedValueMember_usize,
    pub raw_max_byte_length_: UnalignedValueMember_usize,
    pub backing_store_: UnalignedValueMember_usize,
    pub extension_: ExternalPointerMember_97_97,
    pub bit_field_: __Cr_atomic_Bits_3ea7b,
}

impl JSArrayBuffer {
    pub const kMaxByteLength: usize = kMaxSafeBufferSizeForSandbox;
}

// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer_Bits {
    pub base: internal_BitFieldGroup_Bits_u32_3370d,
}

impl JSArrayBuffer_Bits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Bits_u32_3370d::new(p1) } }

    #[inline]
    pub unsafe fn was_detached(self) -> bool { self.base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn with_was_detached(self, value: bool) -> Self { self.base.with_BitField_bool_2_1(value) }

    #[inline]
    pub unsafe fn is_shared(self) -> SharedFlag { self.base.get_BitField_SharedFlag_3_1() }

    #[inline]
    pub unsafe fn with_is_shared(self, value: SharedFlag) -> Self { self.base.with_BitField_SharedFlag_3_1(value) }

    #[inline]
    pub unsafe fn is_resizable_by_js(self) -> ResizableFlag { self.base.get_BitField_ResizableFlag_4_1() }

    #[inline]
    pub unsafe fn with_is_resizable_by_js(self, value: ResizableFlag) -> Self {
        self.base.with_BitField_ResizableFlag_4_1(value)
    }

    #[inline]
    pub unsafe fn is_immutable(self) -> ImmutableFlag { self.base.get_BitField_ImmutableFlag_5_1() }

    #[inline]
    pub unsafe fn with_is_immutable(self, value: ImmutableFlag) -> Self {
        self.base.with_BitField_ImmutableFlag_5_1(value)
    }
}

impl JSArrayBuffer {
    pub const kNoView: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 0 } };

    pub const kManyViews: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 2 } };

    #[inline]
    pub unsafe fn NotValidMask(mode: TypedArrayAccessMode) -> u32 {
        match mode {
            typed_array_access_mode::kRead => return BitField_bool_2_1::kMask,
            typed_array_access_mode::kWrite => return BitField_bool_2_1::kMask | BitField_ImmutableFlag_5_1::kMask,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSizeWithEmbedderFields: i32 =
        Self::kHeaderSize + ArrayBufferBase::kEmbedderFieldCount * kEmbedderDataSlotSize;
}

// Each JSArrayBuffer (with a backing store) has a corresponding native-heap
// allocated ArrayBufferExtension for GC purposes and storing the backing store.
// When marking a JSArrayBuffer, the GC also marks the native
// extension-object. The GC periodically iterates all extensions concurrently
// and frees unmarked ones.
// https://docs.google.com/document/d/1-ZrLdlFX1nXT3z-FAgLbKal1gI8Auiaya_My-a0UJ28/edit
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferExtension {
    pub base: ExternalPointerTable_ManagedResource,
    pub heap_: *mut Heap,
    pub backing_store_: __Cr_shared_ptr_BackingStore_908c5,
    pub next_: *mut ArrayBufferExtension,
    pub accounting_state_: atomic_usize,
    pub young_gc_state_: atomic_GcState,
    // Trusted copies of the in-sandbox JSArrayBuffer flags. We verify that the
    // in-sandbox flags match these trusted copies during critical operations.
    pub is_shared_: SharedFlag,
    pub is_resizable_by_js_: ResizableFlag,
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_BackingStore_908c5::dtor(&raw mut (*this).backing_store_); }
}

pub type ArrayBufferExtension_Age = u8;
pub mod array_buffer_extension_age {
    pub const kYoung: u8 = 0;
    pub const kOld: u8 = 1;
}

// Packs `accounting_length`, `age` and the GC mark bit into a single integer
// for consistent accounting, allowing resize while concurrently marking and
// sweeping. With separate atomics for `marked` and `accounting_length`, a
// `Resize(delta)` on the main thread races with `Mark()` on a marker thread.
// Main thread:
//   R1: `accounting_length += delta`
//   R2: `if (marked) marked_bytes_ += delta`
// MarkerThread:
//   M1: `if (!marked.exchange(true))`
//   M2: `marked_bytes_ += accounting_length`
// A possible interleaving of these operations is M1 -> R1 -> M2 -> R2 which
// results in double-accounting of `delta`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferExtension_AccountingState {
    pub value: usize,
}

impl ArrayBufferExtension_AccountingState {
    #[inline]
    pub unsafe fn accounting_length(self) -> usize { BitField_usize_2_62_usize::decode(self.value) }

    #[inline]
    pub unsafe fn age(self) -> ArrayBufferExtension_Age { BitField_u8_0_1_usize::decode(self.value) }

    #[inline]
    pub unsafe fn is_marked(self) -> bool { BitField_bool_1_1_usize::decode(self.value) }
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
        age: ArrayBufferExtension_Age,
        is_shared: SharedFlag,
        is_resizable_by_js: ResizableFlag,
    ) -> Self {
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut this = Self {
            base: ExternalPointerTable_ManagedResource::new(),
            heap_: heap,
            backing_store_: __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(
                &raw mut backing_store,
            ),
            next_: std::ptr::null_mut::<Self>(),
            accounting_state_: rt::room!(atomic_usize),
            young_gc_state_: rt::room!(atomic_GcState),
            is_shared_: rt::room!(SharedFlag),
            is_resizable_by_js_: rt::room!(ResizableFlag),
        };
        this.accounting_state_ = atomic_usize::new_usize(
            BitField_usize_2_62_usize::encode(BackingStore::PerIsolateAccountingLength(this.backing_store_.op_arrow()))
                | BitField_u8_0_1_usize::encode(age),
        );
        this.young_gc_state_ = atomic_GcState::new(array_buffer_extension_gc_state::Dead);
        this.is_shared_ = is_shared;
        this.is_resizable_by_js_ = is_resizable_by_js;
        this
    }

    #[inline]
    pub unsafe fn Unmark(this: *mut Self) {
        __atomic_base_usize_1::fetch_and(
            &raw mut (*this).accounting_state_.base,
            !BitField_bool_1_1_usize::kMask,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::load(&raw const (*this).accounting_state_.base.base, memory_order_relaxed),
        }
        .is_marked()
    }

    #[inline]
    pub unsafe fn YoungUnmark(this: *mut Self) {
        Self::set_young_gc_state(this, array_buffer_extension_gc_state::Dead);
        Self::Unmark(this);
    }

    #[inline]
    pub unsafe fn IsYoungMarked(this: *const Self) -> bool {
        Self::young_gc_state(this) != array_buffer_extension_gc_state::Dead
    }

    #[inline]
    pub unsafe fn IsYoungPromoted(this: *const Self) -> bool {
        Self::young_gc_state(this) == array_buffer_extension_gc_state::Promoted
    }

    #[inline]
    pub unsafe fn backing_store(this: *mut Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196((*this).backing_store_)
    }

    #[inline]
    pub unsafe fn RemoveBackingStore(this: *mut Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut (*this).backing_store_)
    }

    #[inline]
    pub unsafe fn accounting_length(this: *const Self) -> usize {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::load(&raw const (*this).accounting_state_.base.base, memory_order_relaxed),
        }
        .accounting_length()
    }

    // Applies `delta` to `accounting_length` and returns the AccountingState
    // before the update.
    #[inline]
    pub unsafe fn UpdateAccountingLength(this: *mut Self, delta: isize) -> ArrayBufferExtension_AccountingState {
        if delta >= 0 {
            return ArrayBufferExtension_AccountingState {
                value: __atomic_base_usize_1::fetch_add(
                    &raw mut (*this).accounting_state_.base,
                    BitField_usize_2_62_usize::encode(delta as usize),
                    memory_order_relaxed,
                ),
            };
        }
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_1::fetch_sub(
                &raw mut (*this).accounting_state_.base,
                BitField_usize_2_62_usize::encode(delta.wrapping_neg() as usize),
                memory_order_relaxed,
            ),
        }
    }

    // Clears `accounting_length` and returns the AccountingState before the
    // update.
    #[inline]
    pub unsafe fn ClearAccountingLength(this: *mut Self) -> ArrayBufferExtension_AccountingState {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_1::fetch_and(
                &raw mut (*this).accounting_state_.base,
                BitField_u8_0_1_usize::kMask | BitField_bool_1_1_usize::kMask,
                memory_order_relaxed,
            ),
        }
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, extension: *mut Self) { (*this).next_ = extension; }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> SharedFlag { (*this).is_shared_ }

    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> ResizableFlag { (*this).is_resizable_by_js_ }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(this: *mut Self, value: ResizableFlag) { (*this).is_resizable_by_js_ = value; }

    #[inline]
    pub unsafe fn age(this: *const Self) -> ArrayBufferExtension_Age {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::load(&raw const (*this).accounting_state_.base.base, memory_order_relaxed),
        }
        .age()
    }

    // Updates `age` and returns the AccountingState before the update.
    #[inline]
    pub unsafe fn SetOld(this: *mut Self) -> ArrayBufferExtension_AccountingState {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_1::fetch_or(
                &raw mut (*this).accounting_state_.base,
                BitField_u8_0_1_usize::kMask,
                memory_order_relaxed,
            ),
        }
    }

    #[inline]
    pub unsafe fn SetYoung(this: *mut Self) -> ArrayBufferExtension_AccountingState {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_1::fetch_and(
                &raw mut (*this).accounting_state_.base,
                !BitField_u8_0_1_usize::kMask,
                memory_order_relaxed,
            ),
        }
    }
}

pub type ArrayBufferExtension_GcState = u8;
pub mod array_buffer_extension_gc_state {
    pub const Dead: u8 = 0;
    pub const Copied: u8 = 1;
    pub const Promoted: u8 = 2;
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn young_gc_state(this: *const Self) -> ArrayBufferExtension_GcState {
        __atomic_base_GcState_0::load(&raw const (*this).young_gc_state_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_young_gc_state(
        this: *mut Self,
        value: ArrayBufferExtension_GcState,
    ) -> ArrayBufferExtension_GcState {
        __atomic_base_GcState_0::exchange(&raw mut (*this).young_gc_state_.base, value, memory_order_relaxed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferView {
    pub base: JSAPIObjectWithEmbedderSlots,
    pub buffer_: TaggedMember_JSArrayBuffer,
    pub bit_field_: __Cr_atomic_Bits_2f9d3,
    pub raw_byte_offset_: UnalignedValueMember_usize,
    pub raw_byte_length_: UnalignedValueMember_usize,
}

// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferView_Bits {
    pub base: internal_BitFieldGroup_Bits_u32_b32ab,
}

impl JSArrayBufferView_Bits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Bits_u32_b32ab::new(p1) } }
}

pub type JSArrayBufferView_Flag = u32;
impl JSArrayBufferView {
    pub const kNone: JSArrayBufferView_Flag = 0;
    pub const kIsLengthTracking: JSArrayBufferView_Flag = BitField_bool_0_1::kMask;
    pub const kIsBackedByRab: JSArrayBufferView_Flag = BitField_bool_1_1::kMask;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArray {
    pub base: JSArrayBufferView,
    pub raw_length_: UnalignedValueMember_usize,
    pub external_pointer_: UnalignedValueMember_usize,
    pub base_pointer_: TaggedMember_Union_Smi_ByteArray,
}

impl JSTypedArray {
    pub const kMaxByteLength: usize = JSArrayBuffer::kMaxByteLength;

    pub const kMaxSizeInHeap: usize = 64;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSizeWithEmbedderFields: i32 =
        Self::kHeaderSize + ArrayBufferView::kEmbedderFieldCount * kEmbedderDataSlotSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDetachedTypedArray {
    pub base: JSTypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8JSTypedArray {
    pub base: JSTypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewOrRabGsabDataView {
    pub base: JSArrayBufferView,
    pub data_pointer_: UnalignedValueMember_usize,
}

impl JSDataViewOrRabGsabDataView {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSizeWithEmbedderFields: i32 =
        Self::kHeaderSize + ArrayBufferView::kEmbedderFieldCount * kEmbedderDataSlotSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataView {
    pub base: JSDataViewOrRabGsabDataView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRabGsabDataView {
    pub base: JSDataViewOrRabGsabDataView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayConstructor {
    pub base: JSFunctionWithPrototype,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int8TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint16TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int16TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8ClampedTypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Biguint64TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bigint64TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}
