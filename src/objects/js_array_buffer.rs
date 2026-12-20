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
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_typed_array::TypedArray;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicGcState, AtomicJSArrayBufferBits, AtomicJSArrayBufferViewBits, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::api::api::Utils;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BitField,
};
use crate::src::base::logging::{check, check_ge_2, check_implies, cmp_le_impl_usize, unreachable, v8_fatal};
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
use crate::src::copies::base::logging::{
    cmp_eq_impl_array_buffer_extension_age, cmp_eq_impl_gc_state, cmp_ne_impl_gc_state,
};
use crate::src::copies::include::v8_maybe::nothing_bool;
use crate::src::execution::isolate::{Isolate, return_failure};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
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
use crate::src::objects::union::{JSAny, MaybeObject, Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ManagedResource};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::empty_backing_store_buffer;
use crate::src::utils::allocation::{Malloced, allocate_page_size};
use crate::src::utils::utils::round_up_to_page_size;
use rt::offset_of;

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

/// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferBits {
    pub base: BitFieldGroup<JSArrayBufferBits, u32>,
}

impl JSArrayBufferBits {
    #[inline]
    pub unsafe fn was_detached(self) -> bool {
        self.base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_was_detached(self, value: bool) -> Self {
        self.base.with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_shared(self) -> SharedFlag {
        self.base.get::<SharedFlag, 3, 1, { <BitField<SharedFlag, 3, 1>>::MASK_SHARED_FLAG }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_shared(self, value: SharedFlag) -> Self {
        self.base.with::<SharedFlag, 3, 1, { <BitField<SharedFlag, 3, 1>>::MASK_SHARED_FLAG }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_resizable_by_js(self) -> ResizableFlag {
        self.base.get::<ResizableFlag, 4, 1, { <BitField<ResizableFlag, 4, 1>>::MASK_RESIZABLE_FLAG }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_resizable_by_js(self, value: ResizableFlag) -> Self {
        self.base.with::<ResizableFlag, 4, 1, { <BitField<ResizableFlag, 4, 1>>::MASK_RESIZABLE_FLAG }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_immutable(self) -> ImmutableFlag {
        self.base.get::<ImmutableFlag, 5, 1, { <BitField<ImmutableFlag, 5, 1>>::MASK_IMMUTABLE_FLAG }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_immutable(self, value: ImmutableFlag) -> Self {
        self.base.with::<ImmutableFlag, 5, 1, { <BitField<ImmutableFlag, 5, 1>>::MASK_IMMUTABLE_FLAG }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value)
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
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl JSArrayBuffer {
    pub const NO_VIEW: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    pub const MANY_VIEWS: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 2 } };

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
    pub heap: *mut Heap,
    pub backing_store: shared_ptr<BackingStore>,
    pub next: *mut ArrayBufferExtension,
    pub accounting_state: atomic<usize, AtomicBaseTrue<usize>>,
    pub young_gc_state: AtomicGcState,
    /// Trusted copies of the in-sandbox JSArrayBuffer flags. We verify that the
    /// in-sandbox flags match these trusted copies during critical operations.
    pub is_shared: SharedFlag,
    pub is_resizable_by_js: ResizableFlag,
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<BackingStore>>::destroy(&raw mut (*this).backing_store); }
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
        heap: *mut Heap,
        mut backing_store: shared_ptr<BackingStore>,
        age: ArrayBufferExtensionAge,
        is_shared: SharedFlag,
        is_resizable_by_js: ResizableFlag,
    ) -> Self {
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut this = Self {
            base: ManagedResource::new(),
            heap,
            backing_store: <shared_ptr<BackingStore>>::new_move(&raw mut backing_store),
            next: std::ptr::null_mut::<Self>(),
            accounting_state: rt::room!(atomic<usize, AtomicBaseTrue<usize>>),
            young_gc_state: rt::room!(AtomicGcState),
            is_shared: rt::room!(SharedFlag),
            is_resizable_by_js: rt::room!(ResizableFlag),
        };
        this.accounting_state = atomic::<usize, AtomicBaseTrue<usize>>::from_d(
            BitField::<usize, 2, 62, usize>::encode(BackingStore::per_isolate_accounting_length(
                this.backing_store.arrow(),
            )) | BitField::<u8, 0, 1, usize>::encode::<{ BitField::<u8, 0, 1, usize>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                age as u8,
            ),
        );
        this.young_gc_state = AtomicGcState::from_d(GcState::Dead);
        this.is_shared = is_shared;
        this.is_resizable_by_js = is_resizable_by_js;
        this
    }

    #[inline]
    pub unsafe fn unmark(this: *mut Self) {
        AtomicBaseTrue::<usize>::fetch_and(
            &raw mut (*this).accounting_state.base,
            !BitField::<bool, 1, 1, usize>::MASK_BOOL,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn is_marked(this: *const Self) -> bool {
        AccountingState {
            value: __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).accounting_state.base.base,
                MEMORY_ORDER_RELAXED,
            ),
        }
        .is_marked()
    }

    #[inline]
    pub unsafe fn young_unmark(this: *mut Self) {
        Self::set_young_gc_state(this, GcState::Dead);
        Self::unmark(this);
    }

    #[inline]
    pub unsafe fn is_young_marked(this: *const Self) -> bool { !matches!(Self::young_gc_state(this), GcState::Dead) }

    #[inline]
    pub unsafe fn is_young_promoted(this: *const Self) -> bool {
        matches!(Self::young_gc_state(this), GcState::Promoted)
    }

    #[inline]
    pub unsafe fn backing_store(this: *mut Self) -> shared_ptr<BackingStore> {
        <shared_ptr<BackingStore>>::new_copy((*this).backing_store)
    }

    #[inline]
    pub unsafe fn remove_backing_store(this: *mut Self) -> shared_ptr<BackingStore> {
        <shared_ptr<BackingStore>>::new_move(&raw mut (*this).backing_store)
    }

    #[inline]
    pub unsafe fn accounting_length(this: *const Self) -> usize {
        AccountingState {
            value: __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).accounting_state.base.base,
                MEMORY_ORDER_RELAXED,
            ),
        }
        .accounting_length()
    }

    /// Applies `delta` to `accounting_length` and returns the AccountingState
    /// before the update.
    #[inline]
    pub unsafe fn update_accounting_length(this: *mut Self, delta: isize) -> AccountingState {
        if delta >= 0 {
            return AccountingState {
                value: AtomicBaseTrue::<usize>::fetch_add(
                    &raw mut (*this).accounting_state.base,
                    BitField::<usize, 2, 62, usize>::encode(delta as usize),
                    MEMORY_ORDER_RELAXED,
                ),
            };
        }
        AccountingState {
            value: AtomicBaseTrue::<usize>::fetch_sub(
                &raw mut (*this).accounting_state.base,
                BitField::<usize, 2, 62, usize>::encode(delta.wrapping_neg() as usize),
                MEMORY_ORDER_RELAXED,
            ),
        }
    }

    /// Clears `accounting_length` and returns the AccountingState before the
    /// update.
    #[inline]
    pub unsafe fn clear_accounting_length(this: *mut Self) -> AccountingState {
        AccountingState {
            value: AtomicBaseTrue::<usize>::fetch_and(
                &raw mut (*this).accounting_state.base,
                BitField::<u8, 0, 1, usize>::MASK_U8 | BitField::<bool, 1, 1, usize>::MASK_BOOL,
                MEMORY_ORDER_RELAXED,
            ),
        }
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, extension: *mut Self) { (*this).next = extension; }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> SharedFlag { (*this).is_shared }

    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> ResizableFlag { (*this).is_resizable_by_js }

    #[inline]
    pub unsafe fn set_is_resizable_by_js(this: *mut Self, value: ResizableFlag) { (*this).is_resizable_by_js = value; }

    #[inline]
    pub unsafe fn age(this: *const Self) -> ArrayBufferExtensionAge {
        AccountingState {
            value: __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).accounting_state.base.base,
                MEMORY_ORDER_RELAXED,
            ),
        }
        .age()
    }

    /// Updates `age` and returns the AccountingState before the update.
    #[inline]
    pub unsafe fn set_old(this: *mut Self) -> AccountingState {
        AccountingState {
            value: AtomicBaseTrue::<usize>::fetch_or(
                &raw mut (*this).accounting_state.base,
                BitField::<u8, 0, 1, usize>::MASK_U8,
                MEMORY_ORDER_RELAXED,
            ),
        }
    }

    #[inline]
    pub unsafe fn set_young(this: *mut Self) -> AccountingState {
        AccountingState {
            value: AtomicBaseTrue::<usize>::fetch_and(
                &raw mut (*this).accounting_state.base,
                !BitField::<u8, 0, 1, usize>::MASK_U8,
                MEMORY_ORDER_RELAXED,
            ),
        }
    }

    #[inline]
    pub unsafe fn young_gc_state(this: *const Self) -> GcState {
        __atomic_base::<GcState, __cxx_atomic_base_impl<GcState>>::load(
            &raw const (*this).young_gc_state.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_young_gc_state(this: *mut Self, value: GcState) -> GcState {
        __atomic_base::<GcState, __cxx_atomic_base_impl<GcState>>::exchange(
            &raw mut (*this).young_gc_state.base,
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

/// Bit positions for [bit_field].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferViewBits {
    pub base: BitFieldGroup<JSArrayBufferViewBits, u32>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSArrayBufferViewFlag {
    None = 0,
    IsLengthTracking,
    IsBackedByRab,
}

impl JSArrayBufferViewBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8JSTypedArray {
    pub base: JSTypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewOrRabGsabDataView {
    pub base: JSArrayBufferView,
    pub data_pointer: UnalignedValueMember<usize, 8>,
}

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

impl JSArrayBuffer {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    //
    // JSArrayBuffer.

    #[inline]
    pub unsafe fn views_or_detach_key(this: *const Self) -> TaggedUnionCell { (*this).views_or_detach_key.load_4() }

    #[inline]
    pub unsafe fn set_views_or_detach_key(this: *mut Self, value: TaggedUnionCell, mode: WriteBarrierMode) {
        TaggedMemberCell::store_heap_object_ptr_3(
            &raw mut (*this).views_or_detach_key,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// [byte_length]: length in bytes
    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize {
        // Use get_byte_length() for growable SharedArrayBuffers.
        Self::byte_length_unchecked(this)
    }

    #[inline]
    pub unsafe fn byte_length_unchecked(this: *const Self) -> usize {
        HeapObject::read_bounded_size_field(&raw const (*this).base.base.base.base, offset_of!(Self, raw_byte_length))
    }

    #[inline]
    pub unsafe fn set_byte_length(this: *mut Self, value: usize) {
        HeapObject::write_bounded_size_field(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_byte_length),
            value,
        );
    }

    /// [max_byte_length]: maximum length in bytes
    #[inline]
    pub unsafe fn max_byte_length(this: *const Self) -> usize {
        HeapObject::read_bounded_size_field(
            &raw const (*this).base.base.base.base,
            offset_of!(Self, raw_max_byte_length),
        )
    }

    #[inline]
    pub unsafe fn set_max_byte_length(this: *mut Self, value: usize) {
        HeapObject::write_bounded_size_field(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_max_byte_length),
            value,
        );
    }

    /// [backing_store]: backing memory for this array
    /// It should not be assumed that this will be nullptr for empty ArrayBuffers.
    #[inline]
    pub unsafe fn backing_store(this: *const Self) -> *mut rt::c_void {
        Self::backing_store_with_cage_base(
            this,
            get_ptr_compr_cage_base_with_object(TaggedHeapObject::from_heap_object(
                &raw const (*this).base.base.base.base,
            )),
        )
    }

    #[inline]
    pub unsafe fn backing_store_with_cage_base(this: *const Self, cage_base: PtrComprCageBase) -> *mut rt::c_void {
        let value = HeapObject::read_sandboxed_pointer_field(
            &raw const (*this).base.base.base.base,
            offset_of!(Self, backing_store),
            cage_base,
        );
        value as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn set_backing_store(this: *mut Self, isolate: *mut Isolate, value: *mut rt::c_void) {
        let addr = value as usize;
        HeapObject::write_sandboxed_pointer_field(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, backing_store),
            isolate,
            addr,
        );
    }

    /// Get a reference to backing store of this array buffer, if there is a
    /// backing store. Returns nullptr if there is no backing store (e.g. detached
    /// or a zero-length array buffer).
    #[inline]
    pub unsafe fn get_backing_store(this: *const Self) -> shared_ptr<BackingStore> {
        let ext = Self::extension(this);
        if ext.is_null() {
            <shared_ptr<BackingStore>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            ArrayBufferExtension::backing_store(ext)
        }
    }

    #[inline]
    pub unsafe fn get_byte_length(this: *const Self) -> usize {
        let is_shared_ = Self::is_shared(this);
        let is_resizable = Self::is_resizable_by_js(this);
        let ext = Self::extension(this);
        if *SharedFlag::to_bool(&raw const is_shared_) && *ResizableFlag::to_bool(&raw const is_resizable) {
            // Invariant: byte_length for GSAB is 0 (it needs to be read from the
            // BackingStore). Don't use the byte_length getter, which DCHECKs that it's
            // not used on growable SharedArrayBuffers.
            // The extension might be null if the byte length is read after allocation
            // but before the backing store is attached (e.g., during memory
            // measurement).
            if ext.is_null() {
                return 0;
            }
            sbxcheck!(
                *SharedFlag::to_bool(&ArrayBufferExtension::is_shared(ext))
                    && *ResizableFlag::to_bool(&ArrayBufferExtension::is_resizable_by_js(ext)),
                c"ext->is_shared() && ext->is_resizable_by_js()"
            );
            return BackingStore::byte_length(
                rt::scoped(ArrayBufferExtension::backing_store(ext)).0.arrow(),
                MEMORY_ORDER_SEQ_CST,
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
        AsAtomic32::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::extension_handle_location(this),
            NULL_EXTERNAL_POINTER_HANDLE,
        );
    }

    /// [extension]: extension object used for GC
    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut ArrayBufferExtension {
        HeapObject::read_external_pointer_field_2::<97>(
            &raw const (*this).base.base.base.base,
            offset_of!(Self, extension),
            IsolateForSandbox::new::<Isolate>(Isolate::Current()),
        ) as *mut ArrayBufferExtension
    }

    #[inline]
    pub unsafe fn set_extension(this: *mut Self, isolate: *mut Isolate, extension: *mut ArrayBufferExtension) {
        HeapObject::init_external_pointer_field::<{ ARRAY_BUFFER_EXTENSION_TAG }>(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, extension),
            IsolateForSandbox::new::<Isolate>(isolate),
            extension as usize,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WriteBarrier::for_array_buffer_extension(isolate, <Tagged<Self>>::from_ptr(this), extension);
    }

    /// Returns the current extension and resets it to nullptr. Expects a witness
    /// DisallowGarbageCollection to make sure the returned extension isn't freed
    /// while a pointer to it is held on stack.
    #[inline]
    pub unsafe fn extract_extension(
        this: *mut Self,
        isolate: *mut Isolate,
        disallow_gc: DisallowGarbageCollection,
    ) -> *mut ArrayBufferExtension {
        let handle = AsAtomic32::relaxed_load_u32(Self::extension_handle_location(this));
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return std::ptr::null_mut::<ArrayBufferExtension>();
        }
        ExternalPointerTable::exchange(
            Isolate::external_pointer_table(isolate),
            handle,
            NULL_ADDRESS,
            ARRAY_BUFFER_EXTENSION_TAG,
        ) as *mut ArrayBufferExtension
    }

    /// When pointer compression is enabled, the pointer to the extension is
    /// stored in the external pointer table and the object itself only contains a
    /// 32-bit external pointer handles. This simplifies alignment requirements
    /// and is also necessary for the sandbox.
    #[inline]
    pub unsafe fn extension_handle_location(this: *const Self) -> *mut u32 {
        ExternalPointerMember::storage_address(&raw const (*this).extension) as *mut u32
    }

    #[inline]
    pub unsafe fn views(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if Self::has_detach_key(this) {
            return TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(Self::MANY_VIEWS);
        }
        let res = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<Union3<Smi, Cell, Weak<JSArrayBufferView>>>(Self::views_or_detach_key(this));
        res
    }

    #[inline]
    pub unsafe fn set_views(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        Self::set_views_or_detach_key(
            this,
            cast::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnionCell,
                Union3<Smi, Cell, Weak<JSArrayBufferView>>,
                MaybeObject,
            >(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn detach_key(this: *const Self) -> Tagged<Cell> {
        cast::<TaggedHeapObject, Tagged<Cell>, Cell, HeapObject>(
            Self::views_or_detach_key(this).base.get_heap_object_assume_strong(),
        )
    }

    #[inline]
    pub unsafe fn set_detach_key(this: *mut Self, value: Tagged<Cell>, mode: WriteBarrierMode) {
        Self::set_views_or_detach_key(this, TaggedUnionCell::from_tagged::<Cell>(value), mode);
    }

    #[inline]
    pub unsafe fn has_detach_key(this: *const Self) -> bool {
        let value = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<Union3<Smi, Cell, Weak<JSArrayBufferView>>>(Self::views_or_detach_key(this));
        value.base.is_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>()
            && is_cell_heap_object(value.base.get_heap_object_assume_strong())
    }

    #[inline]
    pub unsafe fn detach_key_with_isolate(this: *mut Self, isolate: *mut Isolate) -> TaggedObject {
        if !Self::has_detach_key(this) {
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        Cell::value(Self::detach_key(this).arrow())
    }

    #[inline]
    pub unsafe fn attach_view(this: *mut Self, new_view: Tagged<JSArrayBufferView>) {
        if !V8_FLAGS.track_array_buffer_views.to_bool() {
            return;
        }
        if *SharedFlag::to_bool(&Self::is_shared(this)) || Self::has_detach_key(this) {
            return;
        }
        let current_views = Self::views(this);
        if current_views.base.eq_strong(Self::MANY_VIEWS.base) {
            return;
        }
        if current_views.base.is_cleared_weak() || current_views.base.eq_strong(Self::NO_VIEW.base) {
            Self::set_views(this, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<JSArrayBufferView>(make_weak::<JSArrayBufferView>(new_view)), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return;
        }
        Self::set_views(
            this,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Self::MANY_VIEWS,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, bits: JSArrayBufferBits) {
        __atomic_base::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::store(
            &raw mut (*this).bit_field.base,
            bits,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> JSArrayBufferBits {
        __atomic_base::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::load(
            &raw const (*this).bit_field.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// [is_detachable]: false => this buffer cannot be detached.
    #[inline]
    pub unsafe fn is_detachable(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_detachable(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value),
        );
    }

    /// [was_detached]: true => the buffer was previously detached.
    #[inline]
    pub unsafe fn was_detached(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    /// [is_shared]: true if this is a SharedArrayBuffer or a
    /// GrowableSharedArrayBuffer.
    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> SharedFlag { Self::bit_field(this).is_shared() }

    #[inline]
    pub unsafe fn set_is_shared(this: *mut Self, value: SharedFlag) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_shared(value));
    }

    /// [is_resizable_by_js]: true if this is a ResizableArrayBuffer or a
    /// GrowableSharedArrayBuffer.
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

    /// [is_immutable]: true if this is an ImmutableArrayBuffer.
    #[inline]
    pub unsafe fn is_immutable(this: *const Self) -> bool {
        *ImmutableFlag::value_move(&mut Self::bit_field(this).is_immutable())
    }

    #[inline]
    pub unsafe fn set_is_immutable(this: *mut Self, value: ImmutableFlag) {
        Self::set_bit_field(this, Self::bit_field(this).with_is_immutable(value));
    }

    #[inline]
    pub unsafe fn was_detached_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> bool {
        __atomic_base::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::load(
            &raw const (*this).bit_field.base,
            MEMORY_ORDER_ACQUIRE,
        )
        .was_detached()
    }

    #[inline]
    pub unsafe fn set_was_detached(this: *mut Self, value: bool, p2: ReleaseStoreTag) {
        __atomic_base::<JSArrayBufferBits, __cxx_atomic_base_impl<JSArrayBufferBits>>::store(
            &raw mut (*this).bit_field.base,
            Self::bit_field(this).with_was_detached(value),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// An ArrayBuffer is empty if its BackingStore is empty or if there is none.
    /// An empty ArrayBuffer will have a byte_length of zero but not necessarily a
    /// nullptr backing_store. An ArrayBuffer with a byte_length of zero may not
    /// necessarily be empty though, as it may be a GrowableSharedArrayBuffer.
    /// An ArrayBuffer with a size greater than zero is never empty.
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        rt::scoped!(shared_ptr<BackingStore>, backing_store = Self::get_backing_store(this));
        let is_empty = !backing_store.to_bool() || BackingStore::is_empty(backing_store.arrow());
        is_empty
    }
}

impl JSArrayBufferView {
    //
    // JSArrayBufferView.

    /// [buffer]: the underlying ArrayBuffer.
    #[inline]
    pub unsafe fn buffer(this: *const Self) -> Tagged<JSArrayBuffer> { (*this).buffer.load() }

    #[inline]
    pub unsafe fn set_buffer(this: *mut Self, value: Tagged<JSArrayBuffer>, mode: WriteBarrierMode) {
        <TaggedMember<JSArrayBuffer>>::store(
            &raw mut (*this).buffer,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> JSArrayBufferViewBits {
        __atomic_base::<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>::load(
            &raw const (*this).bit_field.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: JSArrayBufferViewBits) {
        __atomic_base::<JSArrayBufferViewBits, __cxx_atomic_base_impl<JSArrayBufferViewBits>>::store(
            &raw mut (*this).bit_field.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// [byte_offset]: offset of typed array in bytes.
    #[inline]
    pub unsafe fn byte_offset(this: *const Self) -> usize {
        HeapObject::read_bounded_size_field(&raw const (*this).base.base.base.base, offset_of!(Self, raw_byte_offset))
    }

    #[inline]
    pub unsafe fn set_byte_offset(this: *mut Self, value: usize) {
        HeapObject::write_bounded_size_field(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_byte_offset),
            value,
        );
    }

    /// [byte_length]: length of typed array in bytes.
    /// Only use for fixed-size arrays (`!is_variable_length()`). Otherwise use
    /// `JSTypedArray::get_byte_length()`.
    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize {
        HeapObject::read_bounded_size_field(&raw const (*this).base.base.base.base, offset_of!(Self, raw_byte_length))
    }

    #[inline]
    pub unsafe fn set_byte_length(this: *mut Self, value: usize) {
        HeapObject::write_bounded_size_field(
            &raw mut (*this).base.base.base.base,
            offset_of!(Self, raw_byte_length),
            value,
        );
    }

    #[inline]
    pub unsafe fn was_detached(this: *const Self) -> bool { JSArrayBuffer::was_detached(Self::buffer(this).arrow()) }

    #[inline]
    pub unsafe fn is_detached_or_out_of_bounds(this: *const Self) -> bool {
        let backing_buffer = Self::buffer(this);
        if JSArrayBuffer::was_detached(backing_buffer.arrow()) {
            return true;
        }
        if !Self::is_backed_by_rab(this) {
            // TypedArrays backed by GSABs or regular AB/SABs are never out of bounds.
            // This shortcut is load-bearing; this enables determining
            // is_detached_or_out_of_bounds without consulting the BackingStore.
            return false;
        }
        let buffer_byte_length = BackingStore::byte_length(
            rt::scoped(JSArrayBuffer::get_backing_store(backing_buffer.arrow())).0.arrow(),
            MEMORY_ORDER_RELAXED,
        );
        // Length-tracking ArrayBufferViews have byte_length() == 0, so this math
        // works.
        Self::byte_offset(this).wrapping_add(Self::byte_length(this)) > buffer_byte_length
    }

    #[inline]
    pub unsafe fn is_length_tracking(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_length_tracking(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_backed_by_rab(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_backed_by_rab(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_variable_length(this: *const Self) -> bool {
        Self::is_length_tracking(this) || Self::is_backed_by_rab(this)
    }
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
    pub unsafe fn base_pointer(this: *const Self) -> TaggedUnion<Union<Smi, ByteArray>, TaggedObject> {
        (*this).base_pointer.load_3()
    }

    #[inline]
    pub unsafe fn base_pointer_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union<Smi, ByteArray>, TaggedObject> {
        <TaggedMember<Union<Smi, ByteArray>>>::acquire_load::<TaggedUnion<Union<Smi, ByteArray>, TaggedObject>>(
            &raw const (*this).base_pointer,
        )
    }

    #[inline]
    pub unsafe fn set_base_pointer(
        this: *mut Self,
        value: TaggedUnion<Union<Smi, ByteArray>, TaggedObject>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Smi, ByteArray>>>::release_store::<TaggedUnion<Union<Smi, ByteArray>, TaggedObject>>(
            &raw mut (*this).base_pointer,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn external_pointer(this: *const Self) -> usize {
        Self::external_pointer_with_cage_base(
            this,
            get_ptr_compr_cage_base_with_object(TaggedHeapObject::from_heap_object(
                &raw const (*this).base.base.base.base.base,
            )),
        )
    }

    #[inline]
    pub unsafe fn external_pointer_with_cage_base(this: *const Self, cage_base: PtrComprCageBase) -> usize {
        HeapObject::read_sandboxed_pointer_field(
            &raw const (*this).base.base.base.base.base,
            offset_of!(Self, external_pointer),
            cage_base,
        )
    }

    #[inline]
    pub unsafe fn set_external_pointer(this: *mut Self, isolate: *mut Isolate, value: usize) {
        HeapObject::write_sandboxed_pointer_field(
            &raw mut (*this).base.base.base.base.base,
            offset_of!(Self, external_pointer),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn get_length_or_out_of_bounds(this: *const Self, out_of_bounds: *mut bool) -> usize {
        if JSArrayBufferView::was_detached(this as *const JSArrayBufferView) {
            return 0;
        }
        if JSArrayBufferView::is_variable_length(this as *const JSArrayBufferView) {
            return Self::get_variable_length_or_out_of_bounds(this, out_of_bounds);
        }
        rt::div(JSArrayBufferView::byte_length(this as *const JSArrayBufferView), Self::element_size(this))
    }

    #[inline]
    pub unsafe fn get_length(this: *const Self) -> usize {
        let mut out_of_bounds = false;
        Self::get_length_or_out_of_bounds(this, &raw mut out_of_bounds)
    }

    #[inline]
    pub unsafe fn get_byte_length(this: *const Self) -> usize {
        if JSArrayBufferView::was_detached(this as *const JSArrayBufferView) {
            return 0;
        }
        if JSArrayBufferView::is_variable_length(this as *const JSArrayBufferView) {
            let mut out_of_bounds = false;
            return Self::get_variable_byte_length_or_out_of_bounds(this, &raw mut out_of_bounds);
        }
        JSArrayBufferView::byte_length(this as *const JSArrayBufferView)
    }

    #[inline]
    pub unsafe fn is_out_of_bounds(this: *const Self) -> bool {
        let mut out_of_bounds = false;
        Self::get_length_or_out_of_bounds(this, &raw mut out_of_bounds);
        out_of_bounds
    }

    #[inline]
    pub unsafe fn for_fixed_typed_array(
        array_type: ExternalArrayType,
        element_size: *mut usize,
        element_kind: *mut ElementsKind,
    ) {
        match array_type {
            EXTERNAL_UINT8_ARRAY => {
                *element_size = size_of::<u8>();
                *element_kind = ElementsKind::UINT8_ELEMENTS;
                return;
            }
            EXTERNAL_INT8_ARRAY => {
                *element_size = size_of::<i8>();
                *element_kind = ElementsKind::INT8_ELEMENTS;
                return;
            }
            EXTERNAL_UINT16_ARRAY => {
                *element_size = size_of::<u16>();
                *element_kind = ElementsKind::UINT16_ELEMENTS;
                return;
            }
            EXTERNAL_INT16_ARRAY => {
                *element_size = size_of::<i16>();
                *element_kind = ElementsKind::INT16_ELEMENTS;
                return;
            }
            EXTERNAL_UINT32_ARRAY => {
                *element_size = size_of::<u32>();
                *element_kind = ElementsKind::UINT32_ELEMENTS;
                return;
            }
            EXTERNAL_INT32_ARRAY => {
                *element_size = size_of::<i32>();
                *element_kind = ElementsKind::INT32_ELEMENTS;
                return;
            }
            EXTERNAL_BIG_UINT64_ARRAY => {
                *element_size = size_of::<usize>();
                *element_kind = ElementsKind::BIGUINT64_ELEMENTS;
                return;
            }
            EXTERNAL_BIGINT64_ARRAY => {
                *element_size = size_of::<isize>();
                *element_kind = ElementsKind::BIGINT64_ELEMENTS;
                return;
            }
            EXTERNAL_UINT8_CLAMPED_ARRAY => {
                *element_size = size_of::<u8>();
                *element_kind = ElementsKind::UINT8_CLAMPED_ELEMENTS;
                return;
            }
            EXTERNAL_FLOAT32_ARRAY => {
                *element_size = size_of::<f32>();
                *element_kind = ElementsKind::FLOAT32_ELEMENTS;
                return;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                *element_size = size_of::<f64>();
                *element_kind = ElementsKind::FLOAT64_ELEMENTS;
                return;
            }
            EXTERNAL_FLOAT16_ARRAY => {
                *element_size = size_of::<u16>();
                *element_kind = ElementsKind::FLOAT16_ELEMENTS;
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
    pub unsafe fn init_on_heap_data_ptr_after_deserialization(this: *mut Self, isolate: *mut Isolate) {
        let offset = (ByteArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as usize)
            .wrapping_add(JSArrayBufferView::byte_offset(this as *const JSArrayBufferView));
        Self::set_external_pointer(
            this,
            isolate,
            offset.wrapping_add(Self::external_pointer_compensation_for_on_heap_array(PtrComprCageBase::from_isolate(
                isolate,
            ))),
        );
    }

    /// Use with care: returns raw pointer into heap.
    #[inline]
    pub unsafe fn data_ptr(this: *mut Self) -> *mut rt::c_void {
        // Zero-extend Tagged_t to Address according to current compression scheme
        // so that the addition with |external_pointer| (which already contains
        // compensated offset value) will decompress the tagged value.
        // See JSTypedArray::external_pointer_compensation_for_on_heap_array() for details.
        Self::external_pointer(this).wrapping_add(Self::base_pointer(this).base.base.ptr() as u32 as usize)
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn set_off_heap_data_ptr(this: *mut Self, isolate: *mut Isolate, base: *mut rt::c_void, offset: usize) {
        let address = (base as usize).wrapping_add(offset);
        Self::set_external_pointer(this, isolate, address);
        // This is the only spot in which the `base_pointer` field can be mutated
        // after object initialization. Note this can happen at most once, when
        // `JSTypedArray::get_buffer` transitions from an on- to off-heap
        // representation.
        // To play well with Turbofan concurrency requirements, `base_pointer` is set
        // with a release store, after external_pointer has been set.
        Self::set_base_pointer(
            this,
            TaggedUnion::<Union<Smi, ByteArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Whether the buffer's backing store is on-heap or off-heap.
    #[inline]
    pub unsafe fn is_on_heap(this: *const Self) -> bool {
        // Keep synced with `is_on_heap(AcquireLoadTag)`.
        Self::base_pointer(this).base.base.ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn is_on_heap_with_tag(this: *const Self, tag: AcquireLoadTag) -> bool {
        // Keep synced with `is_on_heap()`.
        // Note: For Turbofan concurrency requirements, it's important that this
        // function reads only `base_pointer`.
        Self::base_pointer_with_acquire_load_tag(this, tag).base.base.ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn validate(
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> MaybeDirectHandle<Self> {
        if !is_js_typed_array(receiver.deref_object()) {
            let message = MessageTemplate::NotTypedArray;
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), message).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // All errors throw the same message. In theory we could be more specific
        // here. However, many of the fast-paths do not distinguish and we'd rather be
        // consistent.
        let message: MessageTemplate = if matches!(access_mode, TypedArrayAccessMode::Write) {
            MessageTemplate::TypedArrayValidateWriteErrorOperation
        } else {
            MessageTemplate::TypedArrayValidateErrorOperation
        };
        let array = cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(receiver);
        if JSArrayBufferView::was_detached(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
            let operation = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                method_name,
                AllocationType::Young,
            ));
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        message,
                        operation,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if matches!(access_mode, TypedArrayAccessMode::Write)
            && JSArrayBuffer::is_immutable(
                cast::<Tagged<JSArrayBuffer>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSArrayBuffer>(
                    JSArrayBufferView::buffer(array.arrow().arrow().arrow() as *const JSArrayBufferView),
                )
                .arrow(),
            )
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        message,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            method_name,
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if JSArrayBufferView::is_variable_length(array.arrow().arrow().arrow() as *const JSArrayBufferView)
            && Self::is_out_of_bounds(array.arrow().arrow().arrow())
        {
            let operation = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                method_name,
                AllocationType::Young,
            ));
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        message,
                        operation,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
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
    pub unsafe fn data_pointer(this: *const Self) -> *mut rt::c_void {
        Self::data_pointer_with_cage_base(
            this,
            get_ptr_compr_cage_base_with_object(TaggedHeapObject::from_heap_object(
                &raw const (*this).base.base.base.base.base,
            )),
        )
    }

    #[inline]
    pub unsafe fn data_pointer_with_cage_base(this: *const Self, cage_base: PtrComprCageBase) -> *mut rt::c_void {
        let value = HeapObject::read_sandboxed_pointer_field(
            &raw const (*this).base.base.base.base.base,
            offset_of!(Self, data_pointer),
            cage_base,
        );
        value as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn set_data_pointer(this: *mut Self, isolate: *mut Isolate, ptr: *mut rt::c_void) {
        let value = ptr as usize;
        HeapObject::write_sandboxed_pointer_field(
            &raw mut (*this).base.base.base.base.base,
            offset_of!(Self, data_pointer),
            isolate,
            value,
        );
    }
}

impl JSRabGsabDataView {
    #[inline]
    pub unsafe fn get_byte_length(this: *const Self) -> usize {
        if Self::is_out_of_bounds(this) {
            return 0;
        }
        if JSArrayBufferView::is_length_tracking(&raw const (*this).base.base) {
            // Invariant: byte_length of length tracking DataViews is 0.
            return JSArrayBuffer::get_byte_length(JSArrayBufferView::buffer(&raw const (*this).base.base).arrow())
                .wrapping_sub(JSArrayBufferView::byte_offset(&raw const (*this).base.base));
        }
        JSArrayBufferView::byte_length(&raw const (*this).base.base)
    }

    #[inline]
    pub unsafe fn is_out_of_bounds(this: *const Self) -> bool {
        if !JSArrayBufferView::is_backed_by_rab(&raw const (*this).base.base) {
            return false;
        }
        if JSArrayBufferView::is_length_tracking(&raw const (*this).base.base) {
            return JSArrayBufferView::byte_offset(&raw const (*this).base.base)
                > JSArrayBuffer::get_byte_length(JSArrayBufferView::buffer(&raw const (*this).base.base).arrow());
        }
        JSArrayBufferView::byte_offset(&raw const (*this).base.base)
            .wrapping_add(JSArrayBufferView::byte_length(&raw const (*this).base.base))
            > JSArrayBuffer::get_byte_length(JSArrayBufferView::buffer(&raw const (*this).base.base).arrow())
    }
}

impl ArrayBufferExtension {
    #[inline]
    pub unsafe fn mark(this: *mut Self) {
        let state = AccountingState {
            value: __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).accounting_state.base.base,
                MEMORY_ORDER_RELAXED,
            ),
        };
        if state.is_marked() {
            return;
        }
        let previous_state = AccountingState {
            value: AtomicBaseTrue::<usize>::fetch_or(
                &raw mut (*this).accounting_state.base,
                BitField::<bool, 1, 1, usize>::MASK_BOOL,
                MEMORY_ORDER_RELAXED,
            ),
        };
        if !previous_state.is_marked() {
            Heap::account_marked_array_buffer_extension((*this).heap, previous_state.accounting_length());
        }
    }

    #[inline]
    pub unsafe fn young_mark(this: *mut Self) {
        let _cmp = cmp_eq_impl_array_buffer_extension_age(ArrayBufferExtensionAge::Young, Self::age(this));
        rt::check!(_cmp, v8_fatal, c"ArrayBufferExtension::Age::kYoung == age()");
        let old_state = Self::set_young_gc_state(this, GcState::Copied);
        if V8_FLAGS.minor_ms.to_bool() {
            let _cmp = cmp_ne_impl_gc_state(old_state, GcState::Promoted);
            rt::check!(_cmp, v8_fatal, c"old_state != GcState::Promoted");
        } else {
            let _cmp = cmp_eq_impl_gc_state(old_state, GcState::Dead);
            rt::check!(_cmp, v8_fatal, c"old_state == GcState::Dead");
        }
        // Safe since minor and major GCs are not interleaved.
        Self::mark(this);
    }

    #[inline]
    pub unsafe fn young_mark_promoted(this: *mut Self) {
        // When iterating promoted pages the extension object is already set as
        // being promoted which happens before the page iteration. This may even run
        // racefully between AB sweeping and page iteration.
        let old_state = Self::set_young_gc_state(this, GcState::Promoted);
        if V8_FLAGS.minor_ms.to_bool() {
            let _cmp = cmp_ne_impl_gc_state(old_state, GcState::Promoted);
            rt::check!(_cmp, v8_fatal, c"old_state != GcState::Promoted");
        } else {
            let _cmp = cmp_eq_impl_array_buffer_extension_age(ArrayBufferExtensionAge::Young, Self::age(this));
            rt::check!(_cmp, v8_fatal, c"ArrayBufferExtension::Age::kYoung == age()");
            let _cmp = cmp_eq_impl_gc_state(old_state, GcState::Dead);
            rt::check!(_cmp, v8_fatal, c"old_state == GcState::Dead");
            // Safe since minor and major GCs are not interleaved.
            Self::mark(this);
        }
    }
}

/// https://tc39.es/ecma262/#sec-canonicalnumericindexstring
/// Returns true if the lookup_key represents a valid index string.
pub unsafe fn canonical_numeric_index_string(
    isolate: *mut Isolate,
    lookup_key: *const PropertyKey,
    is_minus_zero: *mut bool,
) -> bool {
    // 1. Assert: Type(argument) is String.
    *is_minus_zero = false;
    if (*lookup_key).is_element() {
        return true;
    }
    let key = cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>((*lookup_key).name());
    // 3. Let n be ! ToNumber(argument).
    let result = DirectHandle::<Object>::from_direct_handle_number(String::to_number_direct_handle(isolate, key));
    if objects::is_minus_zero(result.deref_object()) {
        // 2. If argument is "-0", return -0𝔽.
        // We are not performing SaveValue check for -0 because it'll be rejected
        // anyway.
        *is_minus_zero = true;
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
        this: *mut Self,
        shared: SharedFlag,
        resizable: ResizableFlag,
        mut backing_store: shared_ptr<BackingStore>,
        isolate: *mut Isolate,
        views: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        let finish_setup = move || {
            // Count usage may lead to a blink allocation, through the callback, which
            // may trigger a GC. It is important to delay this, until the array buffer
            // is properly initialized.
            if *SharedFlag::to_bool(&raw const shared) {
                Isolate::count_usage(isolate, UseCounterFeature::SharedArrayBufferConstructed);
            }
        };
        Self::init_extension(this);
        Self::set_views_or_detach_key(
            this,
            cast::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnionCell,
                Union3<Smi, Cell, Weak<JSArrayBufferView>>,
                MaybeObject,
            >(views),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_bit_field(this, JSArrayBufferBits::new(0));
        Self::set_is_shared(this, shared);
        Self::set_is_resizable_by_js(this, resizable);
        Self::set_is_detachable(this, !*SharedFlag::to_bool(&raw const shared));
        CppHeapPointerMember::setup_lazily_initialized(&raw mut (*this).base.cpp_heap_wrappable);
        for i in 0..ArrayBufferBase::EMBEDDER_FIELD_COUNT {
            JSObject::set_embedder_field_smi(&raw mut (*this).base.base, i, Smi::zero());
        }
        if !backing_store.to_bool() {
            Self::set_backing_store(this, isolate, empty_backing_store_buffer());
            Self::set_byte_length(this, 0);
            Self::set_max_byte_length(this, 0);
            finish_setup();
            return;
        }
        // Rest of the code here deals with attaching the BackingStore.
        let backing_store_buffer = BackingStore::buffer_start(backing_store.arrow());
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
        let byte_len: usize = if *SharedFlag::to_bool(&Self::is_shared(this))
            && *ResizableFlag::to_bool(&Self::is_resizable_by_js(this))
        {
            0
        } else {
            BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED)
        };
        let _cmp = cmp_le_impl_usize(
            BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            Self::MAX_BYTE_LENGTH,
        );
        rt::check!(_cmp, v8_fatal, c"backing_store->byte_length() <= kMaxByteLength");
        Self::set_byte_length(this, byte_len);
        // For Wasm memories, it is possible for the backing store maximum to be
        // different from the JSArrayBuffer maximum. The maximum pages allowed on a
        // Wasm memory are tracked on the Wasm memory object, and not the
        // JSArrayBuffer associated with it.
        let max_byte_len: usize = if *ResizableFlag::to_bool(&Self::is_resizable_by_js(this)) {
            BackingStore::max_byte_length(backing_store.arrow())
        } else {
            BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED)
        };
        Self::set_max_byte_length(this, max_byte_len);
        if BackingStore::is_wasm_memory(backing_store.arrow()) {
            Self::set_is_detachable(this, false);
        }
        Self::create_extension(this, isolate, <shared_ptr<BackingStore>>::new_move(&raw mut backing_store));
        finish_setup();
    }

    pub unsafe fn detach(
        buffer: DirectHandle<Self>,
        force_for_wasm_memory: bool,
        maybe_key: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let key = Self::detach_key_with_isolate(buffer.arrow().arrow().arrow(), isolate);
        let key_mismatch: bool = if !is_undefined_object(key) {
            maybe_key.is_null() || !Object::strict_equals(maybe_key.deref_object(), key)
        } else {
            // Detach key is undefined; allow not passing maybe_key but disallow passing
            // something else than undefined.
            !maybe_key.is_null() && !is_undefined_object(maybe_key.deref_object())
        };
        if key_mismatch {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::ArrayBufferDetachKeyDoesntMatch,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if Self::is_immutable(buffer.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"DetachArrayBuffer".as_ptr(),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if Self::was_detached(buffer.arrow().arrow().arrow()) {
            return just::<bool>(true);
        }
        if force_for_wasm_memory {
            // Skip the is_detachable() check.
        } else if !Self::is_detachable(buffer.arrow().arrow().arrow()) {
            // Not detachable, do nothing.
            return just::<bool>(true);
        }
        Self::detach_internal(buffer, force_for_wasm_memory, isolate);
        just::<bool>(true)
    }

    pub unsafe fn set_detach_key_js_array_buffer(
        array_buffer: DirectHandle<Self>,
        key: DirectHandle<Object>,
        isolate: *mut Isolate,
    ) {
        if is_undefined_object(key.deref_object()) && !Self::has_detach_key(array_buffer.arrow().arrow().arrow()) {
            return;
        }
        let cell = DirectHandle::<Cell>::from_handle(Factory::new_cell(Isolate::factory(isolate)));
        Cell::set_value(cell.arrow().arrow().arrow(), key.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_detach_key(
            array_buffer.arrow().arrow().arrow(),
            cell.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSTypedArray {
    #[inline]
    pub unsafe fn mark_detached(typed_array: DirectHandle<Self>, isolate: *mut Isolate) {
        let current_map = DirectHandle::<Map>::with_object(
            HeapObject::map(typed_array.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        rt::local!(update = MapUpdater::construct(isolate, current_map));
        let new_map = MapUpdater::change_instance_type(update, InstanceTypeChange::TypedArrayDetaching);
        JSObject::migrate_to_map(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_typed_array(typed_array),
            new_map,
            0,
        );
        HeapObject::write_bounded_size_field(
            typed_array.arrow().arrow().arrow() as *mut HeapObject,
            offset_of!(Self, raw_length),
            0,
        );
        HeapObject::write_bounded_size_field(
            typed_array.arrow().arrow().arrow() as *mut HeapObject,
            offset_of!(JSArrayBufferView, raw_byte_length),
            0,
        );
        // TODO(olivf, 467645277): Set the buffer to a canonical detached ab value.
    }
}

impl JSArrayBuffer {
    pub unsafe fn try_detach_views(array_buffer: DirectHandle<Self>, isolate: *mut Isolate) -> bool {
        if !V8_FLAGS.track_array_buffer_views.to_bool() {
            return false;
        }
        let views = Self::views(array_buffer.arrow().arrow().arrow());
        if views.base.eq_strong(Self::NO_VIEW.base) {
            return true;
        }
        if views.base.eq_strong(Self::MANY_VIEWS.base) {
            return false;
        }
        let mut view_heap_object = TaggedHeapObject::new();
        if !views.base.get_heap_object_if_weak_weak(&raw mut view_heap_object) {
            return true;
        }
        if is_js_typed_array_heap_object(view_heap_object) {
            let typed_array = DirectHandle::<JSTypedArray>::with_object(
                cast::<TaggedHeapObject, Tagged<JSTypedArray>, JSTypedArray, HeapObject>(view_heap_object),
                isolate,
            );
            JSTypedArray::mark_detached(typed_array, isolate);
            Self::set_views(array_buffer.arrow().arrow().arrow(), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(Self::NO_VIEW), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return true;
        }
        // No need to track further if we failed to update the view.
        Self::set_views(
            array_buffer.arrow().arrow().arrow(),
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Self::MANY_VIEWS,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        false
    }

    pub unsafe fn detach_internal(
        array_buffer: DirectHandle<Self>,
        force_for_wasm_memory: bool,
        isolate: *mut Isolate,
    ) {
        let disallow_gc = DisallowGarbageCollection::new();
        let extension = Self::extract_extension(array_buffer.arrow().arrow().arrow(), isolate, disallow_gc);
        if !extension.is_null() {
            Heap::detach_array_buffer_extension(Isolate::heap_mut(isolate), extension);
            // Prevent concurrent detachment vs background copying if an attacker
            // swapped the extension pointer to a shared buffer's extension.
            sbxcheck!(!*SharedFlag::to_bool(&ArrayBufferExtension::is_shared(extension)), c"!extension->is_shared()");
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = ArrayBufferExtension::remove_backing_store(extension)
            );
            check_implies!(
                force_for_wasm_memory,
                BackingStore::is_wasm_memory(backing_store.arrow()),
                c"force_for_wasm_memory implies backing_store->is_wasm_memory()"
            );
        }
        Self::set_was_detached(array_buffer.arrow().arrow().arrow(), true, RELEASE_STORE);
        if Protectors::is_array_buffer_detaching_intact(isolate) && !Self::try_detach_views(array_buffer, isolate) {
            Protectors::invalidate_array_buffer_detaching(isolate);
        }
        Self::set_backing_store(array_buffer.arrow().arrow().arrow(), isolate, empty_backing_store_buffer());
        Self::set_byte_length(array_buffer.arrow().arrow().arrow(), 0);
        if Isolate::array_buffer_detach_callback(isolate).is_some() {
            if !CppHeapObjectWrapper::from_js_object(<Tagged<JSObject>>::from_tagged::<Self>(array_buffer.deref()))
                .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate), ANY_CPP_HEAP_POINTER)
                .is_null()
            {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::known(Isolate::array_buffer_detach_callback(isolate))(
                    isolate as *mut v8_isolate::Isolate,
                    rt::same_bytes(Utils::to_local_unshared(array_buffer)),
                );
            }
        }
    }

    pub unsafe fn make_immutable(this: *mut Self, isolate: *mut Isolate) {
        if Self::is_immutable(this) {
            return;
        }
        Self::set_is_immutable(this, ImmutableFlag::new(true));
        {
            rt::scoped!(shared_ptr<BackingStore>, backing_store = Self::get_backing_store(this));
            if backing_store.to_bool() {
                BackingStore::set_is_immutable(backing_store.arrow(), true);
            }
        }
        if Protectors::is_array_buffer_mutable_intact(isolate) {
            Protectors::invalidate_array_buffer_mutable(isolate);
        }
    }

    pub unsafe fn gsab_byte_length(isolate: *mut Isolate, raw_array_buffer: usize) -> usize {
        // TODO(v8:11111): Cache the last seen length in JSArrayBuffer and use it
        // in bounds checks to minimize the need for calling this function.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let buffer = cast::<TaggedObject, Tagged<Self>, Self, Object>(TaggedObject::with_o(raw_array_buffer));
        rt::check!(
            *ResizableFlag::to_bool(&Self::is_resizable_by_js(buffer.arrow())),
            v8_fatal,
            c"buffer->is_resizable_by_js()"
        );
        rt::check!(*SharedFlag::to_bool(&Self::is_shared(buffer.arrow())), v8_fatal, c"buffer->is_shared()");
        BackingStore::byte_length(rt::scoped(Self::get_backing_store(buffer.arrow())).0.arrow(), MEMORY_ORDER_SEQ_CST)
    }

    pub unsafe fn get_resizable_backing_store_page_configuration(
        isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        should_throw: ShouldThrow,
        page_size: *mut usize,
        initial_pages: *mut usize,
        max_pages: *mut usize,
    ) -> Maybe<bool> {
        *page_size = allocate_page_size();
        if !round_up_to_page_size(byte_length, *page_size, Self::MAX_BYTE_LENGTH, initial_pages) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return nothing_bool();
            }
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayBufferLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if !round_up_to_page_size(max_byte_length, *page_size, Self::MAX_BYTE_LENGTH, max_pages) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return nothing_bool();
            }
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayBufferMaxLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        just::<bool>(true)
    }

    pub unsafe fn get_resizable_backing_store_page_configuration_impl(
        isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        page_size: *mut usize,
        initial_pages: *mut usize,
        max_pages: *mut usize,
    ) -> optional<MessageTemplate> {
        *page_size = allocate_page_size();
        if !round_up_to_page_size(byte_length, *page_size, Self::MAX_BYTE_LENGTH, initial_pages) {
            return optional::from_v(MessageTemplate::InvalidArrayBufferLength);
        }
        if !round_up_to_page_size(max_byte_length, *page_size, Self::MAX_BYTE_LENGTH, max_pages) {
            return optional::from_v(MessageTemplate::InvalidArrayBufferMaxLength);
        }
        optional::<MessageTemplate>::new_message_template()
    }

    pub unsafe fn create_extension(
        this: *mut Self,
        isolate: *mut Isolate,
        mut backing_store: shared_ptr<BackingStore>,
    ) -> *mut ArrayBufferExtension {
        let _backing_store = rt::guard(&raw mut backing_store);
        // `Heap::in_young_generation` during full GC with sticky markbits is generally
        // inaccurate. However, a full GC will sweep both lists and promote all to
        // old, so it doesn't matter which list initially holds the extension in this
        // case.
        let age: ArrayBufferExtensionAge =
            if TrustedHeapLayout::in_young_generation(<Tagged<Self>>::from_ptr(this).base) {
                ArrayBufferExtensionAge::Young
            } else {
                ArrayBufferExtensionAge::Old
            };
        let extension = rt::new_at(
            Malloced::operator_new(size_of::<ArrayBufferExtension>()) as *mut ArrayBufferExtension,
            ArrayBufferExtension::new(
                Isolate::heap_mut(isolate),
                <shared_ptr<BackingStore>>::new_move(&raw mut backing_store),
                age,
                Self::is_shared(this),
                Self::is_resizable_by_js(this),
            ),
        );
        synchronization_point_test_only!(string_view::of(c"JSArrayBuffer::CreateExtension"));
        Self::set_extension(this, isolate, extension);
        Heap::append_array_buffer_extension(Isolate::heap_mut(isolate), extension);
        extension
    }
}

impl JSTypedArray {
    pub unsafe fn get_buffer(this: *mut Self, isolate: *mut Isolate) -> Handle<JSArrayBuffer> {
        let self_ = DirectHandle::<Self>::with_object(<Tagged<Self>>::from_ptr(this), isolate);
        let array_buffer = Handle::<JSArrayBuffer>::with_object(
            cast::<Tagged<JSArrayBuffer>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSArrayBuffer>(
                JSArrayBufferView::buffer(self_.arrow().arrow().arrow() as *const JSArrayBufferView),
            ),
            isolate,
        );
        if !Self::is_on_heap(this) {
            // Already is off heap, so return the existing buffer.
            return array_buffer;
        }
        // The existing array buffer should be empty.
        // Allocate a new backing store and attach it to the existing array buffer.
        let byte_length = JSArrayBufferView::byte_length(self_.arrow().arrow().arrow() as *const JSArrayBufferView);
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate(isolate, byte_length, SharedFlag::new(false), InitializedFlag::new(false)));
        if !backing_store.to_bool() {
            Heap::fatal_process_out_of_memory(Isolate::heap_mut(isolate), c"JSTypedArray::GetBuffer".as_ptr());
        }
        // Copy the elements into the backing store of the array buffer.
        if byte_length > 0 {
            rt::memcpy(
                BackingStore::buffer_start(backing_store.arrow()),
                Self::data_ptr(self_.arrow().arrow().arrow()),
                byte_length,
            );
        }
        // Since the buffer was never materialized before it can only have this one
        // view.
        // Attach the backing store to the array buffer.
        JSArrayBuffer::setup(
            array_buffer.arrow().arrow(),
            SharedFlag::new(false),
            ResizableFlag::new(false),
            <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store),
            isolate,
            JSArrayBuffer::views(array_buffer.arrow().arrow()),
        );
        // Clear the elements of the typed array.
        JSObject::set_elements(
            self_.arrow().arrow().arrow() as *mut JSObject,
            <Tagged<FixedArrayBase>>::from_tagged_byte_array(ReadOnlyRoots::from_isolate(isolate).empty_byte_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_off_heap_data_ptr(
            self_.arrow().arrow().arrow(),
            isolate,
            JSArrayBuffer::backing_store(array_buffer.arrow().arrow()),
            0,
        );
        array_buffer
    }

    /// ES6 9.4.5.3
    /// https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-defineownproperty-p-desc
    pub unsafe fn define_own_property(
        isolate: *mut Isolate,
        o: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. If Type(P) is String, then
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
        if (*lookup_key).is_element() || HeapObject::is_smi_object(key.deref_object()) || is_string(key.deref_object())
        {
            // 1a. Let numericIndex be ! CanonicalNumericIndexString(P)
            // 1b. If numericIndex is not undefined, then
            let mut is_minus_zero = false;
            // Smi keys are definitely canonical
            if HeapObject::is_smi_object(key.deref_object())
                || canonical_numeric_index_string(isolate, lookup_key, &raw mut is_minus_zero)
            {
                // 1b i. If IsValidIntegerIndex(O, numericIndex) is false, return false.

                // IsValidIntegerIndex:
                let index = (*lookup_key).index();
                let mut out_of_bounds = false;
                let length = Self::get_length_or_out_of_bounds(o.arrow().arrow().arrow(), &raw mut out_of_bounds);
                if JSArrayBufferView::was_detached(o.arrow().arrow().arrow() as *const JSArrayBufferView)
                    || out_of_bounds
                    || index >= length
                {
                    if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                        return just::<bool>(false);
                    } else {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error(
                                    Isolate::factory(isolate),
                                    MessageTemplate::InvalidTypedArrayIndex,
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return nothing_bool();
                    }
                }
                if JSArrayBuffer::is_immutable(
                    cast::<Tagged<JSArrayBuffer>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSArrayBuffer>(
                        JSArrayBufferView::buffer(o.arrow().arrow().arrow() as *const JSArrayBufferView),
                    )
                    .arrow(),
                ) {
                    // 10.4.5.3 [[define_own_property]] ( P, Desc )
                    // step 1.b.ii. If IsImmutableBuffer(O.[[ViewedArrayBuffer]]) is true...
                    // We need to validate that the new descriptor is compatible with the
                    // existing immutable property (which is non-configurable,
                    // non-writable).

                    let mut current_value = Handle::<Object>::new();
                    rt::local!(
                        it = LookupIterator::construct_with_index(
                            isolate,
                            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(o),
                            index,
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if !Object::get_property(it, false).to(&raw mut current_value) {
                        return nothing_bool();
                    }
                    if PropertyDescriptor::is_accessor_descriptor(desc)
                        || (PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc))
                        || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
                        || (PropertyDescriptor::has_writable(desc) && PropertyDescriptor::writable(desc))
                        || (PropertyDescriptor::has_value(desc)
                            && !Object::same_value(
                                PropertyDescriptor::value(desc).deref_2().base,
                                current_value.deref_object(),
                            ))
                    {
                        return_failure!(isolate, get_should_throw(isolate, should_throw), key);
                    }
                    return just::<bool>(true);
                }
                if !(*lookup_key).is_element() || is_minus_zero {
                    if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                        return just::<bool>(false);
                    } else {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error(
                                    Isolate::factory(isolate),
                                    MessageTemplate::InvalidTypedArrayIndex,
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return nothing_bool();
                    }
                }
                // 1b ii. If Desc has a [[Configurable]] field and if
                //     Desc.[[Configurable]] is false, return false.
                // 1b iii. If Desc has an [[Enumerable]] field and if Desc.[[Enumerable]]
                //     is false, return false.
                // 1b iv. If is_accessor_descriptor(Desc) is true, return false.
                // 1b v. If Desc has a [[Writable]] field and if Desc.[[Writable]] is
                //     false, return false.

                if PropertyDescriptor::is_accessor_descriptor(desc) {
                    return_failure!(isolate, get_should_throw(isolate, should_throw), key);
                }
                if (PropertyDescriptor::has_configurable(desc) && !PropertyDescriptor::configurable(desc))
                    || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
                    || (PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc))
                {
                    return_failure!(isolate, get_should_throw(isolate, should_throw), key);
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
                    let value = DirectHandle::<Object>::from_handle_js_any(PropertyDescriptor::value(desc));
                    rt::local!(
                        it = LookupIterator::construct_with_index(
                            isolate,
                            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(o),
                            index,
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        PropertyDescriptor::to_attributes(desc),
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    )
                    .is_empty()
                    {
                        return nothing_bool();
                    }
                }
                // 1b vii. Return true.
                return just::<bool>(true);
            }
        }
        // 4. Return ! OrdinaryDefineOwnProperty(O, P, Desc).
        JSReceiver::ordinary_define_own_property_property_key(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_typed_array(o),
            lookup_key,
            desc,
            should_throw,
        )
    }

    pub unsafe fn type_(this: *const Self) -> ExternalArrayType {
        Self::type_and_element_size_for(Map::elements_kind(
            HeapObject::map(&raw const (*this).base.base.base.base.base).arrow(),
        ))
        .first
    }

    pub unsafe fn element_size(this: *const Self) -> usize {
        Self::type_and_element_size_for(Map::elements_kind(
            HeapObject::map(&raw const (*this).base.base.base.base.base).arrow(),
        ))
        .second
    }

    pub unsafe fn length_tracking_gsab_backed_typed_array_length(isolate: *mut Isolate, raw_array: usize) -> usize {
        // TODO(v8:11111): Cache the last seen length in JSArrayBuffer and use it
        // in bounds checks to minimize the need for calling this function.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let array = cast::<TaggedObject, Tagged<Self>, Self, Object>(TaggedObject::with_o(raw_array));
        check!(
            JSArrayBufferView::is_length_tracking(array.arrow() as *const JSArrayBufferView),
            c"array->is_length_tracking()"
        );
        let buffer = JSArrayBufferView::buffer(array.arrow() as *const JSArrayBufferView);
        rt::check!(
            *ResizableFlag::to_bool(&JSArrayBuffer::is_resizable_by_js(buffer.arrow())),
            v8_fatal,
            c"buffer->is_resizable_by_js()"
        );
        rt::check!(*SharedFlag::to_bool(&JSArrayBuffer::is_shared(buffer.arrow())), v8_fatal, c"buffer->is_shared()");
        let backing_byte_length = BackingStore::byte_length(
            rt::scoped(JSArrayBuffer::get_backing_store(buffer.arrow())).0.arrow(),
            MEMORY_ORDER_SEQ_CST,
        );
        check_ge_2!(
            backing_byte_length,
            JSArrayBufferView::byte_offset(array.arrow() as *const JSArrayBufferView),
            c"backing_byte_length >= array->byte_offset()"
        );
        let element_byte_size =
            elements_kind_to_byte_size(JSObject::get_elements_kind(array.arrow() as *const JSObject));
        rt::div(
            backing_byte_length.wrapping_sub(JSArrayBufferView::byte_offset(array.arrow() as *const JSArrayBufferView)),
            element_byte_size as usize,
        )
    }

    /// Only valid to call when is_variable_length() is true.
    pub unsafe fn get_variable_byte_length_or_out_of_bounds(this: *const Self, out_of_bounds: *mut bool) -> usize {
        let own_byte_offset = JSArrayBufferView::byte_offset(this as *const JSArrayBufferView);
        if JSArrayBufferView::is_length_tracking(this as *const JSArrayBufferView) {
            let own_element_size = Self::element_size(this);
            if JSArrayBufferView::is_backed_by_rab(this as *const JSArrayBufferView) {
                let buffer_byte_length =
                    JSArrayBuffer::byte_length(JSArrayBufferView::buffer(this as *const JSArrayBufferView).arrow());
                if own_byte_offset > buffer_byte_length {
                    *out_of_bounds = true;
                    return 0;
                }
                // Round down to the nearest multiple of element size.
                return round_down_usize(buffer_byte_length.wrapping_sub(own_byte_offset), own_element_size as isize);
            }
            // GSAB-backed TypedArrays can't be out of bounds.
            let buffer_byte_length = BackingStore::byte_length(
                rt::scoped(JSArrayBuffer::get_backing_store(
                    JSArrayBufferView::buffer(this as *const JSArrayBufferView).arrow(),
                ))
                .0
                .arrow(),
                MEMORY_ORDER_SEQ_CST,
            );
            sbxcheck!(own_byte_offset <= buffer_byte_length, c"own_byte_offset <= buffer_byte_length");
            // Round down to the nearest multiple of element size.
            return round_down_usize(buffer_byte_length.wrapping_sub(own_byte_offset), own_element_size as isize);
        }
        let own_byte_length = JSArrayBufferView::byte_length(this as *const JSArrayBufferView);
        let buffer_byte_length =
            JSArrayBuffer::byte_length(JSArrayBufferView::buffer(this as *const JSArrayBufferView).arrow());
        if own_byte_length > buffer_byte_length || own_byte_offset > buffer_byte_length.wrapping_sub(own_byte_length) {
            *out_of_bounds = true;
            return 0;
        }
        own_byte_length
    }

    pub unsafe fn get_variable_length_or_out_of_bounds(this: *const Self, out_of_bounds: *mut bool) -> usize {
        rt::div(Self::get_variable_byte_length_or_out_of_bounds(this, out_of_bounds), Self::element_size(this))
    }
}
