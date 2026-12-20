// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-array-buffer-inl.h, src/objects/js-array-buffer.cc, src/objects/js-array-buffer.h

use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView};
use crate::include::v8_internal::{
    kArrayBufferExtensionTag, kHeapObjectTag, kMaxSafeBufferSizeForSandbox, kNullAddress, kNullExternalPointerHandle,
};
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_Bits_0_0f223, __Cr___atomic_base_Bits_0_6f306, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7,
    __atomic_base_WaitState_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{ImmutableFlagTag, InitializedFlagTag, ResizableFlagTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::bit_field::{
    BitField_ImmutableFlag_5_1, BitField_ResizableFlag_4_1, BitField_SharedFlag_3_1, BitField_bool_0_1,
    BitField_bool_1_1, BitField_bool_1_1_usize, BitField_bool_2_1, BitField_u8_0_1_usize, BitField_usize_2_62_usize,
    base_kShift_148a0, base_kShift_185f4, base_kShift_26d4c, base_kShift_41d33, base_kShift_aba77, base_kShift_e82a8,
};
use crate::src::base::logging::{
    CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_3247d, base_CmpNEImpl_T_T_425_e82cf,
};
use crate::src::base::macros::RoundDown_usize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::assert_scope::{DisallowJavascriptExecution, internal_PerThreadAssertScopeEmpty_a2f5d};
use crate::src::common::globals::{
    AcquireLoadTag, ExternalArrayType, PtrComprCageBase, ReleaseStoreTag, ShouldThrow, TypedArrayAccessMode,
    allocation_type, kDontThrow, kEmbedderDataSlotSize, kExternalBigInt64Array, kExternalBigUint64Array,
    kExternalFloat16Array, kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array,
    kExternalInt8Array, kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray,
    kReleaseStore, typed_array_access_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::common::ptr_compr::GetPtrComprCageBase_Tagged_HeapObject;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_e3679, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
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
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsCell_Tagged_HeapObject, IsJSTypedArray, IsJSTypedArray_Tagged_HeapObject, IsString,
};
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::{JSAPIObjectWithEmbedderSlots, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::{MapUpdater, map_updater_instance_type_change};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    GetShouldThrow, IsMinusZero, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    enforce_define_semantics,
};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_Union_Smi_ByteArray,
    Tagged_ac1b, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_JSArrayBuffer, TaggedMember_Union_Smi_ByteArray, TaggedMember_f77a, UnalignedValueMember,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_Cell_Weak_JSArrayBufferView, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::internal_ExternalPointerMember_b9afb;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_ManagedResource};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::EmptyBackingStoreBuffer;
use crate::src::utils::allocation::{AllocatePageSize, Malloced};
use crate::src::utils::utils::RoundUpToPageSize;
use rt::offset_of;

impl JSArrayBuffer {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    //
    // JSArrayBuffer.
    //

    #[inline]
    pub unsafe fn views_or_detach_key(this: *const Self) -> Tagged_ac1b {
        (*this).views_or_detach_key_.internal_load_const_02703()
    }

    #[inline]
    pub unsafe fn set_views_or_detach_key(this: *mut Self, value: Tagged_ac1b, mode: WriteBarrierMode) {
        TaggedMember_f77a::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            &raw mut (*this).views_or_detach_key_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// [byte_length]: length in bytes
    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize {
        // Use GetByteLength() for growable SharedArrayBuffers.
        Self::byte_length_unchecked(this)
    }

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

    /// [max_byte_length]: maximum length in bytes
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

    /// [backing_store]: backing memory for this array
    /// It should not be assumed that this will be nullptr for empty ArrayBuffers.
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

    /// Get a reference to backing store of this array buffer, if there is a
    /// backing store. Returns nullptr if there is no backing store (e.g. detached
    /// or a zero-length array buffer).
    #[inline]
    pub unsafe fn GetBackingStore(this: *const Self) -> shared_ptr<BackingStore, *mut BackingStore> {
        let ext = Self::extension(this);
        if ext.is_null() {
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>())
        } else {
            ArrayBufferExtension::backing_store(ext)
        }
    }

    #[inline]
    pub unsafe fn GetByteLength(this: *const Self) -> usize {
        let is_shared_ = Self::is_shared(this);
        let is_resizable = Self::is_resizable_by_js(this);
        let ext = Self::extension(this);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared_)
            && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const is_resizable)
        {
            // Invariant: byte_length for GSAB is 0 (it needs to be read from the
            // BackingStore). Don't use the byte_length getter, which DCHECKs that it's
            // not used on growable SharedArrayBuffers.
            // The extension might be null if the byte length is read after allocation
            // but before the backing store is attached (e.g., during memory
            // measurement).
            if ext.is_null() {
                return 0;
            }
            rt::check!(
                *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&ArrayBufferExtension::is_shared(ext))
                    && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&ArrayBufferExtension::is_resizable_by_js(
                        ext
                    )),
                V8_Fatal,
                c"ext->is_shared() && ext->is_resizable_by_js()"
            );
            return BackingStore::byte_length(
                rt::scoped(ArrayBufferExtension::backing_store(ext)).0.op_arrow(),
                memory_order_seq_cst,
            );
        }
        // Non-shared ArrayBuffers must only have their byte length read from the main
        // thread to avoid data races (as the main thread may update it when
        // materializing an on-heap TypedArray's buffer, detaching, or resizing).
        //
        // For non-resizable SharedArrayBuffers, byte_length is immutable after
        // construction, so it can safely be read from a background thread (e.g.
        // during concurrent memory measurement).
        Self::byte_length(this)
    }

    #[inline]
    pub unsafe fn init_extension(this: *mut Self) {
        // The extension field is lazily-initialized, so set it to null initially.
        AsAtomicImpl::<i32>::Relaxed_Store_u32(Self::extension_handle_location(this), kNullExternalPointerHandle);
    }

    /// [extension]: extension object used for GC
    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut ArrayBufferExtension {
        HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_3847b::<97>(
            &raw const (*this).base.base.base.base,
            offset_of!(Self, extension_),
            IsolateForSandbox::new_Isolate(Isolate::Current()),
        ) as *mut ArrayBufferExtension
    }

    #[inline]
    pub unsafe fn set_extension_Isolate(this: *mut Self, isolate: *mut Isolate, extension: *mut ArrayBufferExtension) {
        HeapObject::InitExternalPointerField::<97>(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, extension_),
            IsolateForSandbox::new_Isolate(isolate),
            extension as usize,
            UPDATE_WRITE_BARRIER,
        );
        WriteBarrier::ForArrayBufferExtension_Isolate(
            isolate,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            extension,
        );
    }

    /// Returns the current extension and resets it to nullptr. Expects a witness
    /// DisallowGarbageCollection to make sure the returned extension isn't freed
    /// while a pointer to it is held on stack.
    #[inline]
    pub unsafe fn extract_extension(
        this: *mut Self,
        isolate: *mut Isolate,
        disallow_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> *mut ArrayBufferExtension {
        let handle = AsAtomicImpl::<i32>::Relaxed_Load_u32(Self::extension_handle_location(this));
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

    /// When pointer compression is enabled, the pointer to the extension is
    /// stored in the external pointer table and the object itself only contains a
    /// 32-bit external pointer handles. This simplifies alignment requirements
    /// and is also necessary for the sandbox.
    #[inline]
    pub unsafe fn extension_handle_location(this: *const Self) -> *mut u32 {
        internal_ExternalPointerMember_b9afb::storage_address(&raw const (*this).extension_) as *mut u32
    }

    #[inline]
    pub unsafe fn views(this: *const Self) -> Tagged_MaybeObject {
        if Self::has_detach_key(this) {
            return Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::kManyViews);
        }
        let res = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Cell_Weak_JSArrayBufferView>(
            Self::views_or_detach_key(this),
        );
        res
    }

    #[inline]
    pub unsafe fn set_views(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        Self::set_views_or_detach_key(
            this,
            internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, Union_Smi_Cell_Weak_JSArrayBufferView>(
                value,
                SourceLocation::CurrentIfDebug(),
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn detach_key(this: *const Self) -> internal_Tagged_c3d49<Cell, Tagged_HeapObject> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Cell>(
            Self::views_or_detach_key(this).base.GetHeapObjectAssumeStrong(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_detach_key(
        this: *mut Self,
        value: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::set_views_or_detach_key(this, Tagged_ac1b::internal_new_T_674_e6ea9::<Cell>(value), mode);
    }

    #[inline]
    pub unsafe fn has_detach_key(this: *const Self) -> bool {
        let value = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Cell_Weak_JSArrayBufferView>(
            Self::views_or_detach_key(this),
        );
        value.base.IsStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
            && IsCell_Tagged_HeapObject(value.base.GetHeapObjectAssumeStrong())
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
    pub unsafe fn AttachView(this: *mut Self, new_view: internal_Tagged_c3d49<JSArrayBufferView, Tagged_HeapObject>) {
        if !(*v8_flags.p()).track_array_buffer_views.to_bool() {
            return;
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&Self::is_shared(this)) || Self::has_detach_key(this) {
            return;
        }
        let current_views = Self::views(this);
        if current_views.base.op_eq::<1>(Self::kManyViews.base) {
            return;
        }
        if current_views.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
            || current_views.base.op_eq::<1>(Self::kNoView.base)
        {
            Self::set_views(
                this,
                Tagged_MaybeObject::internal_new_T_674_249b7::<JSArrayBufferView>(MakeWeak::<JSArrayBufferView>(
                    new_view,
                )),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        Self::set_views(
            this,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::kManyViews),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, bits: JSArrayBuffer_Bits) {
        __Cr___atomic_base_Bits_0_0f223::store(&raw mut (*this).bit_field_.base, bits, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> JSArrayBuffer_Bits {
        __Cr___atomic_base_Bits_0_0f223::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).bit_field_.base,
            memory_order_relaxed,
        )
    }

    /// [is_detachable]: false => this buffer cannot be detached.
    #[inline]
    pub unsafe fn is_detachable(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn set_is_detachable(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .internal_with_bool_const_70_f6eef::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                    value,
                ),
        );
    }

    /// [was_detached]: true => the buffer was previously detached.
    #[inline]
    pub unsafe fn was_detached(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    /// [is_shared]: true if this is a SharedArrayBuffer or a
    /// GrowableSharedArrayBuffer.
    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> StrongAlias<SharedFlagTag, bool> { Self::bit_field(this).is_shared() }

    #[inline]
    pub unsafe fn set_is_shared(this: *mut Self, value: StrongAlias<SharedFlagTag, bool>) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_shared(value));
    }

    /// [is_resizable_by_js]: true if this is a ResizableArrayBuffer or a
    /// GrowableSharedArrayBuffer.
    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> StrongAlias<ResizableFlagTag, bool> {
        Self::bit_field(this).is_resizable_by_js()
    }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(this: *mut Self, value: StrongAlias<ResizableFlagTag, bool>) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_resizable_by_js(value));
        let extension = Self::extension(this);
        if !extension.is_null() {
            ArrayBufferExtension::set_is_resizable_by_js(extension, value);
        }
    }

    /// [is_immutable]: true if this is an ImmutableArrayBuffer.
    #[inline]
    pub unsafe fn is_immutable(this: *const Self) -> bool {
        *StrongAlias::<ImmutableFlagTag, bool>::base_value_c69e5(&mut Self::bit_field(this).is_immutable())
    }

    #[inline]
    pub unsafe fn set_is_immutable(this: *mut Self, value: StrongAlias<ImmutableFlagTag, bool>) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_immutable(value));
    }

    #[inline]
    pub unsafe fn was_detached_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> bool {
        __Cr___atomic_base_Bits_0_0f223::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).bit_field_.base,
            memory_order_acquire,
        )
        .was_detached()
    }

    #[inline]
    pub unsafe fn set_was_detached(this: *mut Self, value: bool, p2: ReleaseStoreTag) {
        __Cr___atomic_base_Bits_0_0f223::store(
            &raw mut (*this).bit_field_.base,
            Self::bit_field(this).with_was_detached(value),
            memory_order_release,
        );
    }

    /// An ArrayBuffer is empty if its BackingStore is empty or if there is none.
    /// An empty ArrayBuffer will have a byte_length of zero but not necessarily a
    /// nullptr backing_store. An ArrayBuffer with a byte_length of zero may not
    /// necessarily be empty though, as it may be a GrowableSharedArrayBuffer.
    /// An ArrayBuffer with a size greater than zero is never empty.
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let mut backing_store = Self::GetBackingStore(this);
        let _backing_store = rt::guard(&raw mut backing_store);
        let is_empty = !backing_store.__Cr_to_bool_const_8afed() || BackingStore::IsEmpty(backing_store.op_arrow());
        is_empty
    }
}

impl JSArrayBufferView {
    //
    // JSArrayBufferView.
    //

    /// [buffer]: the underlying ArrayBuffer.
    #[inline]
    pub unsafe fn buffer(this: *const Self) -> internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject> {
        (*this).buffer_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_buffer(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSArrayBuffer::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).buffer_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> JSArrayBufferView_Bits {
        __Cr___atomic_base_Bits_0_6f306::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).bit_field_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: JSArrayBufferView_Bits) {
        __Cr___atomic_base_Bits_0_6f306::store(&raw mut (*this).bit_field_.base, value, memory_order_relaxed);
    }

    /// [byte_offset]: offset of typed array in bytes.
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

    /// [byte_length]: length of typed array in bytes.
    /// Only use for fixed-size arrays (`!IsVariableLength()`). Otherwise use
    /// `JSTypedArray::GetByteLength()`.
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
    pub unsafe fn is_length_tracking(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_is_length_tracking(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .internal_with_bool_const_70_3a04f::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn is_backed_by_rab(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn set_is_backed_by_rab(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .internal_with_bool_const_70_3a04f::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn IsVariableLength(this: *const Self) -> bool {
        Self::is_length_tracking(this) || Self::is_backed_by_rab(this)
    }
}

impl JSTypedArray {
    //
    // JSTypedArray.
    //

    #[inline]
    pub unsafe fn TypeAndElementSizeFor(kind: ElementsKind) -> pair<ExternalArrayType, usize> {
        match kind {
            UINT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint8Array, size_of::<u8>())
            }
            INT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalInt8Array, size_of::<i8>())
            }
            UINT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint16Array, size_of::<u16>())
            }
            INT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalInt16Array, size_of::<i16>())
            }
            UINT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint32Array, size_of::<u32>())
            }
            INT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalInt32Array, size_of::<i32>())
            }
            BIGUINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalBigUint64Array, size_of::<usize>())
            }
            BIGINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalBigInt64Array, size_of::<isize>())
            }
            UINT8_CLAMPED_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint8ClampedArray, size_of::<u8>())
            }
            FLOAT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalFloat32Array, size_of::<f32>())
            }
            FLOAT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalFloat64Array, size_of::<f64>())
            }
            FLOAT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalFloat16Array, size_of::<u16>())
            }
            RAB_GSAB_UINT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint8Array, size_of::<u8>())
            }
            RAB_GSAB_INT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalInt8Array, size_of::<i8>())
            }
            RAB_GSAB_UINT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint16Array, size_of::<u16>())
            }
            RAB_GSAB_INT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalInt16Array, size_of::<i16>())
            }
            RAB_GSAB_UINT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint32Array, size_of::<u32>())
            }
            RAB_GSAB_INT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalInt32Array, size_of::<i32>())
            }
            RAB_GSAB_BIGUINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalBigUint64Array, size_of::<usize>())
            }
            RAB_GSAB_BIGINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalBigInt64Array, size_of::<isize>())
            }
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalUint8ClampedArray, size_of::<u8>())
            }
            RAB_GSAB_FLOAT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalFloat32Array, size_of::<f32>())
            }
            RAB_GSAB_FLOAT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalFloat64Array, size_of::<f64>())
            }
            RAB_GSAB_FLOAT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::__Cr_new_T_T_155_a811d(kExternalFloat16Array, size_of::<u16>())
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// [base_pointer]: the ByteArray containing the backing store, if it is
    /// on-heap, or Smi::zero() if it is off-heap.
    #[inline]
    pub unsafe fn base_pointer(this: *const Self) -> Tagged_Union_Smi_ByteArray {
        (*this).base_pointer_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn base_pointer_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_Union_Smi_ByteArray {
        TaggedMember_Union_Smi_ByteArray::internal_Acquire_Load_const_749db(&raw const (*this).base_pointer_)
    }

    #[inline]
    pub unsafe fn set_base_pointer(
        this: *mut Self,
        value: Tagged_Union_Smi_ByteArray,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_ByteArray::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_b31c3(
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
        let mut out_of_bounds = false;
        Self::GetLengthOrOutOfBounds(this, &raw mut out_of_bounds)
    }

    #[inline]
    pub unsafe fn GetByteLength(this: *const Self) -> usize {
        if JSArrayBufferView::WasDetached(this as *const JSArrayBufferView) {
            return 0;
        }
        if JSArrayBufferView::IsVariableLength(this as *const JSArrayBufferView) {
            let mut out_of_bounds = false;
            return Self::GetVariableByteLengthOrOutOfBounds(this, &raw mut out_of_bounds);
        }
        JSArrayBufferView::byte_length(this as *const JSArrayBufferView)
    }

    #[inline]
    pub unsafe fn IsOutOfBounds(this: *const Self) -> bool {
        let mut out_of_bounds = false;
        Self::GetLengthOrOutOfBounds(this, &raw mut out_of_bounds);
        out_of_bounds
    }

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

    /// Note: this is a pointer compression specific optimization.
    /// Normally, on-heap typed arrays contain HeapObject value in |base_pointer|
    /// field and an offset in |external_pointer|.
    /// When pointer compression is enabled we want to combine decompression with
    /// the offset addition. In order to do that we add an isolate root to the
    /// |external_pointer| value and therefore the data pointer computation can
    /// is a simple addition of a (potentially sign-extended) |base_pointer| loaded
    /// as Tagged_t value and an |external_pointer| value.
    /// For full-pointer mode the compensation value is zero.
    #[inline]
    pub unsafe fn ExternalPointerCompensationForOnHeapArray(cage_base: PtrComprCageBase) -> usize {
        cage_base.address()
    }

    //
    // Serializer/deserializer support.
    //

    /// Initializes the external pointer value for on-heap typed arrays.
    #[inline]
    pub unsafe fn InitOnHeapDataPtrAfterDeserialization(this: *mut Self, isolate: *mut Isolate) {
        let offset = (ByteArray::OffsetOfDataStart_ByteArray().wrapping_sub(kHeapObjectTag) as usize)
            .wrapping_add(JSArrayBufferView::byte_offset(this as *const JSArrayBufferView));
        Self::set_external_pointer(
            this,
            isolate,
            offset.wrapping_add(Self::ExternalPointerCompensationForOnHeapArray(PtrComprCageBase::new_Isolate_ptr(
                isolate,
            ))),
        );
    }

    /// Use with care: returns raw pointer into heap.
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
        let address = (base as usize).wrapping_add(offset);
        Self::set_external_pointer(this, isolate, address);
        // This is the only spot in which the `base_pointer` field can be mutated
        // after object initialization. Note this can happen at most once, when
        // `JSTypedArray::GetBuffer` transitions from an on- to off-heap
        // representation.
        // To play well with Turbofan concurrency requirements, `base_pointer` is set
        // with a release store, after external_pointer has been set.
        Self::set_base_pointer(
            this,
            Tagged_Union_Smi_ByteArray::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
    }

    /// Whether the buffer's backing store is on-heap or off-heap.
    #[inline]
    pub unsafe fn is_on_heap(this: *const Self) -> bool {
        // Keep synced with `is_on_heap(AcquireLoadTag)`.
        Self::base_pointer(this).base.base.op_ne::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn is_on_heap_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> bool {
        // Keep synced with `is_on_heap()`.
        // Note: For Turbofan concurrency requirements, it's important that this
        // function reads only `base_pointer`.
        Self::base_pointer_AcquireLoadTag(this, tag).base.base.op_ne::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn Validate(
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> MaybeDirectHandle<Self> {
        if !IsJSTypedArray(receiver.internal_op_deref_const_1a7e3()) {
            let message = message_template::kNotTypedArray;
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_2), message)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // All errors throw the same message. In theory we could be more specific
        // here. However, many of the fast-paths do not distinguish and we'd rather be
        // consistent.
        let message: MessageTemplate = if access_mode == typed_array_access_mode::kWrite {
            message_template::kTypedArrayValidateWriteErrorOperation
        } else {
            message_template::kTypedArrayValidateErrorOperation
        };
        let array =
            internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(receiver, SourceLocation::CurrentIfDebug());
        if JSArrayBufferView::WasDetached(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ) {
            let operation = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    allocation_type::kYoung,
                ),
            );
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_3),
                        message,
                        operation,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        if access_mode == typed_array_access_mode::kWrite
            && JSArrayBuffer::is_immutable(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBuffer, JSArrayBuffer>(
                    JSArrayBufferView::buffer(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_4),
                        message,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            method_name,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        if JSArrayBufferView::IsVariableLength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ) && Self::IsOutOfBounds(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            let operation = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    allocation_type::kYoung,
                ),
            );
            let isolate_5 = isolate;
            Isolate::Throw(
                isolate_5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_5),
                        message,
                        operation,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // spec describes to return `buffer`, but it may disrupt current
        // implementations, and it's much useful to return array for now.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(array)
    }
}

impl JSDataViewOrRabGsabDataView {
    //
    // JSDataViewOrRabGsabDataView.
    //

    /// [data_pointer]: pointer to the actual data.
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
            // Invariant: byte_length of length tracking DataViews is 0.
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
            value: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).accounting_state_.base.base,
                memory_order_relaxed,
            ),
        };
        if state.is_marked() {
            return;
        }
        let previous_state = ArrayBufferExtension_AccountingState {
            value: __Cr___atomic_base_b8bb1::<usize>::fetch_or_usize(
                &raw mut (*this).accounting_state_.base,
                BitField_bool_1_1_usize::base_kMask_666ab,
                memory_order_relaxed,
            ),
        };
        if !previous_state.is_marked() {
            Heap::AccountMarkedArrayBufferExtension((*this).heap_, previous_state.accounting_length());
        }
    }

    #[inline]
    pub unsafe fn YoungMark(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_3247d(array_buffer_extension_age::kYoung, Self::age(this));
        rt::check!(_cmp, V8_Fatal, c"ArrayBufferExtension::Age::kYoung == age()");
        let old_state = Self::set_young_gc_state(this, array_buffer_extension_gc_state::Copied);
        if (*v8_flags.p()).minor_ms.to_bool() {
            let _cmp = base_CmpNEImpl_T_T_425_e82cf(old_state, array_buffer_extension_gc_state::Promoted);
            rt::check!(_cmp, V8_Fatal, c"old_state != GcState::Promoted");
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_3247d(old_state, array_buffer_extension_gc_state::Dead);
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
            let _cmp = base_CmpNEImpl_T_T_425_e82cf(old_state, array_buffer_extension_gc_state::Promoted);
            rt::check!(_cmp, V8_Fatal, c"old_state != GcState::Promoted");
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_3247d(array_buffer_extension_age::kYoung, Self::age(this));
            rt::check!(_cmp, V8_Fatal, c"ArrayBufferExtension::Age::kYoung == age()");
            let _cmp = base_CmpEQImpl_T_T_424_3247d(old_state, array_buffer_extension_gc_state::Dead);
            rt::check!(_cmp, V8_Fatal, c"old_state == GcState::Dead");
            // Safe since minor and major GCs are not interleaved.
            Self::Mark(this);
        }
    }
}

/// https://tc39.es/ecma262/#sec-canonicalnumericindexstring
/// Returns true if the lookup_key represents a valid index string.
pub unsafe fn CanonicalNumericIndexString(
    isolate: *mut Isolate,
    lookup_key: *const PropertyKey,
    is_minus_zero: *mut bool,
) -> bool {
    // 1. Assert: Type(argument) is String.
    *is_minus_zero = false;
    if (*lookup_key).is_element() {
        return true;
    }
    let key = internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(
        (*lookup_key).name(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let n be ! ToNumber(argument).
    let result = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<Smi, HeapNumber>>(
        String_::ToNumber_DirectHandle(isolate, key),
    );
    if IsMinusZero(result.internal_op_deref_const_1a7e3()) {
        // 2. If argument is "-0", return -0𝔽.
        // We are not performing SaveValue check for -0 because it'll be rejected
        // anyway.
        *is_minus_zero = true;
    } else {
        // 4. If SameValue(! ToString(n), argument) is false, return undefined.
        let str_ = Object::ToString_Object_DirectHandle(isolate, result).ToHandleChecked();
        // Avoid treating strings like "2E1" and "20" as the same key.
        if !Object::SameValue(
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
        ) {
            return false;
        }
    }
    true
}

impl JSArrayBuffer {
    pub unsafe fn Setup(
        this: *mut Self,
        shared: StrongAlias<SharedFlagTag, bool>,
        resizable: StrongAlias<ResizableFlagTag, bool>,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
        isolate: *mut Isolate,
        views: Tagged_MaybeObject,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        let finish_setup = JSArrayBuffer_Setup_Lambda { shared, isolate };
        Self::init_extension(this);
        Self::set_views_or_detach_key(
            this,
            internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, Union_Smi_Cell_Weak_JSArrayBufferView>(
                views,
                SourceLocation::CurrentIfDebug(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_bit_field(this, JSArrayBuffer_Bits::new(0));
        Self::set_is_shared(this, shared);
        Self::set_is_resizable_by_js(this, resizable);
        Self::set_is_detachable(this, !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared));
        CppHeapPointerMember::SetupLazilyInitialized(&raw mut (*this).base.cpp_heap_wrappable_);
        for i in 0..ArrayBufferBase::kEmbedderFieldCount {
            JSObject::SetEmbedderField(&raw mut (*this).base.base, i, Smi::zero());
        }
        if !backing_store.__Cr_to_bool_const_8afed() {
            Self::set_backing_store(this, isolate, EmptyBackingStoreBuffer());
            Self::set_byte_length(this, 0);
            Self::set_max_byte_length(this, 0);
            JSArrayBuffer_Setup_Lambda::call(&raw const finish_setup);
            return;
        }
        // Rest of the code here deals with attaching the BackingStore.
        let backing_store_buffer = BackingStore::buffer_start(backing_store.op_arrow());
        // Wasm memory always needs a backing store; this is guaranteed by reserving
        // at least one page for the BackingStore (so {IsEmpty()} is always false).
        // Non-empty backing stores must start at a non-null pointer.
        // Empty backing stores can be backed by an empty buffer pointer or by an
        // externally provided pointer: Either is acceptable. However, the pointer
        // must always point into the sandbox, so nullptr is not acceptable if the
        // sandbox is enabled.
        Self::set_backing_store(this, isolate, backing_store_buffer);
        // GSABs need to read their byte_length from the BackingStore. Maintain the
        // invariant that their byte_length field is always 0.
        let byte_len: usize = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&Self::is_shared(this))
            && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&Self::is_resizable_by_js(this))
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
        let max_byte_len: usize =
            if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&Self::is_resizable_by_js(this)) {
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
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
        );
        JSArrayBuffer_Setup_Lambda::call(&raw const finish_setup);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer_Setup_Lambda {
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub isolate: *mut Isolate,
}

impl JSArrayBuffer_Setup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Count usage may lead to a blink allocation, through the callback, which
        // may trigger a GC. It is important to delay this, until the array buffer
        // is properly initialized.
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*this).shared) {
            Isolate::CountUsage((*this).isolate, crate::include::v8_isolate::Isolate::kSharedArrayBufferConstructed);
        }
    }
}

impl JSArrayBuffer {
    pub unsafe fn Detach(
        buffer: DirectHandle<Self>,
        force_for_wasm_memory: bool,
        maybe_key: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let key = Self::DetachKey(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        let key_mismatch: bool = if !IsUndefined(key) {
            maybe_key.is_null() || !Object::StrictEquals(maybe_key.internal_op_deref_const_1a7e3(), key)
        } else {
            // Detach key is undefined; allow not passing maybe_key but disallow passing
            // something else than undefined.
            !maybe_key.is_null() && !IsUndefined(maybe_key.internal_op_deref_const_1a7e3())
        };
        if key_mismatch {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory(isolate_2),
                        message_template::kArrayBufferDetachKeyDoesntMatch,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        if Self::is_immutable(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTypedArrayImmutableBufferErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"DetachArrayBuffer".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        if Self::was_detached(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        if force_for_wasm_memory {
            // Skip the is_detachable() check.
        } else if !Self::is_detachable(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Not detachable, do nothing.
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        Self::DetachInternal(buffer, force_for_wasm_memory, isolate);
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn SetDetachKey(array_buffer: DirectHandle<Self>, key: DirectHandle<Object>, isolate: *mut Isolate) {
        if IsUndefined(key.internal_op_deref_const_1a7e3())
            && !Self::has_detach_key(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            return;
        }
        let cell = DirectHandle::<Cell>::internal_new_T_674_f08ef(Factory::NewCell(Isolate::factory(isolate)));
        Cell::set_value(
            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            key.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_detach_key(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            cell.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSTypedArray {
    #[inline]
    pub unsafe fn MarkDetached(typed_array: DirectHandle<Self>, isolate: *mut Isolate) {
        let current_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        rt::local!(update, MapUpdater);
        MapUpdater::ctor(update, isolate, current_map);
        let new_map = MapUpdater::ChangeInstanceType(update, map_updater_instance_type_change::kTypedArrayDetaching);
        JSObject::MigrateToMap(isolate, DirectHandle::<JSObject>::new_T_669::<Self>(typed_array), new_map, 0);
        HeapObject::WriteBoundedSizeField(
            typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            offset_of!(Self, raw_length_),
            0,
        );
        HeapObject::WriteBoundedSizeField(
            typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            offset_of!(JSArrayBufferView, raw_byte_length_),
            0,
        );
        // TODO(olivf, 467645277): Set the buffer to a canonical detached ab value.
    }
}

impl JSArrayBuffer {
    pub unsafe fn TryDetachViews(array_buffer: DirectHandle<Self>, isolate: *mut Isolate) -> bool {
        if !(*v8_flags.p()).track_array_buffer_views.to_bool() {
            return false;
        }
        let views = Self::views(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if views.base.op_eq::<1>(Self::kNoView.base) {
            return true;
        }
        if views.base.op_eq::<1>(Self::kManyViews.base) {
            return false;
        }
        let mut view_heap_object = Tagged_HeapObject::new();
        if !views
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut view_heap_object)
        {
            return true;
        }
        if IsJSTypedArray_Tagged_HeapObject(view_heap_object) {
            let typed_array = DirectHandle::<JSTypedArray>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTypedArray>(
                    view_heap_object,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            JSTypedArray::MarkDetached(typed_array, isolate);
            Self::set_views(
                array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::kNoView),
                UPDATE_WRITE_BARRIER,
            );
            return true;
        }
        // No need to track further if we failed to update the view.
        Self::set_views(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::kManyViews),
            UPDATE_WRITE_BARRIER,
        );
        false
    }

    pub unsafe fn DetachInternal(array_buffer: DirectHandle<Self>, force_for_wasm_memory: bool, isolate: *mut Isolate) {
        let disallow_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let extension = Self::extract_extension(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            disallow_gc,
        );
        if !extension.is_null() {
            Heap::DetachArrayBufferExtension(Isolate::heap(isolate), extension);
            // Prevent concurrent detachment vs background copying if an attacker
            // swapped the extension pointer to a shared buffer's extension.
            rt::check!(
                !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&ArrayBufferExtension::is_shared(extension)),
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
        Self::set_was_detached(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true, kReleaseStore);
        if Protectors::IsArrayBufferDetachingIntact(isolate) && !Self::TryDetachViews(array_buffer, isolate) {
            Protectors::InvalidateArrayBufferDetaching(isolate);
        }
        Self::set_backing_store(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            EmptyBackingStoreBuffer(),
        );
        Self::set_byte_length(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        if !Isolate::array_buffer_detach_callback(isolate).is_none() {
            if !CppHeapObjectWrapper::new(
                internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<Self>(
                    array_buffer.internal_op_deref_const_6bcd5(),
                ),
            )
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
        Self::set_is_immutable(this, StrongAlias::<ImmutableFlagTag, bool>::base_new_T_68e01(true));
        {
            let mut backing_store = Self::GetBackingStore(this);
            let _backing_store = rt::guard(&raw mut backing_store);
            if backing_store.__Cr_to_bool_const_8afed() {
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
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
        let _no_js = rt::guard(no_js);
        let buffer = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
            Tagged_Object::new_usize(raw_array_buffer),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&Self::is_resizable_by_js(buffer.op_arrow())),
            V8_Fatal,
            c"buffer->is_resizable_by_js()"
        );
        rt::check!(
            *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&Self::is_shared(buffer.op_arrow())),
            V8_Fatal,
            c"buffer->is_shared()"
        );
        BackingStore::byte_length(
            rt::scoped(Self::GetBackingStore(buffer.op_arrow())).0.op_arrow(),
            memory_order_seq_cst,
        )
    }

    pub unsafe fn GetResizableBackingStorePageConfiguration(
        isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        should_throw: ShouldThrow,
        page_size: *mut usize,
        initial_pages: *mut usize,
        max_pages: *mut usize,
    ) -> Maybe<bool> {
        *page_size = AllocatePageSize();
        if !RoundUpToPageSize(byte_length, *page_size, Self::kMaxByteLength, initial_pages) {
            if should_throw == kDontThrow {
                return v8_Nothing_135_9b137();
            }
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kInvalidArrayBufferLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        if !RoundUpToPageSize(max_byte_length, *page_size, Self::kMaxByteLength, max_pages) {
            if should_throw == kDontThrow {
                return v8_Nothing_135_9b137();
            }
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_3), message_template::kInvalidArrayBufferMaxLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn GetResizableBackingStorePageConfigurationImpl(
        isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        page_size: *mut usize,
        initial_pages: *mut usize,
        max_pages: *mut usize,
    ) -> __Cr_optional_15d95<i32> {
        *page_size = AllocatePageSize();
        if !RoundUpToPageSize(byte_length, *page_size, Self::kMaxByteLength, initial_pages) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kInvalidArrayBufferLength);
        }
        if !RoundUpToPageSize(max_byte_length, *page_size, Self::kMaxByteLength, max_pages) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kInvalidArrayBufferMaxLength);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
    }

    pub unsafe fn CreateExtension(
        this: *mut Self,
        isolate: *mut Isolate,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
    ) -> *mut ArrayBufferExtension {
        let _backing_store = rt::guard(&raw mut backing_store);
        // `Heap::InYoungGeneration` during full GC with sticky markbits is generally
        // inaccurate. However, a full GC will sweep both lists and promote all to
        // old, so it doesn't matter which list initially holds the extension in this
        // case.
        let age: ArrayBufferExtension_Age =
            if TrustedHeapLayout::InYoungGeneration(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base)
            {
                array_buffer_extension_age::kYoung
            } else {
                array_buffer_extension_age::kOld
            };
        let extension = rt::new_at(
            Malloced::op_new(size_of::<ArrayBufferExtension>()) as *mut ArrayBufferExtension,
            ArrayBufferExtension::new(
                Isolate::heap(isolate),
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
                age,
                Self::is_shared(this),
                Self::is_resizable_by_js(this),
            ),
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"JSArrayBuffer::CreateExtension".as_ptr(),
                __size_: 30,
                _of: std::marker::PhantomData,
            },
        );
        Self::set_extension_Isolate(this, isolate, extension);
        Heap::AppendArrayBufferExtension(Isolate::heap(isolate), extension);
        extension
    }
}

impl JSTypedArray {
    pub unsafe fn GetBuffer(this: *mut Self, isolate: *mut Isolate) -> Handle<JSArrayBuffer> {
        let self_ = DirectHandle::<Self>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            isolate,
        );
        let array_buffer = Handle::<JSArrayBuffer>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBuffer, JSArrayBuffer>(
                JSArrayBufferView::buffer(
                    self_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if !Self::is_on_heap(this) {
            // Already is off heap, so return the existing buffer.
            return array_buffer;
        }
        // The existing array buffer should be empty.
        // Allocate a new backing store and attach it to the existing array buffer.
        let byte_length = JSArrayBufferView::byte_length(
            self_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        );
        let mut backing_store = BackingStore::Allocate(
            isolate,
            byte_length,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if !backing_store.to_bool() {
            Heap::FatalProcessOutOfMemory(Isolate::heap(isolate), c"JSTypedArray::GetBuffer".as_ptr());
        }
        // Copy the elements into the backing store of the array buffer.
        if byte_length > 0 {
            rt::memcpy(
                BackingStore::buffer_start(backing_store.op_arrow()),
                Self::DataPtr(self_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                byte_length,
            );
        }
        // Since the buffer was never materialized before it can only have this one
        // view.
        // Attach the backing store to the array buffer.
        JSArrayBuffer::Setup(
            array_buffer.internal_op_arrow_const_e867b().op_arrow(),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
            shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(&raw mut backing_store),
            isolate,
            JSArrayBuffer::views(array_buffer.internal_op_arrow_const_e867b().op_arrow()),
        );
        // Clear the elements of the typed array.
        JSObject::set_elements(
            self_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<ByteArray>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_byte_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetOffHeapDataPtr(
            self_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            JSArrayBuffer::backing_store(array_buffer.internal_op_arrow_const_e867b().op_arrow()),
            0,
        );
        array_buffer
    }

    /// ES6 9.4.5.3
    /// https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-defineownproperty-p-desc
    /// static
    pub unsafe fn DefineOwnProperty(
        isolate: *mut Isolate,
        o: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        // 1. If Type(P) is String, then
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
        if (*lookup_key).is_element()
            || HeapObject::IsSmi_Object(key.internal_op_deref_const_1a7e3())
            || IsString(key.internal_op_deref_const_1a7e3())
        {
            // 1a. Let numericIndex be ! CanonicalNumericIndexString(P)
            // 1b. If numericIndex is not undefined, then
            let mut is_minus_zero = false;
            // Smi keys are definitely canonical
            if HeapObject::IsSmi_Object(key.internal_op_deref_const_1a7e3())
                || CanonicalNumericIndexString(isolate, lookup_key, &raw mut is_minus_zero)
            {
                // 1b i. If IsValidIntegerIndex(O, numericIndex) is false, return false.

                // IsValidIntegerIndex:
                let index = (*lookup_key).index();
                let mut out_of_bounds = false;
                let length = Self::GetLengthOrOutOfBounds(
                    o.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    &raw mut out_of_bounds,
                );
                if JSArrayBufferView::WasDetached(
                    o.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                ) || out_of_bounds
                    || index >= length
                {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError(
                                    Isolate::factory(isolate),
                                    message_template::kInvalidTypedArrayIndex,
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                if JSArrayBuffer::is_immutable(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBuffer, JSArrayBuffer>(
                        JSArrayBufferView::buffer(
                            o.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) {
                    // 10.4.5.3 [[DefineOwnProperty]] ( P, Desc )
                    // step 1.b.ii. If IsImmutableBuffer(O.[[ViewedArrayBuffer]]) is true...
                    // We need to validate that the new descriptor is compatible with the
                    // existing immutable property (which is non-configurable,
                    // non-writable).

                    let mut current_value = Handle::<Object>::new();
                    rt::local!(it, LookupIterator);
                    LookupIterator::ctor(
                        it,
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<Self>(o),
                        index,
                        LookupIterator::OWN,
                    );
                    if !Object::GetProperty(it, false).internal_To_T_const_80_722a3(&raw mut current_value) {
                        return v8_Nothing_135_9b137();
                    }
                    if PropertyDescriptor::IsAccessorDescriptor(desc)
                        || (PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc))
                        || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
                        || (PropertyDescriptor::has_writable(desc) && PropertyDescriptor::writable(desc))
                        || (PropertyDescriptor::has_value(desc)
                            && !Object::SameValue(
                                PropertyDescriptor::value(desc).internal_op_deref_const_fd519().base,
                                current_value.internal_op_deref_const_2e33d(),
                            ))
                    {
                        if GetShouldThrow(isolate, should_throw) == kDontThrow {
                            return v8_Just_T_148_b0ff5::<bool>(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                                        Isolate::factory(isolate),
                                        message_template::kRedefineDisallowed,
                                        key,
                                    )
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return v8_Nothing_135_9b137();
                        }
                    }
                    return v8_Just_T_148_b0ff5::<bool>(true);
                }
                if !(*lookup_key).is_element() || is_minus_zero {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError(
                                    Isolate::factory(isolate),
                                    message_template::kInvalidTypedArrayIndex,
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                // 1b ii. If Desc has a [[Configurable]] field and if
                //     Desc.[[Configurable]] is false, return false.
                // 1b iii. If Desc has an [[Enumerable]] field and if Desc.[[Enumerable]]
                //     is false, return false.
                // 1b iv. If IsAccessorDescriptor(Desc) is true, return false.
                // 1b v. If Desc has a [[Writable]] field and if Desc.[[Writable]] is
                //     false, return false.

                if PropertyDescriptor::IsAccessorDescriptor(desc) {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    key,
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                if (PropertyDescriptor::has_configurable(desc) && !PropertyDescriptor::configurable(desc))
                    || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
                    || (PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc))
                {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    key,
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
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
                    let value =
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(PropertyDescriptor::value(desc));
                    rt::local!(it, LookupIterator);
                    LookupIterator::ctor(
                        it,
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<Self>(o),
                        index,
                        LookupIterator::OWN,
                    );
                    if JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                        it,
                        value,
                        PropertyDescriptor::ToAttributes(desc),
                        JSObject::DONT_FORCE_FIELD,
                        enforce_define_semantics::kSet,
                    )
                    .IsEmpty()
                    {
                        return v8_Nothing_135_9b137();
                    }
                }
                // 1b vii. Return true.
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
        }
        // 4. Return ! OrdinaryDefineOwnProperty(O, P, Desc).
        JSReceiver::OrdinaryDefineOwnProperty(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<Self>(o),
            lookup_key,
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
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
        let _no_js = rt::guard(no_js);
        let array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
            Tagged_Object::new_usize(raw_array),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            JSArrayBufferView::is_length_tracking(array.op_arrow() as *const JSArrayBufferView),
            V8_Fatal,
            c"array->is_length_tracking()"
        );
        let buffer = JSArrayBufferView::buffer(array.op_arrow() as *const JSArrayBufferView);
        rt::check!(
            *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(buffer.op_arrow())),
            V8_Fatal,
            c"buffer->is_resizable_by_js()"
        );
        rt::check!(
            *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow())),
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
        let element_byte_size = ElementsKindToByteSize(JSObject::GetElementsKind(array.op_arrow() as *const JSObject));
        rt::div(
            backing_byte_length
                .wrapping_sub(JSArrayBufferView::byte_offset(array.op_arrow() as *const JSArrayBufferView)),
            element_byte_size as usize,
        )
    }

    /// Only valid to call when IsVariableLength() is true.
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
    pub raw_byte_length_: UnalignedValueMember<usize, 8>,
    pub raw_max_byte_length_: UnalignedValueMember<usize, 8>,
    pub backing_store_: UnalignedValueMember<usize, 8>,
    pub extension_: internal_ExternalPointerMember_b9afb,
    pub bit_field_: __Cr_atomic_d82f7<JSArrayBuffer_Bits, __Cr___atomic_base_Bits_0_0f223>,
}

impl JSArrayBuffer {
    // The maximum length for JSArrayBuffer's supported by V8.
    // On 32-bit architectures we limit this to 2GiB, so that
    // we can continue to use CheckBounds with the Unsigned31
    // restriction for the length.

    pub const kMaxByteLength: usize = kMaxSafeBufferSizeForSandbox;
}

/// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer_Bits {
    pub base: BitFieldGroup<JSArrayBuffer_Bits, u32>,
}

impl JSArrayBuffer_Bits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn was_detached(self) -> bool {
        self.base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn with_was_detached(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_f6eef::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_shared(self) -> StrongAlias<SharedFlagTag, bool> {
        self.base.internal_get_const_64_97a2b::<SharedFlagTag, 3, { BitField_SharedFlag_3_1::base_kMask_64b85 }>()
    }

    #[inline]
    pub unsafe fn with_is_shared(self, value: StrongAlias<SharedFlagTag, bool>) -> Self {
        self.base.internal_with_T_const_70_cd5e3::<SharedFlagTag, 3, { BitField_SharedFlag_3_1::base_kMask_64b85 }, { base_kShift_26d4c }>(value)
    }

    #[inline]
    pub unsafe fn is_resizable_by_js(self) -> StrongAlias<ResizableFlagTag, bool> {
        self.base.internal_get_const_64_97a2b::<ResizableFlagTag, 4, { BitField_ResizableFlag_4_1::base_kMask_717f3 }>()
    }

    #[inline]
    pub unsafe fn with_is_resizable_by_js(self, value: StrongAlias<ResizableFlagTag, bool>) -> Self {
        self.base.internal_with_T_const_70_cd5e3::<ResizableFlagTag, 4, { BitField_ResizableFlag_4_1::base_kMask_717f3 }, { base_kShift_148a0 }>(value)
    }

    #[inline]
    pub unsafe fn is_immutable(self) -> StrongAlias<ImmutableFlagTag, bool> {
        self.base.internal_get_const_64_97a2b::<ImmutableFlagTag, 5, { BitField_ImmutableFlag_5_1::base_kMask_c90ef }>()
    }

    #[inline]
    pub unsafe fn with_is_immutable(self, value: StrongAlias<ImmutableFlagTag, bool>) -> Self {
        self.base.internal_with_T_const_70_cd5e3::<ImmutableFlagTag, 5, { BitField_ImmutableFlag_5_1::base_kMask_c90ef }, { base_kShift_aba77 }>(value)
    }
}

impl JSArrayBuffer {
    pub const kNoView: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 0 } };

    pub const kManyViews: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 2 } };

    #[inline]
    pub unsafe fn NotValidMask(mode: TypedArrayAccessMode) -> u32 {
        match mode {
            typed_array_access_mode::kRead => return BitField_bool_2_1::base_kMask_79836,
            typed_array_access_mode::kWrite => {
                return BitField_bool_2_1::base_kMask_79836 | BitField_ImmutableFlag_5_1::base_kMask_c90ef;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSizeWithEmbedderFields: i32 =
        Self::kHeaderSize + ArrayBufferBase::kEmbedderFieldCount * kEmbedderDataSlotSize;
}

/// Each JSArrayBuffer (with a backing store) has a corresponding native-heap
/// allocated ArrayBufferExtension for GC purposes and storing the backing store.
/// When marking a JSArrayBuffer, the GC also marks the native
/// extension-object. The GC periodically iterates all extensions concurrently
/// and frees unmarked ones.
/// https://docs.google.com/document/d/1-ZrLdlFX1nXT3z-FAgLbKal1gI8Auiaya_My-a0UJ28/edit
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferExtension {
    pub base: ExternalPointerTable_ManagedResource,
    pub heap_: *mut Heap,
    pub backing_store_: shared_ptr<BackingStore, *mut BackingStore>,
    pub next_: *mut ArrayBufferExtension,
    pub accounting_state_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub young_gc_state_: __Cr_atomic_d82f7<u8, __atomic_base_WaitState_0>,
    /// Trusted copies of the in-sandbox JSArrayBuffer flags. We verify that the
    /// in-sandbox flags match these trusted copies during critical operations.
    pub is_shared_: StrongAlias<SharedFlagTag, bool>,
    pub is_resizable_by_js_: StrongAlias<ResizableFlagTag, bool>,
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<BackingStore, *mut BackingStore>::dtor(&raw mut (*this).backing_store_);
    }
}

pub type ArrayBufferExtension_Age = u8;
pub mod array_buffer_extension_age {
    pub const kYoung: u8 = 0;
    pub const kOld: u8 = 1;
}

/// Packs `accounting_length`, `age` and the GC mark bit into a single integer
/// for consistent accounting, allowing resize while concurrently marking and
/// sweeping. With separate atomics for `marked` and `accounting_length`, a
/// `Resize(delta)` on the main thread races with `Mark()` on a marker thread.
/// Main thread:
///   R1: `accounting_length += delta`
///   R2: `if (marked) marked_bytes_ += delta`
/// MarkerThread:
///   M1: `if (!marked.exchange(true))`
///   M2: `marked_bytes_ += accounting_length`
/// A possible interleaving of these operations is M1 -> R1 -> M2 -> R2 which
/// results in double-accounting of `delta`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferExtension_AccountingState {
    pub value: usize,
}

impl ArrayBufferExtension_AccountingState {
    #[inline]
    pub unsafe fn accounting_length(self) -> usize {
        BitField_usize_2_62_usize::base_decode_usize_f7343::<
            { BitField_usize_2_62_usize::base_kMask_82c0a },
            { base_kShift_e82a8 },
        >(self.value)
    }

    #[inline]
    pub unsafe fn age(self) -> ArrayBufferExtension_Age {
        BitField_u8_0_1_usize::base_decode_usize_b90a7::<
            { BitField_u8_0_1_usize::base_kMask_e9e87 },
            { base_kShift_185f4 },
        >(self.value)
    }

    #[inline]
    pub unsafe fn is_marked(self) -> bool {
        BitField_bool_1_1_usize::base_decode_usize_b947b::<{ BitField_bool_1_1_usize::base_kMask_666ab }>(self.value)
    }
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
        age: ArrayBufferExtension_Age,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_resizable_by_js: StrongAlias<ResizableFlagTag, bool>,
    ) -> Self {
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut this = Self {
            base: ExternalPointerTable_ManagedResource::new(),
            heap_: heap,
            backing_store_: shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
            next_: std::ptr::null_mut::<Self>(),
            accounting_state_: rt::room!(__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>),
            young_gc_state_: rt::room!(__Cr_atomic_d82f7<u8, __atomic_base_WaitState_0>),
            is_shared_: rt::room!(StrongAlias<SharedFlagTag, bool>),
            is_resizable_by_js_: rt::room!(StrongAlias<ResizableFlagTag, bool>),
        };
        this.accounting_state_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(
            BitField_usize_2_62_usize::base_encode_usize_51b63::<
                { BitField_usize_2_62_usize::base_kMax_528cd },
                { base_kShift_e82a8 },
            >(BackingStore::PerIsolateAccountingLength(this.backing_store_.op_arrow()))
                | BitField_u8_0_1_usize::base_encode_u8_12c89::<
                    { BitField_u8_0_1_usize::base_kMax_21f90 },
                    { base_kShift_185f4 },
                >(age),
        );
        this.young_gc_state_ =
            __Cr_atomic_d82f7::<u8, __atomic_base_WaitState_0>::__Cr_new_T_e4ee5(array_buffer_extension_gc_state::Dead);
        this.is_shared_ = is_shared;
        this.is_resizable_by_js_ = is_resizable_by_js;
        this
    }

    #[inline]
    pub unsafe fn Unmark(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
            &raw mut (*this).accounting_state_.base,
            !BitField_bool_1_1_usize::base_kMask_666ab,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).accounting_state_.base.base,
                memory_order_relaxed,
            ),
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
    pub unsafe fn backing_store(this: *mut Self) -> shared_ptr<BackingStore, *mut BackingStore> {
        shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3((*this).backing_store_)
    }

    #[inline]
    pub unsafe fn RemoveBackingStore(this: *mut Self) -> shared_ptr<BackingStore, *mut BackingStore> {
        shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut (*this).backing_store_)
    }

    #[inline]
    pub unsafe fn accounting_length(this: *const Self) -> usize {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).accounting_state_.base.base,
                memory_order_relaxed,
            ),
        }
        .accounting_length()
    }

    /// Applies `delta` to `accounting_length` and returns the AccountingState
    /// before the update.
    #[inline]
    pub unsafe fn UpdateAccountingLength(this: *mut Self, delta: isize) -> ArrayBufferExtension_AccountingState {
        if delta >= 0 {
            return ArrayBufferExtension_AccountingState {
                value: __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                    &raw mut (*this).accounting_state_.base,
                    BitField_usize_2_62_usize::base_encode_usize_51b63::<
                        { BitField_usize_2_62_usize::base_kMax_528cd },
                        { base_kShift_e82a8 },
                    >(delta as usize),
                    memory_order_relaxed,
                ),
            };
        }
        ArrayBufferExtension_AccountingState {
            value: __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                &raw mut (*this).accounting_state_.base,
                BitField_usize_2_62_usize::base_encode_usize_51b63::<
                    { BitField_usize_2_62_usize::base_kMax_528cd },
                    { base_kShift_e82a8 },
                >(delta.wrapping_neg() as usize),
                memory_order_relaxed,
            ),
        }
    }

    /// Clears `accounting_length` and returns the AccountingState before the
    /// update.
    #[inline]
    pub unsafe fn ClearAccountingLength(this: *mut Self) -> ArrayBufferExtension_AccountingState {
        ArrayBufferExtension_AccountingState {
            value: __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                &raw mut (*this).accounting_state_.base,
                BitField_u8_0_1_usize::base_kMask_e9e87 | BitField_bool_1_1_usize::base_kMask_666ab,
                memory_order_relaxed,
            ),
        }
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, extension: *mut Self) { (*this).next_ = extension; }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> StrongAlias<SharedFlagTag, bool> { (*this).is_shared_ }

    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> StrongAlias<ResizableFlagTag, bool> {
        (*this).is_resizable_by_js_
    }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(this: *mut Self, value: StrongAlias<ResizableFlagTag, bool>) {
        (*this).is_resizable_by_js_ = value;
    }

    #[inline]
    pub unsafe fn age(this: *const Self) -> ArrayBufferExtension_Age {
        ArrayBufferExtension_AccountingState {
            value: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).accounting_state_.base.base,
                memory_order_relaxed,
            ),
        }
        .age()
    }

    /// Updates `age` and returns the AccountingState before the update.
    #[inline]
    pub unsafe fn SetOld(this: *mut Self) -> ArrayBufferExtension_AccountingState {
        ArrayBufferExtension_AccountingState {
            value: __Cr___atomic_base_b8bb1::<usize>::fetch_or_usize(
                &raw mut (*this).accounting_state_.base,
                BitField_u8_0_1_usize::base_kMask_e9e87,
                memory_order_relaxed,
            ),
        }
    }

    #[inline]
    pub unsafe fn SetYoung(this: *mut Self) -> ArrayBufferExtension_AccountingState {
        ArrayBufferExtension_AccountingState {
            value: __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                &raw mut (*this).accounting_state_.base,
                !BitField_u8_0_1_usize::base_kMask_e9e87,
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
        __atomic_base_WaitState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).young_gc_state_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_young_gc_state(
        this: *mut Self,
        value: ArrayBufferExtension_GcState,
    ) -> ArrayBufferExtension_GcState {
        __atomic_base_WaitState_0::exchange(&raw mut (*this).young_gc_state_.base, value, memory_order_relaxed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferView {
    pub base: JSAPIObjectWithEmbedderSlots,
    pub buffer_: TaggedMember_JSArrayBuffer,
    pub bit_field_: __Cr_atomic_d82f7<JSArrayBufferView_Bits, __Cr___atomic_base_Bits_0_6f306>,
    pub raw_byte_offset_: UnalignedValueMember<usize, 8>,
    pub raw_byte_length_: UnalignedValueMember<usize, 8>,
}

/// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferView_Bits {
    pub base: BitFieldGroup<JSArrayBufferView_Bits, u32>,
}

impl JSArrayBufferView_Bits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

pub type JSArrayBufferView_Flag = u32;
impl JSArrayBufferView {
    pub const kNone: JSArrayBufferView_Flag = 0;
    pub const kIsLengthTracking: JSArrayBufferView_Flag = BitField_bool_0_1::base_kMask_7f9bd;
    pub const kIsBackedByRab: JSArrayBufferView_Flag = BitField_bool_1_1::base_kMask_abb4b;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArray {
    pub base: JSArrayBufferView,
    pub raw_length_: UnalignedValueMember<usize, 8>,
    pub external_pointer_: UnalignedValueMember<usize, 8>,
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
    pub data_pointer_: UnalignedValueMember<usize, 8>,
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
