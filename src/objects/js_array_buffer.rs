// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-array-buffer-inl.h, src/objects/js-array-buffer.cc, src/objects/js-array-buffer.h

use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView};
use crate::include::v8_internal::{
    ARRAY_BUFFER_EXTENSION_TAG, HEAP_OBJECT_TAG, MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX, NULL_ADDRESS,
    NULL_EXTERNAL_POINTER_HANDLE,
};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_typed_array::TypedArray;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicGcState, AtomicJSArrayBufferBits, AtomicJSArrayBufferViewBits, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::api::api::Utils;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BitField,
};
use crate::src::base::logging::{check, check_ge, check_implies, unreachable, v8_fatal};
use crate::src::base::macros::round_down_usize;
use crate::src::base::strong_alias::{ImmutableFlag, InitializedFlag, ResizableFlag, SharedFlag};
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    AcquireLoadTag, AllocationType, EMBEDDER_DATA_SLOT_SIZE, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY,
    EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY,
    EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY,
    EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType, HeapObjectReferenceType, PtrComprCageBase, RELEASE_STORE,
    ReleaseStoreTag, ShouldThrow, TypedArrayAccessMode, U_INTPTR_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::get_ptr_compr_cage_base_with_object;
use crate::src::execution::isolate::{Isolate, return_failure, return_failure_2, throw_new_error};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::objects;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_byte_size};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::{
    HeapObject, is_cell_heap_object, is_js_typed_array, is_js_typed_array_heap_object, is_string,
};
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSAPIObjectWithEmbedderSlots, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::{InstanceTypeChange, MapUpdater};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{EnforceDefineSemantics, Object, WriteBarrierMode, get_should_throw};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionCell, Weak, make_weak,
};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberCell, UnalignedValueMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::external_pointer_table::ManagedResource;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::empty_backing_store_buffer;
use crate::src::utils::allocation::{Malloced, allocate_page_size};
use crate::src::utils::utils::round_up_to_page_size;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::elements_kind::is_typed_array_or_rab_gsab_typed_array_elements_kind,
    src::objects::heap_object::is_js_array_buffer_view_heap_object, src::objects::heap_object::is_name,
    src::objects::object_predicates::is_number,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer {
    pub base: JSAPIObjectWithEmbedderSlots,
    pub views_or_detach_key: TaggedMemberCell,
    pub raw_byte_length: UnalignedValueMember<usize, 8>,
    pub raw_max_byte_length: UnalignedValueMember<usize, 8>,
    pub backing_store: UnalignedValueMember<usize, 8>,
    pub extension: ExternalPointerMember,
    pub bit_field: AtomicJSArrayBufferBits,
}

rt::derives!(JSArrayBuffer, base: JSAPIObjectWithEmbedderSlots);

/// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferBits {
    pub base: BitFieldGroup<JSArrayBufferBits, u32>,
}

rt::derives!(JSArrayBufferBits, base: BitFieldGroup<JSArrayBufferBits, u32>);

impl JSArrayBufferBits {
    #[inline]
    pub unsafe fn was_detached(self) -> bool { self.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_was_detached(self, value: bool) -> Self {
        self.with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_shared(self) -> SharedFlag {
        self.get::<SharedFlag, 3, 1, { <BitField<SharedFlag, 3, 1>>::MASK_SHARED_FLAG }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_shared(self, value: SharedFlag) -> Self {
        self.with::<SharedFlag, 3, 1, { <BitField<SharedFlag, 3, 1>>::MASK_SHARED_FLAG }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_resizable_by_js(self) -> ResizableFlag {
        self.get::<ResizableFlag, 4, 1, { <BitField<ResizableFlag, 4, 1>>::MASK_RESIZABLE_FLAG }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_resizable_by_js(self, value: ResizableFlag) -> Self {
        self.with::<ResizableFlag, 4, 1, { <BitField<ResizableFlag, 4, 1>>::MASK_RESIZABLE_FLAG }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_immutable(self) -> ImmutableFlag {
        self.get::<ImmutableFlag, 5, 1, { <BitField<ImmutableFlag, 5, 1>>::MASK_IMMUTABLE_FLAG }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_immutable(self, value: ImmutableFlag) -> Self {
        self.with::<ImmutableFlag, 5, 1, { <BitField<ImmutableFlag, 5, 1>>::MASK_IMMUTABLE_FLAG }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value)
    }
}

impl JSArrayBuffer {
    // The maximum length for JSArrayBuffer's supported by V8.
    // On 32-bit architectures we limit this to 2GiB, so that
    // we can continue to use CheckBounds with the Unsigned31
    // restriction for the length.

    pub const MAX_BYTE_LENGTH: usize = MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX;
}

impl JSArrayBufferBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl JSArrayBuffer {
    pub const NO_VIEW: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    pub const MANY_VIEWS: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 2 } };

    pub unsafe fn gsab_byte_length_plain(p0: *mut Isolate, p1: usize) -> usize {
        Self::gsab_byte_length(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn not_valid_mask(mode: TypedArrayAccessMode) -> u32 {
        match mode {
            TypedArrayAccessMode::Read => <BitField<bool, 2, 1>>::MASK_BOOL,
            TypedArrayAccessMode::Write => {
                <BitField<bool, 2, 1>>::MASK_BOOL | <BitField<ImmutableFlag, 5, 1>>::MASK_IMMUTABLE_FLAG
            }
        }
    }
}

rt::forward!(JSArrayBufferBits as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSArrayBuffer {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE_WITH_EMBEDDER_FIELDS: i32 =
        Self::HEADER_SIZE + ArrayBufferBase::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE;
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
    pub base: ManagedResource,
    pub heap: Ptr<Heap>,
    pub backing_store: shared_ptr<BackingStore>,
    pub next: Ptr<ArrayBufferExtension>,
    pub accounting_state: atomic<usize, __atomic_base<usize>>,
    pub young_gc_state: AtomicGcState,
    /// Trusted copies of the in-sandbox JSArrayBuffer flags. We verify that the
    /// in-sandbox flags match these trusted copies during critical operations.
    pub is_shared: SharedFlag,
    pub is_resizable_by_js: ResizableFlag,
}

rt::derives!(ArrayBufferExtension, base: ManagedResource);

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn destroy(&self) { self.backing_store.destroy(); }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayBufferExtensionAge {
    Young = 0,
    Old = 1,
}

/// Packs `accounting_length`, `age` and the GC mark bit into a single integer
/// for consistent accounting, allowing resize while concurrently marking and
/// sweeping. With separate atomics for `marked` and `accounting_length`, a
/// `Resize(delta)` on the main thread races with `mark()` on a marker thread.
/// Main thread:
///   R1: `accounting_length += delta`
///   R2: `if (marked) marked_bytes += delta`
/// MarkerThread:
///   M1: `if (!marked.exchange(true))`
///   M2: `marked_bytes += accounting_length`
/// A possible interleaving of these operations is M1 -> R1 -> M2 -> R2 which
/// results in double-accounting of `delta`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccountingState {
    pub value: usize,
}

impl AccountingState {
    #[inline]
    pub unsafe fn accounting_length(self) -> usize {
        BitField::<usize, 2, 62, usize>::decode::<{ BitField::<usize, 2, 62, usize>::MASK_USIZE }, { BIT_FIELD_SHIFT_2 }>(
            self.value,
        )
    }

    #[inline]
    pub unsafe fn age(self) -> ArrayBufferExtensionAge {
        ArrayBufferExtensionAge::from_raw(BitField::<u8, 0, 1, usize>::decode::<
            { BitField::<u8, 0, 1, usize>::MASK_U8 },
            { BIT_FIELD_SHIFT_0 },
        >(self.value))
    }

    #[inline]
    pub unsafe fn is_marked(self) -> bool {
        BitField::<bool, 1, 1, usize>::decode::<{ BitField::<bool, 1, 1, usize>::MASK_BOOL }>(self.value)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GcState {
    Dead = 0,
    Copied,
    Promoted,
}

impl ArrayBufferExtensionAge {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Old as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        mut backing_store: shared_ptr<BackingStore>,
        age: ArrayBufferExtensionAge,
        is_shared: SharedFlag,
        is_resizable_by_js: ResizableFlag,
    ) -> Self {
        let _backing_store = rt::guard(backing_store.p());
        let mut this = Self {
            base: ManagedResource::new(),
            heap,
            backing_store: shared_ptr::new_move(backing_store.p()),
            next: Ptr::null(),
            accounting_state: rt::room!(atomic<usize, __atomic_base<usize>>),
            young_gc_state: rt::room!(AtomicGcState),
            is_shared: rt::room!(SharedFlag),
            is_resizable_by_js: rt::room!(ResizableFlag),
        };
        this.accounting_state = atomic::<usize, __atomic_base<usize>>::from_value(
            BitField::<usize, 2, 62, usize>::encode::<{ BitField::<usize, 2, 62, usize>::MAX }, { BIT_FIELD_SHIFT_2 }>(
                this.backing_store.per_isolate_accounting_length(),
            ) | BitField::<u8, 0, 1, usize>::encode::<{ BitField::<u8, 0, 1, usize>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                age as u8,
            ),
        );
        this.young_gc_state = AtomicGcState::from_value(GcState::Dead);
        this.is_shared = is_shared;
        this.is_resizable_by_js = is_resizable_by_js;
        this
    }

    #[inline]
    pub unsafe fn unmark(&self) {
        self.accounting_state.fetch_and(!BitField::<bool, 1, 1, usize>::MASK_BOOL, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn is_marked(&self) -> bool {
        AccountingState { value: self.accounting_state.load(MEMORY_ORDER_RELAXED) }.is_marked()
    }

    #[inline]
    pub unsafe fn young_unmark(&self) {
        rt::dcheck!(matches!(self.age(), ArrayBufferExtensionAge::Young));
        self.set_young_gc_state(GcState::Dead);
        self.unmark();
    }

    #[inline]
    // DCHECK_EQ(ArrayBufferExtension::Age::Young, age());
    pub unsafe fn is_young_marked(&self) -> bool { !matches!(self.young_gc_state(), GcState::Dead) }

    #[inline]
    // DCHECK_EQ(ArrayBufferExtension::Age::Young, age());
    pub unsafe fn is_young_promoted(&self) -> bool { matches!(self.young_gc_state(), GcState::Promoted) }

    #[inline]
    pub unsafe fn backing_store(&self) -> shared_ptr<BackingStore> { shared_ptr::new_copy(self.backing_store) }

    #[inline]
    pub unsafe fn remove_backing_store(&self) -> shared_ptr<BackingStore> {
        shared_ptr::new_move(self.backing_store.p())
    }

    #[inline]
    pub unsafe fn accounting_length(&self) -> usize {
        AccountingState { value: self.accounting_state.load(MEMORY_ORDER_RELAXED) }.accounting_length()
    }

    /// Applies `delta` to `accounting_length` and returns the AccountingState
    /// before the update.
    #[inline]
    pub unsafe fn update_accounting_length(&self, delta: isize) -> AccountingState {
        if delta >= 0 {
            return AccountingState {
                value: self.accounting_state.fetch_add(
                    BitField::<usize, 2, 62, usize>::encode::<
                        { BitField::<usize, 2, 62, usize>::MAX },
                        { BIT_FIELD_SHIFT_2 },
                    >(delta as usize),
                    MEMORY_ORDER_RELAXED,
                ),
            };
        }
        AccountingState {
            value: self.accounting_state.fetch_sub(
                BitField::<usize, 2, 62, usize>::encode::<
                    { BitField::<usize, 2, 62, usize>::MAX },
                    { BIT_FIELD_SHIFT_2 },
                >(delta.wrapping_neg() as usize),
                MEMORY_ORDER_RELAXED,
            ),
        }
    }

    /// Clears `accounting_length` and returns the AccountingState before the
    /// update.
    #[inline]
    pub unsafe fn clear_accounting_length(&self) -> AccountingState {
        AccountingState {
            value: self.accounting_state.fetch_and(
                BitField::<u8, 0, 1, usize>::MASK_U8 | BitField::<bool, 1, 1, usize>::MASK_BOOL,
                MEMORY_ORDER_RELAXED,
            ),
        }
    }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn set_next(&self, extension: Ptr<Self>) { self.m().next = extension; }

    #[inline]
    pub unsafe fn is_shared(&self) -> SharedFlag { self.is_shared }

    #[inline]
    pub unsafe fn is_resizable_by_js(&self) -> ResizableFlag { self.is_resizable_by_js }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(&self, value: ResizableFlag) { self.m().is_resizable_by_js = value; }

    #[inline]
    pub unsafe fn age(&self) -> ArrayBufferExtensionAge {
        AccountingState { value: self.accounting_state.load(MEMORY_ORDER_RELAXED) }.age()
    }

    /// Updates `age` and returns the AccountingState before the update.
    #[inline]
    pub unsafe fn set_old(&self) -> AccountingState {
        AccountingState {
            value: self.accounting_state.fetch_or(BitField::<u8, 0, 1, usize>::MASK_U8, MEMORY_ORDER_RELAXED),
        }
    }

    #[inline]
    pub unsafe fn set_young(&self) -> AccountingState {
        AccountingState {
            value: self.accounting_state.fetch_and(!BitField::<u8, 0, 1, usize>::MASK_U8, MEMORY_ORDER_RELAXED),
        }
    }

    #[inline]
    pub unsafe fn young_gc_state(&self) -> GcState {
        AtomicBaseFalse::<GcState, __cxx_atomic_base_impl<GcState>>::load(&self.young_gc_state, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_young_gc_state(&self, value: GcState) -> GcState {
        AtomicBaseFalse::<GcState, __cxx_atomic_base_impl<GcState>>::exchange(
            &self.young_gc_state,
            value,
            MEMORY_ORDER_RELAXED,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferView {
    pub base: JSAPIObjectWithEmbedderSlots,
    pub buffer: TaggedMember<JSArrayBuffer>,
    pub bit_field: AtomicJSArrayBufferViewBits,
    pub raw_byte_offset: UnalignedValueMember<usize, 8>,
    pub raw_byte_length: UnalignedValueMember<usize, 8>,
}

rt::derives!(JSArrayBufferView, base: JSAPIObjectWithEmbedderSlots);

/// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferViewBits {
    pub base: BitFieldGroup<JSArrayBufferViewBits, u32>,
}

rt::derives!(JSArrayBufferViewBits, base: BitFieldGroup<JSArrayBufferViewBits, u32>);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSArrayBufferViewFlag {
    None = 0,
    IsLengthTracking,
    IsBackedByRab,
}

impl JSArrayBufferViewBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSArrayBufferViewBits as New<u32>: new(p1: u32) -> Self = Self::new);

const _: () = assert!((offset_of!(JSArrayBufferView, raw_byte_offset) & (U_INTPTR_SIZE - 1) as usize) == 0);

const _: () = assert!((offset_of!(JSArrayBufferView, raw_byte_length) & (U_INTPTR_SIZE - 1) as usize) == 0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArray {
    pub base: JSArrayBufferView,
    pub raw_length: UnalignedValueMember<usize, 8>,
    pub external_pointer: UnalignedValueMember<usize, 8>,
    pub base_pointer: TaggedMember<Union<Smi, ByteArray>>,
}

rt::derives!(JSTypedArray, base: JSArrayBufferView);
const _: () = assert!(JSTypedArray::MAX_BYTE_LENGTH == TypedArray::MAX_BYTE_LENGTH);

impl JSTypedArray {
    pub const MAX_BYTE_LENGTH: usize = JSArrayBuffer::MAX_BYTE_LENGTH;

    pub const MAX_SIZE_IN_HEAP: usize = 64;

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE_WITH_EMBEDDER_FIELDS: i32 =
        Self::HEADER_SIZE + ArrayBufferView::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDetachedTypedArray {
    pub base: JSTypedArray,
}

rt::derives!(JSDetachedTypedArray, base: JSTypedArray);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8JSTypedArray {
    pub base: JSTypedArray,
}

rt::derives!(Uint8JSTypedArray, base: JSTypedArray);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewOrRabGsabDataView {
    pub base: JSArrayBufferView,
    pub data_pointer: UnalignedValueMember<usize, 8>,
}

rt::derives!(JSDataViewOrRabGsabDataView, base: JSArrayBufferView);

impl JSDataViewOrRabGsabDataView {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE_WITH_EMBEDDER_FIELDS: i32 =
        Self::HEADER_SIZE + ArrayBufferView::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataView {
    pub base: JSDataViewOrRabGsabDataView,
}

rt::derives!(JSDataView, base: JSDataViewOrRabGsabDataView);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRabGsabDataView {
    pub base: JSDataViewOrRabGsabDataView,
}

rt::derives!(JSRabGsabDataView, base: JSDataViewOrRabGsabDataView);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayConstructor {
    pub base: JSFunctionWithPrototype,
}

rt::derives!(TypedArrayConstructor, base: JSFunctionWithPrototype);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Uint8TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int8TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Int8TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint16TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Uint16TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int16TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Int16TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Uint32TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Int32TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Float16TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Float32TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Float64TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8ClampedTypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Uint8ClampedTypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Biguint64TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Biguint64TypedArrayConstructor, base: TypedArrayConstructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bigint64TypedArrayConstructor {
    pub base: TypedArrayConstructor,
}

rt::derives!(Bigint64TypedArrayConstructor, base: TypedArrayConstructor);

impl JSArrayBuffer {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    //
    // JSArrayBuffer.

    #[inline]
    pub unsafe fn views_or_detach_key(&self) -> TaggedUnionCell { self.views_or_detach_key.load_4() }

    #[inline]
    pub unsafe fn set_views_or_detach_key(&self, value: TaggedUnionCell, mode: WriteBarrierMode) {
        self.views_or_detach_key.store_heap_object_ptr_3(self.base.base.base.base.p(), value, mode);
    }

    /// [byte_length]: length in bytes
    #[inline]
    pub unsafe fn byte_length(&self) -> usize {
        // Use get_byte_length() for growable SharedArrayBuffers.
        // DCHECK(!is_shared() || !is_resizable_by_js());
        self.byte_length_unchecked()
    }

    #[inline]
    pub unsafe fn byte_length_unchecked(&self) -> usize {
        self.read_bounded_size_field(offset_of!(Self, raw_byte_length))
    }

    #[inline]
    pub unsafe fn set_byte_length(&self, value: usize) {
        self.write_bounded_size_field(offset_of!(Self, raw_byte_length), value);
    }

    /// [max_byte_length]: maximum length in bytes
    #[inline]
    pub unsafe fn max_byte_length(&self) -> usize {
        self.read_bounded_size_field(offset_of!(Self, raw_max_byte_length))
    }

    #[inline]
    pub unsafe fn set_max_byte_length(&self, value: usize) {
        self.write_bounded_size_field(offset_of!(Self, raw_max_byte_length), value);
    }

    /// [backing_store]: backing memory for this array
    /// It should not be assumed that this will be nullptr for empty ArrayBuffers.
    #[inline]
    pub unsafe fn backing_store(&self) -> Ptr<rt::c_void> {
        self.backing_store_with_cage_base(get_ptr_compr_cage_base_with_object(TaggedHeapObject::from_heap_object(
            self.base.base.base.base.p(),
        )))
    }

    #[inline]
    pub unsafe fn backing_store_with_cage_base(&self, cage_base: PtrComprCageBase) -> Ptr<rt::c_void> {
        let value = self.read_sandboxed_pointer_field(offset_of!(Self, backing_store), cage_base);
        Ptr::new(value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn set_backing_store(&self, isolate: Ptr<Isolate>, value: Ptr<rt::c_void>) {
        let addr = value.raw() as usize;
        self.write_sandboxed_pointer_field(offset_of!(Self, backing_store), isolate, addr);
    }

    /// Get a reference to backing store of this array buffer, if there is a
    /// backing store. Returns nullptr if there is no backing store (e.g. detached
    /// or a zero-length array buffer).
    #[inline]
    pub unsafe fn get_backing_store(&self) -> shared_ptr<BackingStore> {
        let ext = self.extension();
        if ext.is_null() { <shared_ptr<BackingStore>>::from_ptrrtcvoid(Ptr::null()) } else { ext.backing_store() }
    }

    #[inline]
    pub unsafe fn get_byte_length(&self) -> usize {
        let is_shared_ = self.is_shared();
        let is_resizable = self.is_resizable_by_js();
        let ext = self.extension();
        if *is_shared_.to_ref() && *is_resizable.to_ref() {
            // Invariant: byte_length for GSAB is 0 (it needs to be read from the
            // BackingStore). Don't use the byte_length getter, which DCHECKs that it's
            // not used on growable SharedArrayBuffers.
            rt::dcheck!(0 == self.byte_length_unchecked());
            // The extension might be null if the byte length is read after allocation
            // but before the backing store is attached (e.g., during memory
            // measurement).
            if ext.is_null() {
                return 0;
            }
            sbxcheck!(
                *ext.is_shared().to_ref() && *ext.is_resizable_by_js().to_ref(),
                c"ext->is_shared() && ext->is_resizable_by_js()"
            );
            return rt::scoped(ext.backing_store()).0.byte_length(MEMORY_ORDER_SEQ_CST);
        }
        // Non-shared ArrayBuffers must only have their byte length read from the main
        // thread to avoid data races (as the main thread may update it when
        // materializing an on-heap TypedArray's buffer, detaching, or resizing).
        //
        // For non-resizable SharedArrayBuffers, byte_length is immutable after
        // construction, so it can safely be read from a background thread (e.g.
        // during concurrent memory measurement).
        // DCHECK(is_shared || LocalHeap::Current()->is_main_thread());
        self.byte_length()
    }

    #[inline]
    pub unsafe fn init_extension(&self) {
        // The extension field is lazily-initialized, so set it to null initially.
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            self.extension_handle_location(),
            NULL_EXTERNAL_POINTER_HANDLE,
        );
    }

    /// [extension]: extension object used for GC
    #[inline]
    pub unsafe fn extension(&self) -> Ptr<ArrayBufferExtension> {
        Ptr::new(self.read_external_pointer_field_2::<97>(
            offset_of!(Self, extension),
            IsolateForSandbox::from_isolate(Isolate::Current()),
        ) as *mut ArrayBufferExtension)
    }

    #[inline]
    pub unsafe fn set_extension(&self, isolate: Ptr<Isolate>, extension: Ptr<ArrayBufferExtension>) {
        // DCHECK_NOT_NULL(extension);
        self.init_external_pointer_field::<{ ARRAY_BUFFER_EXTENSION_TAG }>(
            offset_of!(Self, extension),
            IsolateForSandbox::from_isolate(isolate),
            extension.raw() as usize,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WriteBarrier::for_array_buffer_extension(isolate, Tagged::from_ptr(self.p()), extension);
    }

    /// Returns the current extension and resets it to nullptr. Expects a witness
    /// DisallowGarbageCollection to make sure the returned extension isn't freed
    /// while a pointer to it is held on stack.
    #[inline]
    pub unsafe fn extract_extension(
        &self,
        isolate: Ptr<Isolate>,
        disallow_gc: DisallowGarbageCollection,
    ) -> Ptr<ArrayBufferExtension> {
        let handle = AsAtomic32::relaxed_load_u32(self.extension_handle_location());
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return Ptr::null();
        }
        Ptr::new(isolate.external_pointer_table().exchange(handle, NULL_ADDRESS, ARRAY_BUFFER_EXTENSION_TAG)
            as *mut ArrayBufferExtension)
    }

    /// When pointer compression is enabled, the pointer to the extension is
    /// stored in the external pointer table and the object itself only contains a
    /// 32-bit external pointer handles. This simplifies alignment requirements
    /// and is also necessary for the sandbox.
    #[inline]
    pub unsafe fn extension_handle_location(&self) -> Ptr<u32> {
        Ptr::new(self.extension.storage_address() as *mut u32)
    }

    #[inline]
    pub unsafe fn views(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if self.has_detach_key() {
            return TaggedUnion::from_tagged_smi(Self::MANY_VIEWS);
        }
        let res = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_2::<Union3<Smi, Cell, Weak<JSArrayBufferView>>>(self.views_or_detach_key());
        // DCHECK(res.is_smi() || res.IsWeak() || res.IsCleared());
        res
    }

    #[inline]
    pub unsafe fn set_views(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(!self.has_detach_key());
        rt::dcheck!(
            value.base.is_weak_weak()
                || value.base.eq_strong(Self::NO_VIEW.base)
                || value.base.eq_strong(Self::MANY_VIEWS.base)
        );
        self.set_views_or_detach_key(
            cast::<Union3<Smi, Cell, Weak<JSArrayBufferView>>, MaybeObject, _, _>(value),
            mode,
        );
    }

    #[inline]
    // DCHECK(has_detach_key());
    pub unsafe fn detach_key(&self) -> Tagged<Cell> {
        cast::<Cell, HeapObject, _, _>(self.views_or_detach_key().base.get_heap_object_assume_strong())
    }

    #[inline]
    pub unsafe fn set_detach_key(&self, value: Tagged<Cell>, mode: WriteBarrierMode) {
        self.set_views_or_detach_key(TaggedUnionCell::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn has_detach_key(&self) -> bool {
        let value = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_2::<Union3<Smi, Cell, Weak<JSArrayBufferView>>>(self.views_or_detach_key());
        value.is_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
            && is_cell_heap_object(value.get_heap_object_assume_strong())
    }

    #[inline]
    pub unsafe fn detach_key_with_isolate(&self, isolate: Ptr<Isolate>) -> TaggedObject {
        if !self.has_detach_key() {
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        self.detach_key().value()
    }

    #[inline]
    pub unsafe fn attach_view(&self, new_view: Tagged<JSArrayBufferView>) {
        if !V8_FLAGS.track_array_buffer_views.to_value() {
            return;
        }
        if *self.is_shared().to_ref() || self.has_detach_key() {
            return;
        }
        let current_views = self.views();
        if current_views.eq_strong(Self::MANY_VIEWS.base) {
            return;
        }
        if current_views.is_cleared_weak() || current_views.eq_strong(Self::NO_VIEW.base) {
            self.set_views(TaggedUnion::from_tagged_weak(make_weak(new_view)), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return;
        }
        rt::dcheck!(is_js_array_buffer_view_heap_object(current_views.base.get_heap_object_assume_weak_weak()));
        self.set_views(TaggedUnion::from_tagged_smi(Self::MANY_VIEWS), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn set_bit_field(&self, bits: JSArrayBufferBits) {
        AtomicBaseFalse::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::store(
            &self.bit_field,
            bits,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn bit_field(&self) -> JSArrayBufferBits {
        AtomicBaseFalse::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::load(
            &self.bit_field,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// [is_detachable]: false => this buffer cannot be detached.
    #[inline]
    pub unsafe fn is_detachable(&self) -> bool {
        self.bit_field().get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_detachable(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value),
        );
    }

    /// [was_detached]: true => the buffer was previously detached.
    #[inline]
    pub unsafe fn was_detached(&self) -> bool {
        self.bit_field().get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>()
    }

    /// [is_shared]: true if this is a SharedArrayBuffer or a
    /// GrowableSharedArrayBuffer.
    #[inline]
    pub unsafe fn is_shared(&self) -> SharedFlag { self.bit_field().is_shared() }

    #[inline]
    pub unsafe fn set_is_shared(&self, value: SharedFlag) {
        self.set_bit_field(self.bit_field().with_is_shared(value));
    }

    /// [is_resizable_by_js]: true if this is a ResizableArrayBuffer or a
    /// GrowableSharedArrayBuffer.
    #[inline]
    pub unsafe fn is_resizable_by_js(&self) -> ResizableFlag { self.bit_field().is_resizable_by_js() }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(&self, value: ResizableFlag) {
        self.set_bit_field(self.bit_field().with_is_resizable_by_js(value));
        let extension = self.extension();
        if !extension.is_null() {
            extension.set_is_resizable_by_js(value);
        }
    }

    /// [is_immutable]: true if this is an ImmutableArrayBuffer.
    #[inline]
    pub unsafe fn is_immutable(&self) -> bool { *Ptr::to(&mut self.bit_field().is_immutable()).value_move() }

    #[inline]
    pub unsafe fn set_is_immutable(&self, value: ImmutableFlag) {
        self.set_bit_field(self.bit_field().with_is_immutable(value));
    }

    #[inline]
    pub unsafe fn was_detached_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> bool {
        AtomicBaseFalse::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::load(
            &self.bit_field,
            MEMORY_ORDER_ACQUIRE,
        )
        .was_detached()
    }

    #[inline]
    pub unsafe fn set_was_detached(&self, value: bool, p2: ReleaseStoreTag) {
        AtomicBaseFalse::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::store(
            &self.bit_field,
            self.bit_field().with_was_detached(value),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// An ArrayBuffer is empty if its BackingStore is empty or if there is none.
    /// An empty ArrayBuffer will have a byte_length of zero but not necessarily a
    /// nullptr backing_store. An ArrayBuffer with a byte_length of zero may not
    /// necessarily be empty though, as it may be a GrowableSharedArrayBuffer.
    /// An ArrayBuffer with a size greater than zero is never empty.
    #[inline]
    pub unsafe fn is_empty(&self) -> bool {
        rt::scoped!(shared_ptr<BackingStore>, backing_store = self.get_backing_store());
        let is_empty = !backing_store.to_bool() || backing_store.is_empty();
        rt::dcheck!(!is_empty || self.byte_length() == 0);
        is_empty
    }
}

impl JSArrayBufferView {
    //
    // JSArrayBufferView.

    /// [buffer]: the underlying ArrayBuffer.
    #[inline]
    pub unsafe fn buffer(&self) -> Tagged<JSArrayBuffer> { self.buffer.load() }

    #[inline]
    pub unsafe fn set_buffer(&self, value: Tagged<JSArrayBuffer>, mode: WriteBarrierMode) {
        self.buffer.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bit_field(&self) -> JSArrayBufferViewBits {
        AtomicBaseFalse::<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>::load(
            &self.bit_field,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_bit_field(&self, value: JSArrayBufferViewBits) {
        AtomicBaseFalse::<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>::store(
            &self.bit_field,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// [byte_offset]: offset of typed array in bytes.
    #[inline]
    pub unsafe fn byte_offset(&self) -> usize { self.read_bounded_size_field(offset_of!(Self, raw_byte_offset)) }

    #[inline]
    pub unsafe fn set_byte_offset(&self, value: usize) {
        self.write_bounded_size_field(offset_of!(Self, raw_byte_offset), value);
    }

    /// [byte_length]: length of typed array in bytes.
    /// Only use for fixed-size arrays (`!is_variable_length()`). Otherwise use
    /// `JSTypedArray::get_byte_length()`.
    #[inline]
    pub unsafe fn byte_length(&self) -> usize { self.read_bounded_size_field(offset_of!(Self, raw_byte_length)) }

    #[inline]
    pub unsafe fn set_byte_length(&self, value: usize) {
        self.write_bounded_size_field(offset_of!(Self, raw_byte_length), value);
    }

    #[inline]
    pub unsafe fn was_detached(&self) -> bool { self.buffer().was_detached() }

    #[inline]
    pub unsafe fn is_detached_or_out_of_bounds(&self) -> bool {
        let backing_buffer = self.buffer();
        if backing_buffer.was_detached() {
            return true;
        }
        if !self.is_backed_by_rab() {
            // TypedArrays backed by GSABs or regular AB/SABs are never out of bounds.
            // This shortcut is load-bearing; this enables determining
            // is_detached_or_out_of_bounds without consulting the BackingStore.
            return false;
        }
        let buffer_byte_length = rt::scoped(backing_buffer.get_backing_store()).0.byte_length(MEMORY_ORDER_RELAXED);
        // Length-tracking ArrayBufferViews have byte_length() == 0, so this math
        // works.
        self.byte_offset().wrapping_add(self.byte_length()) > buffer_byte_length
    }

    #[inline]
    pub unsafe fn is_length_tracking(&self) -> bool {
        self.bit_field().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_length_tracking(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_backed_by_rab(&self) -> bool {
        self.bit_field().get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_backed_by_rab(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_variable_length(&self) -> bool { self.is_length_tracking() || self.is_backed_by_rab() }
}

impl JSTypedArray {
    //
    // JSTypedArray.

    #[inline]
    pub unsafe fn type_and_element_size_for(kind: ElementsKind) -> pair<ExternalArrayType, usize> {
        match kind {
            ElementsKind::UINT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT8_ARRAY, size_of::<u8>())
            }
            ElementsKind::INT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_INT8_ARRAY, size_of::<i8>())
            }
            ElementsKind::UINT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT16_ARRAY, size_of::<u16>())
            }
            ElementsKind::INT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_INT16_ARRAY, size_of::<i16>())
            }
            ElementsKind::UINT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT32_ARRAY, size_of::<u32>())
            }
            ElementsKind::INT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_INT32_ARRAY, size_of::<i32>())
            }
            ElementsKind::BIGUINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_BIG_UINT64_ARRAY, size_of::<usize>())
            }
            ElementsKind::BIGINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_BIGINT64_ARRAY, size_of::<isize>())
            }
            ElementsKind::UINT8_CLAMPED_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT8_CLAMPED_ARRAY, size_of::<u8>())
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_FLOAT32_ARRAY, size_of::<f32>())
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_FLOAT64_ARRAY, size_of::<f64>())
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_FLOAT16_ARRAY, size_of::<u16>())
            }
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT8_ARRAY, size_of::<u8>())
            }
            ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_INT8_ARRAY, size_of::<i8>())
            }
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT16_ARRAY, size_of::<u16>())
            }
            ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_INT16_ARRAY, size_of::<i16>())
            }
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT32_ARRAY, size_of::<u32>())
            }
            ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_INT32_ARRAY, size_of::<i32>())
            }
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_BIG_UINT64_ARRAY, size_of::<usize>())
            }
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_BIGINT64_ARRAY, size_of::<isize>())
            }
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_UINT8_CLAMPED_ARRAY, size_of::<u8>())
            }
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_FLOAT32_ARRAY, size_of::<f32>())
            }
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_FLOAT64_ARRAY, size_of::<f64>())
            }
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                pair::<ExternalArrayType, usize>::with_u1(EXTERNAL_FLOAT16_ARRAY, size_of::<u16>())
            }
            _ => unreachable!(),
        }
    }

    /// [base_pointer]: the ByteArray containing the backing store, if it is
    /// on-heap, or Smi::zero() if it is off-heap.
    #[inline]
    pub unsafe fn base_pointer(&self) -> TaggedUnion<Union<Smi, ByteArray>, TaggedObject> { self.base_pointer.load_3() }

    #[inline]
    pub unsafe fn base_pointer_with_acquire_load_tag(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, ByteArray>, TaggedObject> {
        self.base_pointer.acquire_load::<TaggedUnion<Union<Smi, ByteArray>, TaggedObject>>()
    }

    #[inline]
    pub unsafe fn set_base_pointer(
        &self,
        value: TaggedUnion<Union<Smi, ByteArray>, TaggedObject>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.base_pointer.release_store(self.base.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn external_pointer(&self) -> usize {
        self.external_pointer_with_cage_base(get_ptr_compr_cage_base_with_object(TaggedHeapObject::from_heap_object(
            self.base.base.base.base.base.p(),
        )))
    }

    #[inline]
    pub unsafe fn external_pointer_with_cage_base(&self, cage_base: PtrComprCageBase) -> usize {
        self.read_sandboxed_pointer_field(offset_of!(Self, external_pointer), cage_base)
    }

    #[inline]
    pub unsafe fn set_external_pointer(&self, isolate: Ptr<Isolate>, value: usize) {
        self.write_sandboxed_pointer_field(offset_of!(Self, external_pointer), isolate, value);
    }

    #[inline]
    pub unsafe fn get_length_or_out_of_bounds(&self, out_of_bounds: Ptr<bool>) -> usize {
        rt::dcheck!(!*out_of_bounds);
        if self.was_detached() {
            return 0;
        }
        if self.is_variable_length() {
            return self.get_variable_length_or_out_of_bounds(out_of_bounds);
        }
        rt::div(self.byte_length(), self.element_size())
    }

    #[inline]
    pub unsafe fn get_length(&self) -> usize {
        let mut out_of_bounds = false;
        self.get_length_or_out_of_bounds(out_of_bounds.p())
    }

    #[inline]
    pub unsafe fn get_byte_length(&self) -> usize {
        if self.was_detached() {
            return 0;
        }
        if self.is_variable_length() {
            let mut out_of_bounds = false;
            return self.get_variable_byte_length_or_out_of_bounds(out_of_bounds.p());
        }
        self.byte_length()
    }

    #[inline]
    pub unsafe fn is_out_of_bounds(&self) -> bool {
        let mut out_of_bounds = false;
        self.get_length_or_out_of_bounds(out_of_bounds.p());
        out_of_bounds
    }

    #[inline]
    pub unsafe fn for_fixed_typed_array(
        array_type: ExternalArrayType,
        element_size: Ptr<usize>,
        element_kind: Ptr<ElementsKind>,
    ) {
        match array_type {
            EXTERNAL_UINT8_ARRAY => {
                *element_size.m() = size_of::<u8>();
                *element_kind.m() = ElementsKind::UINT8_ELEMENTS;
                return;
            }
            EXTERNAL_INT8_ARRAY => {
                *element_size.m() = size_of::<i8>();
                *element_kind.m() = ElementsKind::INT8_ELEMENTS;
                return;
            }
            EXTERNAL_UINT16_ARRAY => {
                *element_size.m() = size_of::<u16>();
                *element_kind.m() = ElementsKind::UINT16_ELEMENTS;
                return;
            }
            EXTERNAL_INT16_ARRAY => {
                *element_size.m() = size_of::<i16>();
                *element_kind.m() = ElementsKind::INT16_ELEMENTS;
                return;
            }
            EXTERNAL_UINT32_ARRAY => {
                *element_size.m() = size_of::<u32>();
                *element_kind.m() = ElementsKind::UINT32_ELEMENTS;
                return;
            }
            EXTERNAL_INT32_ARRAY => {
                *element_size.m() = size_of::<i32>();
                *element_kind.m() = ElementsKind::INT32_ELEMENTS;
                return;
            }
            EXTERNAL_BIG_UINT64_ARRAY => {
                *element_size.m() = size_of::<usize>();
                *element_kind.m() = ElementsKind::BIGUINT64_ELEMENTS;
                return;
            }
            EXTERNAL_BIGINT64_ARRAY => {
                *element_size.m() = size_of::<isize>();
                *element_kind.m() = ElementsKind::BIGINT64_ELEMENTS;
                return;
            }
            EXTERNAL_UINT8_CLAMPED_ARRAY => {
                *element_size.m() = size_of::<u8>();
                *element_kind.m() = ElementsKind::UINT8_CLAMPED_ELEMENTS;
                return;
            }
            EXTERNAL_FLOAT32_ARRAY => {
                *element_size.m() = size_of::<f32>();
                *element_kind.m() = ElementsKind::FLOAT32_ELEMENTS;
                return;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                *element_size.m() = size_of::<f64>();
                *element_kind.m() = ElementsKind::FLOAT64_ELEMENTS;
                return;
            }
            EXTERNAL_FLOAT16_ARRAY => {
                *element_size.m() = size_of::<u16>();
                *element_kind.m() = ElementsKind::FLOAT16_ELEMENTS;
                return;
            }
            _ => {}
        }
        unreachable!()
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
    pub unsafe fn external_pointer_compensation_for_on_heap_array(cage_base: PtrComprCageBase) -> usize {
        cage_base.address()
    }

    //
    // Serializer/deserializer support.

    /// Initializes the external pointer value for on-heap typed arrays.
    #[inline]
    pub unsafe fn init_on_heap_data_ptr_after_deserialization(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(self.is_on_heap());
        // DCHECK_EQ(external_pointer.value(), NULL_ADDRESS);
        let offset =
            (ByteArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as usize).wrapping_add(self.byte_offset());
        self.set_external_pointer(
            isolate,
            offset.wrapping_add(Self::external_pointer_compensation_for_on_heap_array(PtrComprCageBase::from_isolate(
                isolate,
            ))),
        );
    }

    /// Use with care: returns raw pointer into heap.
    #[inline]
    pub unsafe fn data_ptr(&self) -> Ptr<rt::c_void> {
        // Zero-extend Tagged_t to Address according to current compression scheme
        // so that the addition with |external_pointer| (which already contains
        // compensated offset value) will decompress the tagged value.
        // See JSTypedArray::external_pointer_compensation_for_on_heap_array() for details.
        Ptr::new(self.external_pointer().wrapping_add(self.base_pointer().ptr() as u32 as usize) as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn set_off_heap_data_ptr(&self, isolate: Ptr<Isolate>, base: Ptr<rt::c_void>, offset: usize) {
        let address = (base.raw() as usize).wrapping_add(offset);
        self.set_external_pointer(isolate, address);
        // This is the only spot in which the `base_pointer` field can be mutated
        // after object initialization. Note this can happen at most once, when
        // `JSTypedArray::get_buffer` transitions from an on- to off-heap
        // representation.
        // To play well with Turbofan concurrency requirements, `base_pointer` is set
        // with a release store, after external_pointer has been set.
        self.set_base_pointer(
            TaggedUnion::from_tagged_smi(Smi::zero()),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        rt::dcheck!(address == self.data_ptr().raw() as usize);
    }

    /// Whether the buffer's backing store is on-heap or off-heap.
    #[inline]
    pub unsafe fn is_on_heap(&self) -> bool {
        // Keep synced with `is_on_heap(AcquireLoadTag)`.
        self.base_pointer().ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn is_on_heap_with_tag(&self, tag: AcquireLoadTag) -> bool {
        // Keep synced with `is_on_heap()`.
        // Note: For Turbofan concurrency requirements, it's important that this
        // function reads only `base_pointer`.
        self.base_pointer_with_acquire_load_tag(tag).ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn validate(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
        access_mode: TypedArrayAccessMode,
    ) -> MaybeDirectHandle<Self> {
        if !is_js_typed_array(receiver.deref_object()) {
            let message = MessageTemplate::NotTypedArray;
            throw_new_error!(isolate, new_type_error(message));
        }
        // All errors throw the same message. In theory we could be more specific
        // here. However, many of the fast-paths do not distinguish and we'd rather be
        // consistent.
        let message: MessageTemplate = if matches!(access_mode, TypedArrayAccessMode::Write) {
            MessageTemplate::TypedArrayValidateWriteErrorOperation
        } else {
            MessageTemplate::TypedArrayValidateErrorOperation
        };
        let array = cast::<Self, Object, _, DirectHandle<Self>>(receiver);
        if array.was_detached() {
            let operation = <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
            );
            throw_new_error!(isolate, new_type_error_with_args_string_direct_handle(message, operation));
        }
        if matches!(access_mode, TypedArrayAccessMode::Write)
            && cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(array.buffer()).is_immutable()
        {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    message,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
        if array.is_variable_length() && array.is_out_of_bounds() {
            let operation = <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
            );
            throw_new_error!(isolate, new_type_error_with_args_string_direct_handle(message, operation));
        }
        // spec describes to return `buffer`, but it may disrupt current
        // implementations, and it's much useful to return array for now.
        MaybeDirectHandle::from_direct_handle(array)
    }
}

impl JSDataViewOrRabGsabDataView {
    //
    // JSDataViewOrRabGsabDataView.

    /// [data_pointer]: pointer to the actual data.
    #[inline]
    pub unsafe fn data_pointer(&self) -> Ptr<rt::c_void> {
        self.data_pointer_with_cage_base(get_ptr_compr_cage_base_with_object(TaggedHeapObject::from_heap_object(
            self.base.base.base.base.base.p(),
        )))
    }

    #[inline]
    pub unsafe fn data_pointer_with_cage_base(&self, cage_base: PtrComprCageBase) -> Ptr<rt::c_void> {
        let value = self.read_sandboxed_pointer_field(offset_of!(Self, data_pointer), cage_base);
        Ptr::new(value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn set_data_pointer(&self, isolate: Ptr<Isolate>, ptr: Ptr<rt::c_void>) {
        let value = ptr.raw() as usize;
        self.write_sandboxed_pointer_field(offset_of!(Self, data_pointer), isolate, value);
    }
}

impl JSRabGsabDataView {
    #[inline]
    pub unsafe fn get_byte_length(&self) -> usize {
        if self.is_out_of_bounds() {
            return 0;
        }
        if self.is_length_tracking() {
            // Invariant: byte_length of length tracking DataViews is 0.
            rt::dcheck!(0 == JSArrayBufferView::byte_length(self));
            return self.buffer().get_byte_length().wrapping_sub(self.byte_offset());
        }
        self.byte_length()
    }

    #[inline]
    pub unsafe fn is_out_of_bounds(&self) -> bool {
        if !self.is_backed_by_rab() {
            return false;
        }
        if self.is_length_tracking() {
            return self.byte_offset() > self.buffer().get_byte_length();
        }
        self.byte_offset().wrapping_add(self.byte_length()) > self.buffer().get_byte_length()
    }
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn mark(&self) {
        let state = AccountingState { value: self.accounting_state.load(MEMORY_ORDER_RELAXED) };
        if state.is_marked() {
            return;
        }
        let previous_state = AccountingState {
            value: self.accounting_state.fetch_or(BitField::<bool, 1, 1, usize>::MASK_BOOL, MEMORY_ORDER_RELAXED),
        };
        if !previous_state.is_marked() {
            self.heap.account_marked_array_buffer_extension(previous_state.accounting_length());
        }
    }

    #[inline]
    pub unsafe fn young_mark(&self) {
        let _cmp = matches!(self.age(), ArrayBufferExtensionAge::Young);
        rt::check!(_cmp, v8_fatal, c"ArrayBufferExtension::Age::kYoung == age()");
        let old_state = self.set_young_gc_state(GcState::Copied);
        if V8_FLAGS.minor_ms.to_value() {
            let _cmp = !matches!(old_state, GcState::Promoted);
            rt::check!(_cmp, v8_fatal, c"old_state != GcState::Promoted");
        } else {
            let _cmp = matches!(old_state, GcState::Dead);
            rt::check!(_cmp, v8_fatal, c"old_state == GcState::Dead");
        }
        // Safe since minor and major GCs are not interleaved.
        self.mark();
    }

    #[inline]
    pub unsafe fn young_mark_promoted(&self) {
        // When iterating promoted pages the extension object is already set as
        // being promoted which happens before the page iteration. This may even run
        // racefully between AB sweeping and page iteration.
        let old_state = self.set_young_gc_state(GcState::Promoted);
        if V8_FLAGS.minor_ms.to_value() {
            let _cmp = !matches!(old_state, GcState::Promoted);
            rt::check!(_cmp, v8_fatal, c"old_state != GcState::Promoted");
        } else {
            let _cmp = matches!(self.age(), ArrayBufferExtensionAge::Young);
            rt::check!(_cmp, v8_fatal, c"ArrayBufferExtension::Age::kYoung == age()");
            let _cmp = matches!(old_state, GcState::Dead);
            rt::check!(_cmp, v8_fatal, c"old_state == GcState::Dead");
            // Safe since minor and major GCs are not interleaved.
            self.mark();
        }
    }
}

/// https://tc39.es/ecma262/#sec-canonicalnumericindexstring
/// Returns true if the lookup_key represents a valid index string.
pub unsafe fn canonical_numeric_index_string(
    isolate: Ptr<Isolate>,
    lookup_key: Ptr<PropertyKey>,
    is_minus_zero: Ptr<bool>,
) -> bool {
    // 1. Assert: Type(argument) is String.
    // DCHECK(lookup_key.is_element() || IsString(*lookup_key.name()));
    *is_minus_zero.m() = false;
    if lookup_key.is_element() {
        return true;
    }
    let key = cast::<String, Name, _, DirectHandle<String>>(lookup_key.name());
    // 3. Let n be ! ToNumber(argument).
    let result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(String::to_number_direct_handle(
        isolate, key,
    ));
    if objects::is_minus_zero(result.deref_object()) {
        // 2. If argument is "-0", return -0𝔽.
        // We are not performing SaveValue check for -0 because it'll be rejected
        // anyway.
        *is_minus_zero.m() = true;
    } else {
        // 4. If SameValue(! ToString(n), argument) is false, return undefined.
        let str_ = Object::to_string_object_direct_handle(isolate, result).to_handle_checked();
        // Avoid treating strings like "2E1" and "20" as the same key.
        if !Object::same_value(
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            TaggedObject::from_tagged_impl(key.deref().base.base),
        ) {
            return false;
        }
    }
    true
}

impl JSArrayBuffer {
    pub unsafe fn setup(
        &self,
        shared: SharedFlag,
        resizable: ResizableFlag,
        mut backing_store: shared_ptr<BackingStore>,
        isolate: Ptr<Isolate>,
        views: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let _backing_store = rt::guard(backing_store.p());
        let finish_setup = move || {
            // Count usage may lead to a blink allocation, through the callback, which
            // may trigger a GC. It is important to delay this, until the array buffer
            // is properly initialized.
            if *shared.to_ref() {
                isolate.count_usage(UseCounterFeature::SharedArrayBufferConstructed);
            }
        };
        self.init_extension();
        self.set_views_or_detach_key(
            cast::<Union3<Smi, Cell, Weak<JSArrayBufferView>>, MaybeObject, _, _>(views),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_bit_field(JSArrayBufferBits::new(0));
        self.set_is_shared(shared);
        self.set_is_resizable_by_js(resizable);
        self.set_is_detachable(!*shared.to_ref());
        self.cpp_heap_wrappable.setup_lazily_initialized();
        for i in 0..ArrayBufferBase::EMBEDDER_FIELD_COUNT {
            self.set_embedder_field_smi(i, Smi::zero());
        }
        if !backing_store.to_bool() {
            // DCHECK(!resizable);
            self.set_backing_store(isolate, empty_backing_store_buffer());
            self.set_byte_length(0);
            self.set_max_byte_length(0);
            finish_setup();
            return;
        }
        // Rest of the code here deals with attaching the BackingStore.
        // DCHECK_EQ(is_shared(), backing_store->is_shared());
        // DCHECK((is_resizable_by_js() == backing_store->is_resizable_by_js()) || (backing_store->is_wasm_memory() &&
        //     is_shared()));
        // DCHECK_IMPLIES(!backing_store->is_wasm_memory() && !backing_store->is_resizable_by_js(),
        //     backing_store->byte_length() == backing_store->max_byte_length());
        let backing_store_buffer = backing_store.buffer_start();
        // Wasm memory always needs a backing store; this is guaranteed by reserving
        // at least one page for the BackingStore (so {is_empty()} is always false).
        // DCHECK_IMPLIES(backing_store->is_wasm_memory(), !backing_store->is_empty());
        // Non-empty backing stores must start at a non-null pointer.
        // DCHECK_IMPLIES(backing_store_buffer == empty_backing_store_buffer(), backing_store->is_empty());
        // Empty backing stores can be backed by an empty buffer pointer or by an
        // externally provided pointer: Either is acceptable. However, the pointer
        // must always point into the sandbox, so nullptr is not acceptable if the
        // sandbox is enabled.
        rt::dcheck!(!true || !backing_store_buffer.is_null());
        self.set_backing_store(isolate, backing_store_buffer);
        // GSABs need to read their byte_length from the BackingStore. Maintain the
        // invariant that their byte_length field is always 0.
        let byte_len: usize = if *self.is_shared().to_ref() && *self.is_resizable_by_js().to_ref() {
            0
        } else {
            backing_store.byte_length(MEMORY_ORDER_RELAXED)
        };
        let _cmp = backing_store.byte_length(MEMORY_ORDER_RELAXED) <= Self::MAX_BYTE_LENGTH;
        rt::check!(_cmp, v8_fatal, c"backing_store->byte_length() <= kMaxByteLength");
        self.set_byte_length(byte_len);
        // For Wasm memories, it is possible for the backing store maximum to be
        // different from the JSArrayBuffer maximum. The maximum pages allowed on a
        // Wasm memory are tracked on the Wasm memory object, and not the
        // JSArrayBuffer associated with it.
        let max_byte_len: usize = if *self.is_resizable_by_js().to_ref() {
            backing_store.max_byte_length()
        } else {
            backing_store.byte_length(MEMORY_ORDER_RELAXED)
        };
        self.set_max_byte_length(max_byte_len);
        if backing_store.is_wasm_memory() {
            self.set_is_detachable(false);
        }
        self.create_extension(isolate, shared_ptr::new_move(backing_store.p()));
        finish_setup();
    }

    pub unsafe fn detach(
        buffer: DirectHandle<Self>,
        force_for_wasm_memory: bool,
        maybe_key: DirectHandle<Object, Handle<Object>>,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let key = buffer.detach_key_with_isolate(isolate);
        let key_mismatch: bool = if !is_undefined_object(key) {
            maybe_key.is_null() || !Object::strict_equals(maybe_key.deref_object(), key)
        } else {
            // Detach key is undefined; allow not passing maybe_key but disallow passing
            // something else than undefined.
            !maybe_key.is_null() && !is_undefined_object(maybe_key.deref_object())
        };
        if key_mismatch {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error(MessageTemplate::ArrayBufferDetachKeyDoesntMatch)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if buffer.is_immutable() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_handle(
                            MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                            isolate
                                .factory()
                                .new_string_from_ascii_checked(c"DetachArrayBuffer".p(), AllocationType::Young),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if buffer.was_detached() {
            return just(true);
        }
        if force_for_wasm_memory {
            // Skip the is_detachable() check.
        } else if !buffer.is_detachable() {
            // Not detachable, do nothing.
            return just(true);
        }
        Self::detach_internal(buffer, force_for_wasm_memory, isolate);
        just(true)
    }

    pub unsafe fn set_detach_key_js_array_buffer(
        array_buffer: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        isolate: Ptr<Isolate>,
    ) {
        if is_undefined_object(key.deref_object()) && !array_buffer.has_detach_key() {
            return;
        }
        let cell = <DirectHandle<Cell>>::from_handle(isolate.factory().new_cell());
        cell.arrow().arrow().arrow().set_value(key.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        array_buffer.set_detach_key(cell.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl JSTypedArray {
    #[inline]
    pub unsafe fn mark_detached(typed_array: DirectHandle<Self>, isolate: Ptr<Isolate>) {
        // DCHECK(!typed_array->is_on_heap());
        let current_map = <DirectHandle<Map>>::with_object(typed_array.map(), isolate);
        rt::local!(update = MapUpdater::construct(isolate, current_map));
        let new_map = update.change_instance_type(InstanceTypeChange::TypedArrayDetaching);
        JSObject::migrate_to_map(isolate, DirectHandle::from_direct_handle_js_typed_array(typed_array), new_map, 0);
        typed_array.write_bounded_size_field(offset_of!(Self, raw_length), 0);
        typed_array.write_bounded_size_field(offset_of!(JSArrayBufferView, raw_byte_length), 0);
        // TODO(olivf, 467645277): Set the buffer to a canonical detached ab value.
    }
}

impl JSArrayBuffer {
    pub unsafe fn try_detach_views(array_buffer: DirectHandle<Self>, isolate: Ptr<Isolate>) -> bool {
        if !V8_FLAGS.track_array_buffer_views.to_value() {
            return false;
        }
        let views = array_buffer.views();
        if views.eq_strong(Self::NO_VIEW.base) {
            return true;
        }
        if views.eq_strong(Self::MANY_VIEWS.base) {
            return false;
        }
        let mut view_heap_object = TaggedHeapObject::new();
        if !views.get_heap_object_if_weak_weak(view_heap_object.p()) {
            return true;
        }
        if is_js_typed_array_heap_object(view_heap_object) {
            let typed_array = <DirectHandle<JSTypedArray>>::with_object(
                cast::<JSTypedArray, HeapObject, _, Tagged<JSTypedArray>>(view_heap_object),
                isolate,
            );
            JSTypedArray::mark_detached(typed_array, isolate);
            array_buffer.set_views(TaggedUnion::from_tagged_smi(Self::NO_VIEW), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return true;
        }
        // No need to track further if we failed to update the view.
        array_buffer.set_views(TaggedUnion::from_tagged_smi(Self::MANY_VIEWS), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        false
    }

    pub unsafe fn detach_internal(
        array_buffer: DirectHandle<Self>,
        force_for_wasm_memory: bool,
        isolate: Ptr<Isolate>,
    ) {
        let disallow_gc = DisallowGarbageCollection::new();
        let extension = array_buffer.extract_extension(isolate, disallow_gc);
        if !extension.is_null() {
            isolate.heap_mut().detach_array_buffer_extension(extension);
            // Prevent concurrent detachment vs background copying if an attacker
            // swapped the extension pointer to a shared buffer's extension.
            sbxcheck!(!*extension.is_shared().to_ref(), c"!extension->is_shared()");
            rt::scoped!(shared_ptr<BackingStore>, backing_store = extension.remove_backing_store());
            check_implies!(
                force_for_wasm_memory,
                backing_store.is_wasm_memory(),
                c"force_for_wasm_memory implies backing_store->is_wasm_memory()"
            );
        }
        array_buffer.set_was_detached(true, RELEASE_STORE);
        if Protectors::is_array_buffer_detaching_intact(isolate) && !Self::try_detach_views(array_buffer, isolate) {
            Protectors::invalidate_array_buffer_detaching(isolate);
        }
        // DCHECK(!array_buffer->is_shared());
        array_buffer.set_backing_store(isolate, empty_backing_store_buffer());
        array_buffer.set_byte_length(0);
        if isolate.array_buffer_detach_callback().is_some() {
            if !CppHeapObjectWrapper::from_js_object(Tagged::from_tagged(array_buffer.deref()))
                .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate), ANY_CPP_HEAP_POINTER)
                .is_null()
            {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::known(isolate.array_buffer_detach_callback())(
                    isolate.raw() as *mut v8_isolate::Isolate,
                    rt::same_bytes(Utils::to_local_unshared(array_buffer)),
                );
            }
        }
    }

    pub unsafe fn make_immutable(&self, isolate: Ptr<Isolate>) {
        if self.is_immutable() {
            return;
        }
        rt::dcheck!(!self.was_detached());
        self.set_is_immutable(ImmutableFlag::new(true));
        {
            rt::scoped!(shared_ptr<BackingStore>, backing_store = self.get_backing_store());
            if backing_store.to_bool() {
                backing_store.set_is_immutable(true);
            }
        }
        if Protectors::is_array_buffer_mutable_intact(isolate) {
            Protectors::invalidate_array_buffer_mutable(isolate);
        }
    }

    pub unsafe fn gsab_byte_length(isolate: Ptr<Isolate>, raw_array_buffer: usize) -> usize {
        // TODO(v8:11111): Cache the last seen length in JSArrayBuffer and use it
        // in bounds checks to minimize the need for calling this function.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let buffer = cast::<Self, Object, _, Tagged<Self>>(TaggedObject::with_usize(raw_array_buffer));
        rt::check!(*buffer.is_resizable_by_js().to_ref(), v8_fatal, c"buffer->is_resizable_by_js()");
        rt::check!(*buffer.is_shared().to_ref(), v8_fatal, c"buffer->is_shared()");
        rt::scoped(buffer.get_backing_store()).0.byte_length(MEMORY_ORDER_SEQ_CST)
    }

    pub unsafe fn get_resizable_backing_store_page_configuration(
        isolate: Ptr<Isolate>,
        byte_length: usize,
        max_byte_length: usize,
        should_throw: ShouldThrow,
        page_size: Ptr<usize>,
        initial_pages: Ptr<usize>,
        max_pages: Ptr<usize>,
    ) -> Maybe<bool> {
        rt::dcheck!(!page_size.is_null());
        rt::dcheck!(!initial_pages.is_null());
        rt::dcheck!(!max_pages.is_null());
        *page_size.m() = allocate_page_size();
        if !round_up_to_page_size(byte_length, *page_size, Self::MAX_BYTE_LENGTH, initial_pages) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return nothing::<bool>();
            }
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_range_error(MessageTemplate::InvalidArrayBufferLength).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if !round_up_to_page_size(max_byte_length, *page_size, Self::MAX_BYTE_LENGTH, max_pages) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return nothing::<bool>();
            }
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_range_error(MessageTemplate::InvalidArrayBufferMaxLength).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        just(true)
    }

    pub unsafe fn get_resizable_backing_store_page_configuration_impl(
        isolate: Ptr<Isolate>,
        byte_length: usize,
        max_byte_length: usize,
        page_size: Ptr<usize>,
        initial_pages: Ptr<usize>,
        max_pages: Ptr<usize>,
    ) -> optional_2<MessageTemplate> {
        rt::dcheck!(!page_size.is_null());
        rt::dcheck!(!initial_pages.is_null());
        rt::dcheck!(!max_pages.is_null());
        *page_size.m() = allocate_page_size();
        if !round_up_to_page_size(byte_length, *page_size, Self::MAX_BYTE_LENGTH, initial_pages) {
            return optional_2::from_value(MessageTemplate::InvalidArrayBufferLength);
        }
        if !round_up_to_page_size(max_byte_length, *page_size, Self::MAX_BYTE_LENGTH, max_pages) {
            return optional_2::from_value(MessageTemplate::InvalidArrayBufferMaxLength);
        }
        optional_2::new()
    }

    pub unsafe fn create_extension(
        &self,
        isolate: Ptr<Isolate>,
        mut backing_store: shared_ptr<BackingStore>,
    ) -> Ptr<ArrayBufferExtension> {
        let _backing_store = rt::guard(backing_store.p());
        // `Heap::in_young_generation` during full GC with sticky markbits is generally
        // inaccurate. However, a full GC will sweep both lists and promote all to
        // old, so it doesn't matter which list initially holds the extension in this
        // case.
        let age: ArrayBufferExtensionAge = if TrustedHeapLayout::in_young_generation(Tagged::from_ptr(self.p()).base) {
            ArrayBufferExtensionAge::Young
        } else {
            ArrayBufferExtensionAge::Old
        };
        let extension = rt::new_at(
            Malloced::operator_new(size_of::<ArrayBufferExtension>()).cast::<ArrayBufferExtension>(),
            ArrayBufferExtension::new(
                isolate.heap_mut(),
                shared_ptr::new_move(backing_store.p()),
                age,
                self.is_shared(),
                self.is_resizable_by_js(),
            ),
        );
        synchronization_point_test_only!(string_view::of(c"JSArrayBuffer::CreateExtension"));
        self.set_extension(isolate, extension);
        isolate.heap_mut().append_array_buffer_extension(extension);
        extension
    }
}

impl JSTypedArray {
    pub unsafe fn get_buffer(&self, isolate: Ptr<Isolate>) -> Handle_2<JSArrayBuffer> {
        let self_ = <DirectHandle<Self>>::with_object(Tagged::from_ptr(self.p()), isolate);
        rt::dcheck!(is_typed_array_or_rab_gsab_typed_array_elements_kind(JSObject::get_elements_kind(&self_)));
        let array_buffer = Handle_2::with_object(
            cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(self_.buffer()),
            isolate,
        );
        if !self.is_on_heap() {
            // Already is off heap, so return the existing buffer.
            return array_buffer;
        }
        // DCHECK(!array_buffer->is_resizable_by_js());
        // The existing array buffer should be empty.
        // DCHECK(array_buffer->is_empty());
        // Allocate a new backing store and attach it to the existing array buffer.
        let byte_length = self_.byte_length();
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate(isolate, byte_length, SharedFlag::new(false), InitializedFlag::new(false)));
        if !backing_store.to_bool() {
            isolate.heap_mut().fatal_process_out_of_memory(c"JSTypedArray::GetBuffer".p());
        }
        // Copy the elements into the backing store of the array buffer.
        if byte_length > 0 {
            rt::memcpy(backing_store.buffer_start(), self_.data_ptr(), byte_length);
        }
        // Since the buffer was never materialized before it can only have this one
        // view.
        // DCHECK_IMPLIES(v8_flags.track_array_buffer_views, array_buffer->views().GetHeapObject() == *self);
        // Attach the backing store to the array buffer.
        array_buffer.setup(
            SharedFlag::new(false),
            ResizableFlag::new(false),
            shared_ptr::from_unique_ptr(backing_store.p()),
            isolate,
            array_buffer.views(),
        );
        // Clear the elements of the typed array.
        self_.set_elements(
            <Tagged<FixedArrayBase>>::from_tagged_byte_array(ReadOnlyRoots::from_isolate(isolate).empty_byte_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self_.set_off_heap_data_ptr(isolate, array_buffer.backing_store(), 0);
        // DCHECK(!self->is_on_heap());
        array_buffer
    }

    /// ES6 9.4.5.3
    /// https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-defineownproperty-p-desc
    pub unsafe fn define_own_property(
        isolate: Ptr<Isolate>,
        o: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        rt::dcheck!(is_name(key.deref_object()) || is_number(key.deref_object()));
        // 1. If Type(P) is String, then
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
        if lookup_key.is_element() || HeapObject::is_smi_object(key.deref_object()) || is_string(key.deref_object()) {
            // 1a. Let numericIndex be ! CanonicalNumericIndexString(P)
            // 1b. If numericIndex is not undefined, then
            let mut is_minus_zero = false;
            // Smi keys are definitely canonical
            if HeapObject::is_smi_object(key.deref_object())
                || canonical_numeric_index_string(isolate, lookup_key, is_minus_zero.p())
            {
                // 1b i. If IsValidIntegerIndex(O, numericIndex) is false, return false.

                // IsValidIntegerIndex:
                let index = lookup_key.index();
                let mut out_of_bounds = false;
                let length = o.get_length_or_out_of_bounds(out_of_bounds.p());
                if o.was_detached() || out_of_bounds || index >= length {
                    return_failure_2!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error(MessageTemplate::InvalidTypedArrayIndex)
                    );
                }
                if cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(o.buffer()).is_immutable() {
                    // 10.4.5.3 [[define_own_property]] ( P, Desc )
                    // step 1.b.ii. If IsImmutableBuffer(O.[[ViewedArrayBuffer]]) is true...
                    // We need to validate that the new descriptor is compatible with the
                    // existing immutable property (which is non-configurable,
                    // non-writable).

                    let mut current_value = Handle::<Object>::new();
                    rt::local!(
                        it = LookupIterator::construct_with_index(
                            isolate,
                            DirectHandle::from_direct_handle_js_typed_array(o),
                            index,
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if !Object::get_property(it, false).to_2(current_value.p()) {
                        rt::dcheck!(isolate.has_exception());
                        return nothing::<bool>();
                    }
                    if PropertyDescriptor::is_accessor_descriptor(desc)
                        || (desc.has_configurable() && desc.configurable())
                        || (desc.has_enumerable() && !desc.enumerable())
                        || (desc.has_writable() && desc.writable())
                        || (desc.has_value()
                            && !Object::same_value(desc.value().deref().base, current_value.deref_object()))
                    {
                        return_failure!(
                            isolate,
                            get_should_throw(isolate, should_throw),
                            new_type_error_with_args_object_direct_handle(MessageTemplate::RedefineDisallowed, key)
                        );
                    }
                    return just(true);
                }
                if !lookup_key.is_element() || is_minus_zero {
                    return_failure_2!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error(MessageTemplate::InvalidTypedArrayIndex)
                    );
                }
                // 1b ii. If Desc has a [[Configurable]] field and if
                //     Desc.[[Configurable]] is false, return false.
                // 1b iii. If Desc has an [[Enumerable]] field and if Desc.[[Enumerable]]
                //     is false, return false.
                // 1b iv. If is_accessor_descriptor(Desc) is true, return false.
                // 1b v. If Desc has a [[Writable]] field and if Desc.[[Writable]] is
                //     false, return false.

                if PropertyDescriptor::is_accessor_descriptor(desc) {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_object_direct_handle(MessageTemplate::RedefineDisallowed, key)
                    );
                }
                if (desc.has_configurable() && !desc.configurable())
                    || (desc.has_enumerable() && !desc.enumerable())
                    || (desc.has_writable() && !desc.writable())
                {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_object_direct_handle(MessageTemplate::RedefineDisallowed, key)
                    );
                }
                // 1b vi. If Desc has a [[Value]] field, perform
                // ? IntegerIndexedElementSet(O, numericIndex, Desc.[[Value]]).
                if desc.has_value() {
                    if !desc.has_configurable() {
                        desc.set_configurable(true);
                    }
                    if !desc.has_enumerable() {
                        desc.set_enumerable(true);
                    }
                    if !desc.has_writable() {
                        desc.set_writable(true);
                    }
                    let value = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(desc.value());
                    rt::local!(
                        it = LookupIterator::construct_with_index(
                            isolate,
                            DirectHandle::from_direct_handle_js_typed_array(o),
                            index,
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        desc.to_attributes(),
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    )
                    .is_empty()
                    {
                        return nothing::<bool>();
                    }
                }
                // 1b vii. Return true.
                return just(true);
            }
        }
        // 4. Return ! OrdinaryDefineOwnProperty(O, P, Desc).
        JSReceiver::ordinary_define_own_property_property_key(
            isolate,
            DirectHandle::from_direct_handle_js_typed_array(o),
            lookup_key,
            desc,
            should_throw,
        )
    }

    pub unsafe fn type_(&self) -> ExternalArrayType {
        Self::type_and_element_size_for(self.map().elements_kind()).first
    }

    pub unsafe fn element_size(&self) -> usize { Self::type_and_element_size_for(self.map().elements_kind()).second }

    pub unsafe fn length_tracking_gsab_backed_typed_array_length(isolate: Ptr<Isolate>, raw_array: usize) -> usize {
        // TODO(v8:11111): Cache the last seen length in JSArrayBuffer and use it
        // in bounds checks to minimize the need for calling this function.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let array = cast::<Self, Object, _, Tagged<Self>>(TaggedObject::with_usize(raw_array));
        check!(array.is_length_tracking(), c"array->is_length_tracking()");
        let buffer = array.buffer();
        rt::check!(*buffer.is_resizable_by_js().to_ref(), v8_fatal, c"buffer->is_resizable_by_js()");
        rt::check!(*buffer.is_shared().to_ref(), v8_fatal, c"buffer->is_shared()");
        let backing_byte_length = rt::scoped(buffer.get_backing_store()).0.byte_length(MEMORY_ORDER_SEQ_CST);
        check_ge!(backing_byte_length, array.byte_offset(), c"backing_byte_length >= array->byte_offset()");
        let element_byte_size = elements_kind_to_byte_size(array.get_elements_kind());
        rt::div(backing_byte_length.wrapping_sub(array.byte_offset()), element_byte_size as usize)
    }

    /// Only valid to call when is_variable_length() is true.
    pub unsafe fn get_variable_byte_length_or_out_of_bounds(&self, out_of_bounds: Ptr<bool>) -> usize {
        rt::dcheck!(!JSArrayBufferView::was_detached(self));
        let own_byte_offset = self.byte_offset();
        if self.is_length_tracking() {
            let own_element_size = self.element_size();
            if self.is_backed_by_rab() {
                let buffer_byte_length = self.buffer().byte_length();
                if own_byte_offset > buffer_byte_length {
                    *out_of_bounds.m() = true;
                    return 0;
                }
                // Round down to the nearest multiple of element size.
                return round_down_usize(buffer_byte_length.wrapping_sub(own_byte_offset), own_element_size as isize);
            }
            // GSAB-backed TypedArrays can't be out of bounds.
            let buffer_byte_length = rt::scoped(self.buffer().get_backing_store()).0.byte_length(MEMORY_ORDER_SEQ_CST);
            sbxcheck!(own_byte_offset <= buffer_byte_length, c"own_byte_offset <= buffer_byte_length");
            // Round down to the nearest multiple of element size.
            return round_down_usize(buffer_byte_length.wrapping_sub(own_byte_offset), own_element_size as isize);
        }
        rt::dcheck!(JSArrayBufferView::is_backed_by_rab(self));
        let own_byte_length = self.byte_length();
        let buffer_byte_length = self.buffer().byte_length();
        if own_byte_length > buffer_byte_length || own_byte_offset > buffer_byte_length.wrapping_sub(own_byte_length) {
            *out_of_bounds.m() = true;
            return 0;
        }
        own_byte_length
    }

    pub unsafe fn get_variable_length_or_out_of_bounds(&self, out_of_bounds: Ptr<bool>) -> usize {
        rt::div(self.get_variable_byte_length_or_out_of_bounds(out_of_bounds), self.element_size())
    }
}
