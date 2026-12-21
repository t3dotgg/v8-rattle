// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2016 the V8 project authors. All rights reserved.  Use of
// this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-objects-inl.h, src/wasm/wasm-objects.cc, src/wasm/wasm-objects.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, HEAP_OBJECT_TAG, KB, NULL_ADDRESS, PlatformSmiTagging, WASM_STACK_MEMORY_TAG,
};
use crate::include::v8_maybe::{New, nothing};
use crate::lib::algorithm::{any_of, clamp, min};
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::bit::bit_ceil;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, default_delete, eq_value_ptrrtcvoid, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseWasmWrapperHandle, optional, optional_2, optional_3};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapWasmWrapperHandleSharedPtr, eq_hash_const_iterator};
use crate::src::base::atomicops::{acquire_load_i32, release_store_i32};
use crate::src::base::bit_field::BitField;
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::build_config::MINIMUM_OS_PAGE_SIZE;
use crate::src::base::logging::{
    check, check_eq, check_le, check_lt, cmp_eq_impl_6, cmp_eq_impl_i32_lhs, fatal_no_security_impact, unimplemented,
    unreachable, v8_fatal,
};
use crate::src::base::macros::is_aligned;
use crate::src::base::memory::{memory, read_unaligned_value, read_unaligned_value_2, write_unaligned_value};
use crate::src::base::strong_alias::{ResizableFlag, SharedFlag, eq};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ADAPT, AcquireLoadTag, AllocationAlignment, AllocationHint, AllocationType, DOUBLE_SIZE, MAX_INT, MAX_UINT32,
    NewJSObjectType, OBJECT_ALIGNMENT_BITS, POINTER_ALIGNMENT_MASK, PtrComprCageBase, RELEASE_STORE,
    SYSTEM_POINTER_SIZE, ShouldThrow, StoreOrigin, TAGGED_SIZE, UINT32_SIZE, UINT8_SIZE, WasmCodePointer,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::{
    TrustedSpaceCompressionScheme, read_maybe_unaligned_value, write_maybe_unaligned_value,
};
use crate::src::copies::base::macros::{round_down_with_isize_u32, round_up_value_i32};
use crate::src::copies::lib::algorithm::fill_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleByteArray, DirectHandleSmiUndefined, Handle, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{fast_d2_i, fast_i2_d, is_minus_zero};
use crate::src::objects::fixed_primitive_array;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry, GrowMode, WasmMemoryFlag};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraitsImpl, CastTraitsSmi, cast, checked_cast, checked_cast_tagged, is, trusted_cast,
    try_cast_direct_handle_union, try_cast_tagged, try_cast_tagged_union, unchecked_cast_heap_object,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, ELEMENT_SIZE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TrustedFixedArray, WeakArrayList,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedUInt32Array, PrimitiveArrayBase, TrustedFixedAddressArray,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_heap_number, is_js_function, is_js_receiver_heap_object, is_string, is_tuple2,
    is_wasm_array, is_wasm_custom_map, is_wasm_custom_map_wrapper, is_wasm_func_ref, is_wasm_struct,
    is_wasm_trusted_instance_data,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManagedPtr, TrustedManaged, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_macros::field_addr;
use crate::src::objects::object_predicates::{is_js_object_that_can_be_tracked_as_prototype_heap_object, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsJSArrayBuffer, CastTraitsWasmExportedFunctionData, CastTraitsWasmFuncRef, CastTraitsWasmImportData,
    CastTraitsWasmInstanceObject, CastTraitsWasmTrustedInstanceData, Object, SharedObjectConditionalSafePublishGuard,
    VARIABLE_SIZE_SENTINEL, WriteBarrierMode,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{is_null, is_null_object, is_undefined, is_undefined_object, is_wasm_null};
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::{Struct, Tuple2};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionHeapNumber, TaggedUnionMapWeak,
    TaggedUnionTrustedObject, Weak, make_weak,
};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember, TaggedMemberHeapNumber, UnalignedValueMember};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{JSObjectOrUndefined, JSPrototype, Union, Union3, Union4};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::sandbox;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_bounds, sbxcheck_eq, sbxcheck_ge, sbxcheck_le, sbxcheck_lt};
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::trusted_pointer::{CodePointerMember, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::{
    WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG, WASM_SUSPENDER_TRUSTED_POINTER_TAG,
    WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::function_compiler::{JSToWasmWrapperCompilationUnit, can_use_generic_js_to_wasm_wrapper};
use crate::src::wasm::module_instantiate::{
    ImportCallKind, PrecreateExternal, Promise, Suspend, initialize_element_segment,
};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::struct_types::{ArrayType, CanonicalStructType, StructType};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, RefTypeKind, TypeIndex, ValueKind,
    ValueType, WASM_BOTTOM, WASM_FUNC_REF, generic_kind,
};
use crate::src::wasm::wasm_code_manager::{INVALID_WASM_CODE_POINTER, NativeModule};
use crate::src::wasm::wasm_constants::{ANONYMOUS_FUNC_INDEX, INT31_MAX_VALUE, INT31_MIN_VALUE, WASM_PAGE_SIZE};
use crate::src::wasm::wasm_engine::{
    WasmEngine, get_wasm_engine, get_wasm_import_wrapper_cache, max_mem32_pages, max_mem64_pages, max_table_size,
};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::{
    SPEC_MAX_MEMORY32_PAGES, SPEC_MAX_MEMORY64_PAGES, V8_MAX_WASM_MEMORIES, V8_MAX_WASM_TABLE_SIZE, max_mem32_bytes,
    max_mem64_bytes,
};
use crate::src::wasm::wasm_module::{
    AddressType, BoundsCheckStrategy, ModuleWireBytes, WasmFunction, WasmGlobal, WasmMemory, WasmModule, WasmTag,
    WireBytesRef, print_signature,
};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::fixed_array::TaggedArrayBaseProtectedWeakFixedArray, src::objects::heap_object::is_bigint,
    src::objects::heap_object::is_fixed_array, src::objects::object_predicates::is_number,
    src::objects::object_predicates::is_smi, src::wasm::struct_types::StructTypeBase,
    src::wasm::value_type::numeric_kind,
};

impl OnResume {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Continue as i32 || number > Self::Throw as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnResume {
    Continue,
    Throw,
}

/// Generated "constructor" functions (per the Custom Descriptors proposal)
/// store the exported Wasm function they're calling in a context slot.
/// We use the first slot in a context with one slot.
pub const CONSTRUCTOR_FUNCTION_CONTEXT_SLOT: i32 = ContextField::MIN_CONTEXT_SLOTS as i32;

pub const CONSTRUCTOR_FUNCTION_CONTEXT_LENGTH: i32 = CONSTRUCTOR_FUNCTION_CONTEXT_SLOT + 1;

/// Same trick for generated method wrappers.
pub const METHOD_WRAPPER_CONTEXT_SLOT: i32 = ContextField::MIN_CONTEXT_SLOTS as i32;

pub const METHOD_WRAPPER_CONTEXT_LENGTH: i32 = METHOD_WRAPPER_CONTEXT_SLOT + 1;

/// A helper for an entry for an imported function, indexed statically.
/// The underlying storage in the instance is used by generated code to
/// call imported functions at runtime.
/// Each entry is either:
///   - Wasm to Wrapper, which has fields
///      - object = a WasmImportData
///      - target = entrypoint to import wrapper code
///   - Wasm to Wasm, which has fields
///      - object = target instance data
///      - target = entrypoint for the function
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportedFunctionEntry {
    pub importing_instance_data: DirectHandle<WasmTrustedInstanceData>,
    pub index: i32,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InternalizeString {
    Internalize = 1,
    NoInternalize = 0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleObject {
    pub base: JSObject,
    pub managed_native_module: TaggedMember<CppGCManaged<NativeModule>>,
    pub script: TaggedMember<Script>,
}

rt::derives!(WasmModuleObject, base: JSObject);

impl WasmModuleObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableObject {
    pub base: JSObject,
    pub entries: TaggedMember<FixedArray>,
    pub current_length: TaggedMember<Smi>,
    pub maximum_length: TaggedMemberHeapNumber,
    pub raw_type: TaggedMember<Smi>,
    pub trusted_dispatch_table: TrustedPointerMember<WasmDispatchTable>,
    pub trusted_data: TrustedPointerMember<WasmTrustedInstanceData>,
    pub address_type: u8,
    pub padding_for_address_type_0: u8,
    pub padding_for_address_type_1: u16,
}

rt::derives!(WasmTableObject, base: JSObject);

impl WasmTableObject {
    #[inline]
    pub unsafe fn set_padding_for_address_type_0(&self, value: u8) { self.m().padding_for_address_type_0 = value; }

    #[inline]
    pub unsafe fn set_padding_for_address_type_1(&self, value: u16) { self.m().padding_for_address_type_1 = value; }

    pub const CURRENT_LENGTH_OFFSET_END: i32 =
        (offset_of!(Self, current_length) as i32).wrapping_add(TAGGED_SIZE).wrapping_sub(1);

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryObject {
    pub base: JSObject,
    pub array_buffer: TaggedMember<Union<JSArrayBuffer, Undefined>>,
    pub managed_backing_store: TaggedMember<CppGCManaged<BackingStore>>,
    pub maximum_pages: TaggedMember<Smi>,
    /// Weak list of instances using this memory (populated only for non-shared
    /// memories, since shared memories always grow in place).
    pub instances: TaggedMember<WeakArrayList>,
    pub address_type: u8,
    pub padding_for_flags_0: u8,
    pub padding_for_flags_1: u16,
}

rt::derives!(WasmMemoryObject, base: JSObject);

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn set_padding_for_flags_0(&self, value: u8) { self.m().padding_for_flags_0 = value; }

    #[inline]
    pub unsafe fn set_padding_for_flags_1(&self, value: u16) { self.m().padding_for_flags_1 = value; }

    pub const NO_MAXIMUM: i32 = -1;

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobalObject {
    pub base: JSObject,
    pub trusted_data: TrustedPointerMember<WasmTrustedInstanceData>,
    pub buffer: TaggedMember<Union<ByteArray, FixedArray>>,
    pub offset: TaggedMember<Smi>,
    pub raw_type: TaggedMember<Smi>,
    pub is_mutable: TaggedMember<Smi>,
}

rt::derives!(WasmGlobalObject, base: JSObject);

impl WasmGlobalObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackConstants {
    pub _empty: u8,
}

impl FeedbackConstants {
    pub const HEADER_SLOTS: i32 = 1;

    pub const SLOTS_PER_INSTRUCTION: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrustedInstanceData {
    pub base: ExposedTrustedObject,
}

rt::derives!(WasmTrustedInstanceData, base: ExposedTrustedObject);
const _: () = assert!((WasmTrustedInstanceData::HEADER_SIZE as i32 & (TAGGED_SIZE - 1)) == 0);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    ((WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize + POINTER_ALIGNMENT_MASK) & !POINTER_ALIGNMENT_MASK)
        - WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize
        == 0
        || (WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize
            & (((WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize + POINTER_ALIGNMENT_MASK)
                & !POINTER_ALIGNMENT_MASK)
                - WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize
                - 1))
            == 0
        || (((WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize + POINTER_ALIGNMENT_MASK)
            & !POINTER_ALIGNMENT_MASK)
            - WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as isize
            == SYSTEM_POINTER_SIZE as isize
            && (WasmTrustedInstanceData::OPTIONAL_PADDING_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    SYSTEM_POINTER_SIZE == 0
        || (WasmTrustedInstanceData::MEMORY0_START_OFFSET as i32 & (SYSTEM_POINTER_SIZE - 1)) == 0
        || (SYSTEM_POINTER_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::MEMORY0_START_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    SYSTEM_POINTER_SIZE == 0
        || (WasmTrustedInstanceData::MEMORY0_SIZE_OR_ADDRESS_OFFSET as i32 & (SYSTEM_POINTER_SIZE - 1)) == 0
        || (SYSTEM_POINTER_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::MEMORY0_SIZE_OR_ADDRESS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    SYSTEM_POINTER_SIZE == 0
        || (WasmTrustedInstanceData::JUMP_TABLE_START_OFFSET as i32 & (SYSTEM_POINTER_SIZE - 1)) == 0
        || (SYSTEM_POINTER_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::JUMP_TABLE_START_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    SYSTEM_POINTER_SIZE == 0
        || (WasmTrustedInstanceData::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET as i32 & (SYSTEM_POINTER_SIZE - 1)) == 0
        || (SYSTEM_POINTER_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    SYSTEM_POINTER_SIZE == 0
        || (WasmTrustedInstanceData::TIERING_BUDGET_ARRAY_OFFSET as i32 & (SYSTEM_POINTER_SIZE - 1)) == 0
        || (SYSTEM_POINTER_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::TIERING_BUDGET_ARRAY_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32 & (TAGGED_SIZE - 1))
                == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_DATA_SEGMENTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_DATA_SEGMENTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::ELEMENT_SEGMENTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::ELEMENT_SEGMENTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::INSTANCE_OBJECT_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::INSTANCE_OBJECT_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::MEMORY_OBJECTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::MEMORY_OBJECTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::TABLES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::TABLES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::FEEDBACK_VECTORS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::FEEDBACK_VECTORS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    TAGGED_SIZE == 0
        || (WasmTrustedInstanceData::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0
        || (TAGGED_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    UINT8_SIZE == 0
        || (WasmTrustedInstanceData::BREAK_ON_ENTRY_OFFSET as i32 & (UINT8_SIZE - 1)) == 0
        || (UINT8_SIZE == SYSTEM_POINTER_SIZE
            && (WasmTrustedInstanceData::BREAK_ON_ENTRY_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);
const _: () = assert!(
    ((WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize + POINTER_ALIGNMENT_MASK) & !POINTER_ALIGNMENT_MASK)
        - WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize
        == 0
        || (WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize
            & (((WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize + POINTER_ALIGNMENT_MASK)
                & !POINTER_ALIGNMENT_MASK)
                - WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize
                - 1))
            == 0
        || (((WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize + POINTER_ALIGNMENT_MASK)
            & !POINTER_ALIGNMENT_MASK)
            - WasmTrustedInstanceData::HEADER_PADDING_OFFSET as isize
            == SYSTEM_POINTER_SIZE as isize
            && (WasmTrustedInstanceData::HEADER_PADDING_OFFSET as i32 & (TAGGED_SIZE - 1)) == 0)
);

pub type WasmTrustedInstanceDataEnum = u32;
impl WasmTrustedInstanceData {
    pub const FIELD_LIST_START_OFFSET: WasmTrustedInstanceDataEnum = (size_of::<ExposedTrustedObject>() - 1) as u32;
    pub const PROTECTED_DISPATCH_TABLE0_OFFSET: WasmTrustedInstanceDataEnum = Self::FIELD_LIST_START_OFFSET + 1;
    pub const PROTECTED_DISPATCH_TABLE0_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_DISPATCH_TABLE0_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_DISPATCH_TABLE0_OFFSET_END + 1;
    pub const PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET_END + 1;
    pub const IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET: WasmTrustedInstanceDataEnum =
        Self::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET_END + 1;
    pub const IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const OPTIONAL_PADDING_OFFSET: WasmTrustedInstanceDataEnum =
        Self::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET_END + 1;
    pub const OPTIONAL_PADDING_OFFSET_END: WasmTrustedInstanceDataEnum = Self::OPTIONAL_PADDING_OFFSET
        .wrapping_add(
            (Self::OPTIONAL_PADDING_OFFSET.wrapping_add(POINTER_ALIGNMENT_MASK as u32)
                & !POINTER_ALIGNMENT_MASK as u32)
                .wrapping_sub(Self::OPTIONAL_PADDING_OFFSET),
        )
        .wrapping_sub(1);
    pub const MEMORY0_START_OFFSET: WasmTrustedInstanceDataEnum = Self::OPTIONAL_PADDING_OFFSET_END + 1;
    pub const MEMORY0_START_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::MEMORY0_START_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE as u32).wrapping_sub(1);
    pub const MEMORY0_SIZE_OR_ADDRESS_OFFSET: WasmTrustedInstanceDataEnum = Self::MEMORY0_START_OFFSET_END + 1;
    pub const MEMORY0_SIZE_OR_ADDRESS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::MEMORY0_SIZE_OR_ADDRESS_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE as u32).wrapping_sub(1);
    pub const JUMP_TABLE_START_OFFSET: WasmTrustedInstanceDataEnum = Self::MEMORY0_SIZE_OR_ADDRESS_OFFSET_END + 1;
    pub const JUMP_TABLE_START_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::JUMP_TABLE_START_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE as u32).wrapping_sub(1);
    pub const HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET: WasmTrustedInstanceDataEnum = Self::JUMP_TABLE_START_OFFSET_END + 1;
    pub const HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE as u32).wrapping_sub(1);
    pub const TIERING_BUDGET_ARRAY_OFFSET: WasmTrustedInstanceDataEnum =
        Self::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET_END + 1;
    pub const TIERING_BUDGET_ARRAY_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::TIERING_BUDGET_ARRAY_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET: WasmTrustedInstanceDataEnum =
        Self::TIERING_BUDGET_ARRAY_OFFSET_END + 1;
    pub const PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET_END + 1;
    pub const PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_DATA_SEGMENTS_OFFSET: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET_END + 1;
    pub const PROTECTED_DATA_SEGMENTS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_DATA_SEGMENTS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const ELEMENT_SEGMENTS_OFFSET: WasmTrustedInstanceDataEnum = Self::PROTECTED_DATA_SEGMENTS_OFFSET_END + 1;
    pub const ELEMENT_SEGMENTS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::ELEMENT_SEGMENTS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const INSTANCE_OBJECT_OFFSET: WasmTrustedInstanceDataEnum = Self::ELEMENT_SEGMENTS_OFFSET_END + 1;
    pub const INSTANCE_OBJECT_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::INSTANCE_OBJECT_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const NATIVE_CONTEXT_OFFSET: WasmTrustedInstanceDataEnum = Self::INSTANCE_OBJECT_OFFSET_END + 1;
    pub const NATIVE_CONTEXT_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::NATIVE_CONTEXT_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const MEMORY_OBJECTS_OFFSET: WasmTrustedInstanceDataEnum = Self::NATIVE_CONTEXT_OFFSET_END + 1;
    pub const MEMORY_OBJECTS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::MEMORY_OBJECTS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const UNTAGGED_GLOBALS_BUFFER_OFFSET: WasmTrustedInstanceDataEnum = Self::MEMORY_OBJECTS_OFFSET_END + 1;
    pub const UNTAGGED_GLOBALS_BUFFER_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::UNTAGGED_GLOBALS_BUFFER_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const TAGGED_GLOBALS_BUFFER_OFFSET: WasmTrustedInstanceDataEnum = Self::UNTAGGED_GLOBALS_BUFFER_OFFSET_END + 1;
    pub const TAGGED_GLOBALS_BUFFER_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::TAGGED_GLOBALS_BUFFER_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const TABLES_OFFSET: WasmTrustedInstanceDataEnum = Self::TAGGED_GLOBALS_BUFFER_OFFSET_END + 1;
    pub const TABLES_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::TABLES_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_DISPATCH_TABLES_OFFSET: WasmTrustedInstanceDataEnum = Self::TABLES_OFFSET_END + 1;
    pub const PROTECTED_DISPATCH_TABLES_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_DISPATCH_TABLES_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_TAGS_TABLE_OFFSET: WasmTrustedInstanceDataEnum = Self::PROTECTED_DISPATCH_TABLES_OFFSET_END + 1;
    pub const PROTECTED_TAGS_TABLE_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_TAGS_TABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const FUNC_REFS_OFFSET: WasmTrustedInstanceDataEnum = Self::PROTECTED_TAGS_TABLE_OFFSET_END + 1;
    pub const FUNC_REFS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::FUNC_REFS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const MANAGED_OBJECT_MAPS_OFFSET: WasmTrustedInstanceDataEnum = Self::FUNC_REFS_OFFSET_END + 1;
    pub const MANAGED_OBJECT_MAPS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::MANAGED_OBJECT_MAPS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const FEEDBACK_VECTORS_OFFSET: WasmTrustedInstanceDataEnum = Self::MANAGED_OBJECT_MAPS_OFFSET_END + 1;
    pub const FEEDBACK_VECTORS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::FEEDBACK_VECTORS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const WELL_KNOWN_IMPORTS_OFFSET: WasmTrustedInstanceDataEnum = Self::FEEDBACK_VECTORS_OFFSET_END + 1;
    pub const WELL_KNOWN_IMPORTS_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::WELL_KNOWN_IMPORTS_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const PROTECTED_MANAGED_NATIVE_MODULE_OFFSET: WasmTrustedInstanceDataEnum =
        Self::WELL_KNOWN_IMPORTS_OFFSET_END + 1;
    pub const PROTECTED_MANAGED_NATIVE_MODULE_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const BREAK_ON_ENTRY_OFFSET: WasmTrustedInstanceDataEnum = Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET_END + 1;
    pub const BREAK_ON_ENTRY_OFFSET_END: WasmTrustedInstanceDataEnum =
        Self::BREAK_ON_ENTRY_OFFSET.wrapping_add(UINT8_SIZE as u32).wrapping_sub(1);
    pub const HEADER_PADDING_OFFSET: WasmTrustedInstanceDataEnum = Self::BREAK_ON_ENTRY_OFFSET_END + 1;
    pub const HEADER_PADDING_OFFSET_END: WasmTrustedInstanceDataEnum = Self::HEADER_PADDING_OFFSET
        .wrapping_add(
            (Self::HEADER_PADDING_OFFSET.wrapping_add(POINTER_ALIGNMENT_MASK as u32) & !POINTER_ALIGNMENT_MASK as u32)
                .wrapping_sub(Self::HEADER_PADDING_OFFSET),
        )
        .wrapping_sub(1);
    pub const HEADER_SIZE: WasmTrustedInstanceDataEnum = Self::HEADER_PADDING_OFFSET_END + 1;
    pub const HEADER_SIZE_END: WasmTrustedInstanceDataEnum = Self::HEADER_SIZE.wrapping_add(0).wrapping_sub(1);
    pub const SIZE: WasmTrustedInstanceDataEnum = Self::HEADER_SIZE_END + 1;
    pub const SIZE_END: WasmTrustedInstanceDataEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

pub static TAGGED_FIELD_OFFSETS: rt::Const<array<u16, 13>> = rt::Const::new(array::<u16, 13> {
    __elems: [
        WasmTrustedInstanceData::INSTANCE_OBJECT_OFFSET as u16,
        WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as u16,
        WasmTrustedInstanceData::MEMORY_OBJECTS_OFFSET as u16,
        WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as u16,
        WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as u16,
        WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as u16,
        WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as u16,
        WasmTrustedInstanceData::TABLES_OFFSET as u16,
        WasmTrustedInstanceData::FUNC_REFS_OFFSET as u16,
        WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as u16,
        WasmTrustedInstanceData::FEEDBACK_VECTORS_OFFSET as u16,
        WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET as u16,
        WasmTrustedInstanceData::ELEMENT_SEGMENTS_OFFSET as u16,
    ],
});

pub static TAGGED_FIELD_NAMES: rt::Const<array<Ptr<i8>, 13>> = rt::Const::new(array::<Ptr<i8>, 13> {
    __elems: [
        Ptr::new(c"instance_object".as_ptr()),
        Ptr::new(c"native_context".as_ptr()),
        Ptr::new(c"memory_objects".as_ptr()),
        Ptr::new(c"untagged_globals_buffer".as_ptr()),
        Ptr::new(c"tagged_globals_buffer".as_ptr()),
        Ptr::new(c"imported_mutable_globals_buffers".as_ptr()),
        Ptr::new(c"imported_mutable_globals_offsets".as_ptr()),
        Ptr::new(c"tables".as_ptr()),
        Ptr::new(c"func_refs".as_ptr()),
        Ptr::new(c"managed_object_maps".as_ptr()),
        Ptr::new(c"feedback_vectors".as_ptr()),
        Ptr::new(c"well_known_imports".as_ptr()),
        Ptr::new(c"element_segments".as_ptr()),
    ],
});

pub static PROTECTED_FIELD_OFFSETS: rt::Const<array<u16, 8>> = rt::Const::new(array::<u16, 8> {
    __elems: [
        WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_DATA_SEGMENTS_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as u16,
        WasmTrustedInstanceData::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as u16,
    ],
});

pub static PROTECTED_FIELD_NAMES: rt::Const<array<Ptr<i8>, 8>> = rt::Const::new(array::<Ptr<i8>, 8> {
    __elems: [
        Ptr::new(c"memory_bases_and_sizes".as_ptr()),
        Ptr::new(c"shared_memory_backing_stores".as_ptr()),
        Ptr::new(c"data_segments".as_ptr()),
        Ptr::new(c"dispatch_table0".as_ptr()),
        Ptr::new(c"dispatch_tables".as_ptr()),
        Ptr::new(c"dispatch_table_for_imports".as_ptr()),
        Ptr::new(c"tags_table".as_ptr()),
        Ptr::new(c"managed_native_module".as_ptr()),
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInstanceObject {
    pub base: JSObject,
    pub trusted_data: TrustedPointerMember<WasmTrustedInstanceData>,
    pub module_object: TaggedMember<WasmModuleObject>,
    pub exports_object: TaggedMember<JSObject>,
}

rt::derives!(WasmInstanceObject, base: JSObject);

impl WasmInstanceObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTagObject {
    pub base: JSObject,
    pub tag: TaggedMember<HeapObject>,
    pub canonical_type_index: TaggedMember<Smi>,
    pub trusted_data: TrustedPointerMember<WasmTrustedInstanceData>,
}

rt::derives!(WasmTagObject, base: JSObject);

impl WasmTagObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

/// Off-heap data object owned by a WasmDispatchTable. Owns the {shared_ptr}s
/// which manage the lifetimes of the {WasmWrapperHandle}s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableData {
    pub wrappers: UnorderedMapWasmWrapperHandleSharedPtr,
}

impl WasmDispatchTableData {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrappers: UnorderedMapWasmWrapperHandleSharedPtr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.wrappers.destroy(); }
}

rt::forward!(WasmDispatchTableData as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTable {
    pub base: ExposedTrustedObject,
}

rt::derives!(WasmDispatchTable, base: ExposedTrustedObject);
const _: () = assert!(size_of::<WasmCodePointer>() == UINT32_SIZE as usize);
// Tagged fields must be tagged-size-aligned.
const _: () = assert!((WasmDispatchTable::PROTECTED_OFFHEAP_DATA_OFFSET & (TAGGED_SIZE - 1) as usize) == 0);
const _: () = assert!((WasmDispatchTable::ENTRIES_OFFSET & (TAGGED_SIZE - 1) as usize) == 0);
const _: () = assert!((WasmDispatchTable::ENTRY_SIZE & (TAGGED_SIZE - 1) as usize) == 0);
const _: () = assert!((WasmDispatchTable::IMPLICIT_ARG_BIAS & (TAGGED_SIZE - 1) as usize) == 0);

/// Indicate whether we are modifying an existing entry (for which we might
/// have to update the ref count), or if we are initializing a slot for the
/// first time (in which case we should not read the uninitialized memory).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NewOrExistingEntry {
    NewEntry,
    ExistingEntry,
}

impl WasmDispatchTable {
    pub const LENGTH_OFFSET: usize = size_of::<ExposedTrustedObject>();

    pub const CAPACITY_OFFSET: usize = Self::LENGTH_OFFSET + UINT32_SIZE as usize;

    pub const PROTECTED_OFFHEAP_DATA_OFFSET: usize = Self::CAPACITY_OFFSET + UINT32_SIZE as usize;

    pub const PROTECTED_USES_OFFSET: usize = Self::PROTECTED_OFFHEAP_DATA_OFFSET + TAGGED_SIZE as usize;

    pub const TABLE_TYPE_OFFSET: usize = Self::PROTECTED_USES_OFFSET + TAGGED_SIZE as usize;

    pub const PADDING_SIZE: usize = 0;

    pub const ENTRIES_OFFSET: usize = Self::TABLE_TYPE_OFFSET + UINT32_SIZE as usize + Self::PADDING_SIZE;

    // Entries consist of
    // - target (WasmCodePointer == entry in WasmCodePointerTable),

    // - function_index (uint32_t) (located in place of target pointer),

    /// - sig (canonical type index == uint32_t),
    /// - implicit_arg (protected pointer, tagged sized).
    pub const TARGET_BIAS: usize = 0;

    pub const SIG_BIAS: usize = Self::TARGET_BIAS + UINT32_SIZE as usize;

    pub const IMPLICIT_ARG_BIAS: usize = Self::SIG_BIAS + UINT32_SIZE as usize;

    pub const ENTRY_SIZE: usize = Self::IMPLICIT_ARG_BIAS + TAGGED_SIZE as usize;

    /// The total byte size must still fit in an integer.
    pub const MAX_LENGTH: i32 = ((MAX_INT as usize - Self::ENTRIES_OFFSET) / Self::ENTRY_SIZE) as i32;

    #[inline]
    // DCHECK_LE(length, MAX_LENGTH);
    pub unsafe fn size_for(length: i32) -> i32 {
        Self::ENTRIES_OFFSET.wrapping_add((length as usize).wrapping_mul(Self::ENTRY_SIZE)) as i32
    }

    #[inline]
    // DCHECK_LT(index, MAX_LENGTH);
    pub unsafe fn offset_of(index: i32) -> i32 { Self::size_for(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableForImports {
    pub base: TrustedObject,
}

rt::derives!(WasmDispatchTableForImports, base: TrustedObject);
const _: () = assert!(size_of::<WasmCodePointer>() == UINT32_SIZE as usize);
// Tagged fields must be tagged-size-aligned.
const _: () = assert!((WasmDispatchTableForImports::PROTECTED_OFFHEAP_DATA_OFFSET & (TAGGED_SIZE - 1) as usize) == 0);
const _: () = assert!((WasmDispatchTableForImports::ENTRIES_OFFSET & (TAGGED_SIZE - 1) as usize) == 0);
const _: () = assert!((WasmDispatchTableForImports::ENTRY_SIZE & (TAGGED_SIZE - 1) as usize) == 0);
const _: () = assert!((WasmDispatchTableForImports::IMPLICIT_ARG_BIAS & (TAGGED_SIZE - 1) as usize) == 0);

impl WasmDispatchTableForImports {
    pub const LENGTH_OFFSET: usize = size_of::<TrustedObject>();

    pub const PADDING_SIZE: usize = 0;

    pub const PROTECTED_OFFHEAP_DATA_OFFSET: usize = Self::LENGTH_OFFSET + UINT32_SIZE as usize + Self::PADDING_SIZE;

    pub const ENTRIES_OFFSET: usize = Self::PROTECTED_OFFHEAP_DATA_OFFSET + TAGGED_SIZE as usize;

    // Entries consist of
    // - target (WasmCodePointer == entry in WasmCodePointerTable),

    // - function_index (uint32_t) (located in place of target pointer),

    /// - implicit_arg (protected pointer, tagged sized).
    pub const TARGET_BIAS: usize = 0;

    pub const ENTRY_PADDING_SIZE: usize = 0;

    pub const IMPLICIT_ARG_BIAS: usize = Self::TARGET_BIAS + Self::ENTRY_PADDING_SIZE + UINT32_SIZE as usize;

    pub const ENTRY_SIZE: usize = Self::IMPLICIT_ARG_BIAS + TAGGED_SIZE as usize;

    /// The total byte size must still fit in an integer.
    pub const MAX_LENGTH: i32 = ((MAX_INT as usize - Self::ENTRIES_OFFSET) / Self::ENTRY_SIZE) as i32;

    #[inline]
    // DCHECK_LE(length, MAX_LENGTH);
    pub unsafe fn size_for(length: i32) -> i32 {
        Self::ENTRIES_OFFSET.wrapping_add((length as usize).wrapping_mul(Self::ENTRY_SIZE)) as i32
    }

    #[inline]
    // DCHECK_LT(index, MAX_LENGTH);
    pub unsafe fn offset_of(index: i32) -> i32 { Self::size_for(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExceptionPackage {
    pub base: JSObject,
}

rt::derives!(WasmExceptionPackage, base: JSObject);

/// In-object fields.
pub type WasmExceptionPackageEnum = u32;
impl WasmExceptionPackage {
    pub const TAG_INDEX: WasmExceptionPackageEnum = 0;
    pub const VALUES_INDEX: WasmExceptionPackageEnum = 1;
    pub const IN_OBJECT_FIELD_COUNT: WasmExceptionPackageEnum = 2;

    pub const SIZE: i32 = JSObject::HEADER_SIZE + TAGGED_SIZE * Self::IN_OBJECT_FIELD_COUNT as i32;
}

/// A Wasm function that is wrapped and exported to JavaScript.
/// Representation of WebAssembly.Function JavaScript-level object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunction {
    pub base: JSFunction,
}

rt::derives!(WasmExportedFunction, base: JSFunction);

/// An external function exposed to Wasm via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunction {
    pub base: JSFunction,
}

rt::derives!(WasmCapiFunction, base: JSFunction);

/// Any external function that can be imported/exported in modules. This abstract
/// class just dispatches to the following concrete classes:
///  - {WasmExportedFunction}: A proper Wasm function exported from a module.
///  - {WasmCapiFunction}: A function constructed via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternalFunction {
    pub base: JSFunction,
}

rt::derives!(WasmExternalFunction, base: JSFunction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionData {
    pub base: ExposedTrustedObject,
    pub func_ref: TaggedMember<WasmFuncRef>,
    pub js_promise_flags: TaggedMember<Smi>,
    pub protected_internal: TaggedMember<WasmInternalFunction, TrustedSpaceCompressionScheme>,
}

rt::derives!(WasmFunctionData, base: ExposedTrustedObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunctionData {
    pub base: WasmFunctionData,
    pub protected_instance_data: TaggedMember<WasmTrustedInstanceData, TrustedSpaceCompressionScheme>,
    pub function_index: TaggedMember<Smi>,
    pub wrapper_budget: TaggedMember<Cell>,
    pub packed_args_size: TaggedMember<Smi>,
    pub c_wrapper_code: CodePointerMember,
}

rt::derives!(WasmExportedFunctionData, base: WasmFunctionData);

impl WasmExportedFunctionData {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportData {
    pub base: TrustedObject,
    pub protected_importing_instance_data: TaggedMember<WasmTrustedInstanceData, TrustedSpaceCompressionScheme>,
    pub native_context: TaggedMember<NativeContext>,
    pub callable: TaggedMember<Union<JSReceiver, Undefined>>,
    pub wrapper_budget: TaggedMember<Cell>,
    pub sig: UnalignedValueMember<usize, 8>,
    pub bit_field: u32,
}

rt::derives!(WasmImportData, base: TrustedObject);

impl WasmImportData {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunction {
    pub base: ExposedTrustedObject,
    pub protected_implicit_arg:
        TaggedMember<Union<WasmTrustedInstanceData, WasmImportData>, TrustedSpaceCompressionScheme>,
    pub external: TaggedMember<Union<JSFunction, Undefined>>,
    pub function_index: TaggedMember<Smi>,
    pub call_target: WasmCodePointer,
    pub sig: UnalignedValueMember<usize, 8>,
}

rt::derives!(WasmInternalFunction, base: ExposedTrustedObject);

impl WasmInternalFunction {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRef {
    pub base: HeapObject,
    pub trusted_internal: TrustedPointerMember<WasmInternalFunction>,
}

rt::derives!(WasmFuncRef, base: HeapObject);

impl WasmFuncRef {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunctionData {
    pub base: WasmFunctionData,
    pub embedder_data: TaggedMember<CppGCManagedBase>,
}

rt::derives!(WasmCapiFunctionData, base: WasmFunctionData);

impl WasmCapiFunctionData {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmResumeData {
    pub base: HeapObject,
    pub trusted_suspender: TrustedPointerMember<WasmSuspenderObject>,
    pub on_resume: TaggedMember<Smi>,
}

rt::derives!(WasmResumeData, base: HeapObject);

impl WasmResumeData {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmScript {
    pub _empty: u8,
}

impl WasmScript {
    /// Position used for storing "on entry" breakpoints (a.k.a. instrumentation
    /// breakpoints). This would be an illegal position for any other breakpoint.
    pub const ON_ENTRY_BREAKPOINT_POSITION: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExceptionTag {
    pub base: Struct,
    pub index: TaggedMember<Smi>,
}

rt::derives!(WasmExceptionTag, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeInfo {
    pub base: HeapObject,
    pub canonical_type: u32,
    pub canonical_element_type: u32,
    pub supertypes_length: TaggedMember<Smi>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(WasmTypeInfo, base: HeapObject);

impl WasmTypeInfo {
    #[inline]
    pub unsafe fn supertypes(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn supertypes_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    pub const SUPERTYPES_OFFSET: i32 = offset_of!(Self, flexible_array_member_data) as i32;

    #[inline]
    pub unsafe fn size_for(supertypes_length: i32) -> i32 {
        Self::SUPERTYPES_OFFSET.wrapping_add(supertypes_length.wrapping_mul(TAGGED_SIZE))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmObject {
    pub base: JSReceiver,
}

rt::derives!(WasmObject, base: JSReceiver);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStruct {
    pub base: WasmObject,
}

rt::derives!(WasmStruct, base: WasmObject);

impl WasmStruct {
    pub unsafe fn gc_safe_type_raw(p0: Tagged<Map>) -> *const CanonicalStructType { Self::gc_safe_type(p0).raw() }

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    #[inline]
    pub unsafe fn size(type_: Ptr<StructType>) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        rt::dcheck!(StructTypeBase::total_fields_size(&*type_) <= (Smi::MAX_VALUE - Self::HEADER_SIZE) as u32);
        // DCHECK_IMPLIES(v8_flags.wasm_merged_descriptors, !type->is_descriptor());
        Self::HEADER_SIZE
            .wrapping_add(type_.total_fields_size() as i32)
            .max(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn size_canonical_struct_type(type_: Ptr<CanonicalStructType>) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        rt::dcheck!(StructTypeBase::total_fields_size(&*type_) <= (Smi::MAX_VALUE - Self::HEADER_SIZE) as u32);
        // DCHECK_IMPLIES(v8_flags.wasm_merged_descriptors, !type->is_descriptor());
        Self::HEADER_SIZE
            .wrapping_add(type_.total_fields_size() as i32)
            .max(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMap {
    pub base: Map,
    pub js_wrapper: TaggedMember<Union<WasmCustomMapWrapper, Null>>,
    /// To save memory, we could store the NativeContext in the {js_wrapper} field
    /// before allocating the wrapper, but that would make checking for the
    /// wrapper's presence more expensive.
    /// We currently also need the NC for prototype chain validity cells.
    /// TODO(jkummerow): Find a more elegant solution.
    pub native_context_for_wrapper: TaggedMember<NativeContext>,
}

rt::derives!(WasmCustomMap, base: Map);

impl WasmCustomMap {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

impl WasmStruct {
    /// Useful for both WasmStruct and WasmCustomMap; {type} distinguishes.
    #[inline]
    pub unsafe fn field_offset(type_: Ptr<StructType>, field_index: i32) -> i32 {
        let header_size: i32 = if type_.is_descriptor() && V8_FLAGS.wasm_merged_descriptors.to_value() {
            WasmCustomMap::HEADER_SIZE
        } else {
            Self::HEADER_SIZE
        };
        header_size.wrapping_add(type_.field_offset(field_index as u32) as i32)
    }
}

impl WasmCustomMap {
    #[inline]
    pub unsafe fn size(type_: Ptr<StructType>) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        const { assert!(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE <= Self::HEADER_SIZE) };
        rt::dcheck!(StructTypeBase::total_fields_size(&*type_) <= (Smi::MAX_VALUE - Self::HEADER_SIZE) as u32);
        rt::dcheck!(StructTypeBase::is_descriptor(&*type_));
        Self::HEADER_SIZE.wrapping_add(type_.total_fields_size() as i32)
    }

    #[inline]
    pub unsafe fn size_canonical_struct_type(type_: Ptr<CanonicalStructType>) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        const { assert!(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE <= Self::HEADER_SIZE) };
        rt::dcheck!(StructTypeBase::total_fields_size(&*type_) <= (Smi::MAX_VALUE - Self::HEADER_SIZE) as u32);
        rt::dcheck!(StructTypeBase::is_descriptor(&*type_));
        Self::HEADER_SIZE.wrapping_add(type_.total_fields_size() as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMapWrapper {
    pub base: JSObject,
    pub wrapped: TaggedMember<WasmCustomMap>,
}

rt::derives!(WasmCustomMapWrapper, base: JSObject);

impl WasmCustomMapWrapper {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArray {
    pub base: WasmObject,
    pub length: u32,
}

rt::derives!(WasmArray, base: WasmObject);

impl WasmArray {
    #[inline]
    pub unsafe fn max_length(type_: Ptr<ArrayType>) -> i32 {
        Self::max_length_u32(type_.element_type().value_kind_size() as u32)
    }

    /// Unshared WasmArrays have a 12-byte header (when TAGGED_SIZE == 4). Shared
    /// WasmArrays are allocated with 8-byte alignment (`DoubleAligned`, which is
    /// also the only alignment supported by Large Object Space) and pad their
    /// header to a multiple of 8 bytes (`DOUBLE_SIZE`, i.e. 16 bytes when
    /// TAGGED_SIZE == 4), so that their elements are 8-byte aligned as required
    /// for atomic 8-byte-wide accesses on some platforms.
    #[inline]
    pub unsafe fn header_size_with_is_shared(is_shared: SharedFlag) -> i32 {
        (if *is_shared.to_ref() {
            round_up_value_i32(size_of::<Self>() as i32, DOUBLE_SIZE as isize) as usize
        } else {
            size_of::<Self>()
        }) as i32
    }

    #[inline]
    pub unsafe fn max_length_u32(element_size_bytes: u32) -> i32 {
        // The total object size must fit into a Smi, for filler objects. To make
        // the behavior of Wasm programs independent from the Smi configuration,
        // we hard-code the smaller of the two supported ranges. We use the larger
        // shared header size so that the maximum length is independent of
        // sharedness.
        round_down_with_isize_u32(
            rt::div(
                (PlatformSmiTagging::SMI_MAX_VALUE as i32)
                    .wrapping_sub(Self::header_size_with_is_shared(SharedFlag::new(true))) as u32,
                element_size_bytes,
            ),
            TAGGED_SIZE as isize,
        ) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspenderObject {
    pub base: ExposedTrustedObject,
    pub stack: UnalignedValueMember<usize, 8>,
    pub parent: TaggedMember<WasmSuspenderObject, TrustedSpaceCompressionScheme>,
    pub promise: TaggedMember<Union<JSPromise, Undefined>>,
    pub resume: TaggedMember<JSObjectOrUndefined>,
    pub reject: TaggedMember<JSObjectOrUndefined>,
}

rt::derives!(WasmSuspenderObject, base: ExposedTrustedObject);

impl WasmSuspenderObject {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspendingObject {
    pub base: JSObject,
    pub callable: TaggedMember<JSReceiver>,
}

rt::derives!(WasmSuspendingObject, base: JSObject);

impl WasmSuspendingObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmContinuationObject {
    pub base: HeapObject,
    pub stack_obj: TaggedMember<WasmStackObject>,
}

rt::derives!(WasmContinuationObject, base: HeapObject);

impl WasmContinuationObject {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObject {
    pub base: HeapObject,
    pub stack: ExternalPointerMember,
}

rt::derives!(WasmStackObject, base: HeapObject);

impl WasmStackObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFastApiCallData {
    pub base: HeapObject,
    pub signature: TaggedMember<HeapObject>,
    pub callback_data: TaggedMember<Object>,
    pub cached_map: TaggedMember<Union<Null, Weak<Map>>>,
}

rt::derives!(WasmFastApiCallData, base: HeapObject);

impl WasmFastApiCallData {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIter {
    pub base: HeapObject,
    pub string: TaggedMember<String>,
    pub offset: u32,
}

rt::derives!(WasmStringViewIter, base: HeapObject);

impl WasmStringViewIter {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNull {
    pub base: HeapObject,
}

rt::derives!(WasmNull, base: HeapObject);
// Inaccessible region should be a multiple of page size.
const _: () = assert!(WasmNull::SIZE % MINIMUM_OS_PAGE_SIZE == 0);

impl WasmNull {
    /// TODO(manoskouk): Make it smaller if able and needed.
    pub const SIZE: i32 = 64 * KB;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnshareStringsMode {
    KeepSharedStrings = 0,
    UnshareStrings = 1,
}

impl WasmModuleObject {
    /// WasmModuleObject
    #[inline]
    pub unsafe fn managed_native_module(&self) -> Tagged<CppGCManaged<NativeModule>> {
        self.managed_native_module.load()
    }

    #[inline]
    pub unsafe fn set_managed_native_module(&self, value: Tagged<CppGCManaged<NativeModule>>, mode: WriteBarrierMode) {
        self.managed_native_module.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn script(&self) -> Tagged<Script> { self.script.load() }

    #[inline]
    pub unsafe fn set_script(&self, value: Tagged<Script>, mode: WriteBarrierMode) {
        self.script.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn native_module(&self) -> CppGCManagedPtr<NativeModule> {
        self.managed_native_module().ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>()
    }
}

impl WasmMemoryObject {
    /// WasmMemoryObject
    #[inline]
    pub unsafe fn array_buffer(&self) -> TaggedUnion<Union<JSArrayBuffer, Undefined>> { self.array_buffer.load_2() }

    #[inline]
    pub unsafe fn set_array_buffer(&self, value: TaggedUnion<Union<JSArrayBuffer, Undefined>>, mode: WriteBarrierMode) {
        self.array_buffer.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn managed_backing_store(&self) -> Tagged<CppGCManaged<BackingStore>> {
        self.managed_backing_store.load()
    }

    #[inline]
    pub unsafe fn set_managed_backing_store(&self, value: Tagged<CppGCManaged<BackingStore>>, mode: WriteBarrierMode) {
        self.managed_backing_store.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn maximum_pages(&self) -> i32 { self.maximum_pages.load_smi().value() }

    #[inline]
    pub unsafe fn set_maximum_pages(&self, value: i32) {
        self.maximum_pages.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn instances(&self) -> Tagged<WeakArrayList> { self.instances.load() }

    #[inline]
    pub unsafe fn set_instances(&self, value: Tagged<WeakArrayList>, mode: WriteBarrierMode) {
        self.instances.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn address_type(&self) -> AddressType { AddressType::from_raw(self.address_type) }

    #[inline]
    pub unsafe fn set_address_type(&self, value: AddressType) { self.m().address_type = value as u8; }

    #[inline]
    pub unsafe fn backing_store(&self) -> CppGCManagedPtr<BackingStore> {
        self.managed_backing_store().ptr::<{ TypeIdForManaged::<BackingStore>::VALUE as u32 }>()
    }
}

impl WasmGlobalObject {
    /// WasmGlobalObject
    #[inline]
    pub unsafe fn buffer(&self) -> TaggedUnion<Union<ByteArray, FixedArray>> { self.buffer.load_2() }

    #[inline]
    pub unsafe fn set_buffer(&self, value: TaggedUnion<Union<ByteArray, FixedArray>>, mode: WriteBarrierMode) {
        self.buffer.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn raw_type(&self) -> i32 { self.raw_type.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_type(&self, value: i32) {
        self.raw_type.store_smi(self.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn offset(&self) -> i32 { self.offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_offset(&self, value: i32) {
        self.offset.store_smi(self.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn is_mutable(&self) -> i32 { self.is_mutable.load_smi().value() }

    #[inline]
    pub unsafe fn set_is_mutable(&self, value: i32) {
        self.is_mutable.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn trusted_data(&self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        self.trusted_data.load_2::<{ WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(&self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        self.trusted_data.store::<_, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            self.base.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_trusted_data(&self) -> bool { !self.trusted_data.is_empty() }

    #[inline]
    pub unsafe fn clear_trusted_data(&self) { self.trusted_data.clear(self.base.base.base.p()); }

    #[inline]
    pub unsafe fn unsafe_type(&self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::from_raw_bit_field(self.raw_type() as u32);
        sbxcheck!(type_.is_valid(), c"type.is_valid()");
        type_
    }

    #[inline]
    pub unsafe fn set_unsafe_type(&self, value: ValueType) { self.set_raw_type(value.raw_bit_field() as i32); }

    #[inline]
    // DCHECK(unsafe_type().is_numeric());
    // DCHECK_EQ(unsafe_type().numeric_kind(), wasm::NumericKind::kI32);
    pub unsafe fn get_i32(&self) -> i32 { read_unaligned_value(self.storage()) }

    #[inline]
    // DCHECK(unsafe_type().is_numeric());
    // DCHECK_EQ(unsafe_type().numeric_kind(), wasm::NumericKind::I64);
    pub unsafe fn get_i64(&self) -> isize { read_unaligned_value(self.storage()) }

    #[inline]
    // DCHECK(unsafe_type().is_numeric());
    // DCHECK_EQ(unsafe_type().numeric_kind(), wasm::NumericKind::F32);
    pub unsafe fn get_f32(&self) -> f32 { read_unaligned_value(self.storage()) }

    #[inline]
    // DCHECK(unsafe_type().is_numeric());
    // DCHECK_EQ(unsafe_type().numeric_kind(), wasm::NumericKind::F64);
    pub unsafe fn get_f64(&self) -> f64 { read_unaligned_value(self.storage()) }

    #[inline]
    pub unsafe fn get_s128_raw_bytes(&self) -> Ptr<u8> { Ptr::new(self.storage() as *mut u8) }

    #[inline]
    pub unsafe fn get_ref(&self) -> DirectHandle<Object, Handle<Object>> {
        // We use this getter for externref, funcref, and stringref.
        rt::dcheck!(self.unsafe_type().base.is_ref());
        direct_handle_tagged(CompressedObjectSlot::new(self.storage()).load(), Isolate::Current())
    }

    #[inline]
    pub unsafe fn set_i32(&self, value: i32) {
        rt::dcheck!(self.unsafe_type().base.is_numeric());
        rt::dcheck!(self.unsafe_type().base.numeric_kind() == numeric_kind::I32);
        write_unaligned_value(self.storage(), value);
    }

    #[inline]
    pub unsafe fn set_i64(&self, value: isize) {
        rt::dcheck!(self.unsafe_type().base.is_numeric());
        rt::dcheck!(self.unsafe_type().base.numeric_kind() == numeric_kind::I64);
        write_unaligned_value(self.storage(), value);
    }

    #[inline]
    pub unsafe fn set_f32(&self, value: f32) {
        rt::dcheck!(self.unsafe_type().base.is_numeric());
        rt::dcheck!(self.unsafe_type().base.numeric_kind() == numeric_kind::F32);
        write_unaligned_value(self.storage(), value);
    }

    #[inline]
    pub unsafe fn set_f64(&self, value: f64) {
        rt::dcheck!(self.unsafe_type().base.is_numeric());
        rt::dcheck!(self.unsafe_type().base.numeric_kind() == numeric_kind::F64);
        write_unaligned_value(self.storage(), value);
    }

    /// {value} must be an object in Wasm representation.
    #[inline]
    pub unsafe fn set_ref(&self, value: DirectHandle<Object, Handle<Object>>) {
        rt::dcheck!(self.unsafe_type().base.is_ref());
        let slot = CompressedMaybeObjectSlot::new(self.storage());
        // Use relaxed store (like `FixedArray::set`) to avoid races with concurrent
        // marking.
        slot.relaxed_store(TaggedUnion::from_tagged_object(value.deref_object()));
        WriteBarrier::for_value_object(
            self.buffer().base,
            slot,
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns a raw pointer into the buffer where this global's value is stored.
    #[inline]
    pub unsafe fn storage(&self) -> usize {
        // Quick verification that the returned pointer is within the buffer's data.
        // DCHECK_LE(unsafe_type().is_ref() ? FixedArray::OffsetOfElementAt(0) : ByteArray::OffsetOfElementAt(0),
        //     offset() + HEAP_OBJECT_TAG);
        rt::dcheck!(
            self.offset().wrapping_add(HEAP_OBJECT_TAG).wrapping_add(self.unsafe_type().base.value_kind_size() as i32)
                <= self.buffer().base.arrow().size()
        );
        self.buffer().base.ptr().wrapping_add(self.offset() as usize)
    }
}

impl WasmTrustedInstanceData {
    // WasmTrustedInstanceData

    #[inline]
    pub unsafe fn set_memory0_start(&self, value: Ptr<u8>) {
        // WasmTrustedInstanceData

        write_maybe_unaligned_value(
            self.ptr().wrapping_add(Self::MEMORY0_START_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    /// For unshared memory, stores the byte size directly. For shared memory,
    /// stores the address of the atomic byte length (std::atomic<size_t>*).
    #[inline]
    pub unsafe fn set_memory0_size_or_address(&self, value: usize) {
        write_maybe_unaligned_value(
            self.ptr()
                .wrapping_add(Self::MEMORY0_SIZE_OR_ADDRESS_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn managed_native_module(&self) -> Tagged<TrustedManaged<NativeModule>> {
        self.read_protected_pointer_field::<TrustedManaged<NativeModule>>(
            Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_managed_native_module(
        &self,
        value: Tagged<TrustedManaged<NativeModule>>,
        mode: WriteBarrierMode,
    ) {
        self.write_protected_pointer_field(
            Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32,
            Tagged::from_tagged(value),
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    /// `imported_mutable_globals_buffers`: Stores (per imported mutable global)
    /// the `FixedArray` (for ref-typed globals) or `ByteArray` (non-ref) that
    /// stores the global's value (similar to `WasmGlobalObject::buffer`).
    /// TODO(clemensb): Merge this with `imported_mutable_globals_offsets` into a
    /// single data structure (for faster access).
    #[inline]
    pub unsafe fn imported_mutable_globals_buffers(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 16>>::load::<_, 16>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_buffers(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 16>>::store::<16>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32),
            value,
            mode,
        );
    }

    /// `imported_mutable_globals`: Stores the offset of the global's value in the
    /// buffer stored in `imported_mutable_globals_buffers` (similar to
    /// `WasmGlobalObject::offset`).
    /// This offset is shifted and scaled to be used in generated code as a direct
    /// offset from the buffer's (tagged, uncompressed) pointer.
    #[inline]
    pub unsafe fn imported_mutable_globals_offsets(&self) -> Tagged<FixedUInt32Array> {
        <TaggedField<FixedUInt32Array, 20>>::load::<_, 20>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_offsets(&self, value: Tagged<FixedUInt32Array>, mode: WriteBarrierMode) {
        <TaggedField<FixedUInt32Array, 20>>::store::<20>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_jump_table_start(&self, value: usize) {
        write_maybe_unaligned_value(
            self.ptr().wrapping_add(Self::JUMP_TABLE_START_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_hook_on_function_call_address(&self, value: usize) {
        write_maybe_unaligned_value(
            self.ptr()
                .wrapping_add(Self::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_tiering_budget_array(&self, value: Ptr<atomic<u32, __atomic_base<u32>>>) {
        write_maybe_unaligned_value(
            self.ptr().wrapping_add(Self::TIERING_BUDGET_ARRAY_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn tiering_budget_array(&self) -> Ptr<atomic<u32, __atomic_base<u32>>> {
        read_maybe_unaligned_value(
            self.ptr().wrapping_add(Self::TIERING_BUDGET_ARRAY_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize),
        )
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn memory_bases_and_sizes(&self) -> Tagged<TrustedFixedAddressArray> {
        self.read_protected_pointer_field::<TrustedFixedAddressArray>(
            Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_memory_bases_and_sizes(&self, value: Tagged<TrustedFixedAddressArray>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(
            Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            Tagged::from_tagged(value),
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    /// Indexed by memory index: holds a TrustedManaged<BackingStore> for each
    /// shared memory (and Smi::zero() for non-shared memories) to keep the
    /// BackingStore and its atomic byte_length (referenced by
    /// memory0_size_or_address and memory_bases_and_sizes) alive from trusted
    /// space. Empty if the module has no shared memories.
    #[inline]
    pub unsafe fn set_shared_memory_backing_stores(&self, value: Tagged<ProtectedFixedArray>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(
            Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32,
            Tagged::from_tagged(value),
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn shared_memory_backing_stores(&self) -> Tagged<ProtectedFixedArray> {
        self.read_protected_pointer_field::<ProtectedFixedArray>(
            Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32,
        )
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn data_segments(&self) -> Tagged<TrustedPodArray<WireBytesRef>> {
        self.read_protected_pointer_field::<TrustedPodArray<WireBytesRef>>(Self::PROTECTED_DATA_SEGMENTS_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn set_data_segments(&self, value: Tagged<TrustedPodArray<WireBytesRef>>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(Self::PROTECTED_DATA_SEGMENTS_OFFSET as i32, Tagged::from_tagged(value));
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_DATA_SEGMENTS_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn element_segments(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 76>>::load::<_, 76>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_element_segments(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 76>>::store::<76>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::ELEMENT_SEGMENTS_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_break_on_entry(&self, value: u8) {
        write_maybe_unaligned_value(
            self.ptr().wrapping_add(Self::BREAK_ON_ENTRY_OFFSET as usize).wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn has_instance_object(&self) -> bool {
        let value = <TaggedField<Object, 80>>::load::<TaggedObject, 80>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        );
        !is_undefined_object(value)
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn instance_object(&self) -> Tagged<WasmInstanceObject> {
        <TaggedField<WasmInstanceObject, 80>>::load::<_, 80>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_instance_object(&self, value: Tagged<WasmInstanceObject>, mode: WriteBarrierMode) {
        <TaggedField<WasmInstanceObject, 80>>::store::<80>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::INSTANCE_OBJECT_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> {
        <TaggedField<NativeContext, 84>>::load::<_, 84>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_native_context(&self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        <TaggedField<NativeContext, 84>>::store::<84>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::NATIVE_CONTEXT_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn memory_objects(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 88>>::load::<_, 88>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_memory_objects(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 88>>::store::<88>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::MEMORY_OBJECTS_OFFSET as i32),
            value,
            mode,
        );
    }

    /// `untagged_globals_buffer`: Storage for non-ref globals.
    #[inline]
    pub unsafe fn set_untagged_globals_buffer(&self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        <TaggedField<ByteArray, 92>>::store::<92>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn untagged_globals_buffer(&self) -> Tagged<ByteArray> {
        <TaggedField<ByteArray, 92>>::load::<_, 92>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    /// `tagged_globals_buffer`: Storage for ref-typed globals.
    #[inline]
    pub unsafe fn set_tagged_globals_buffer(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 96>>::store::<96>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::TAGGED_GLOBALS_BUFFER_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tagged_globals_buffer(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 96>>::load::<_, 96>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    /// tables: FixedArray of WasmTableObject.
    #[inline]
    pub unsafe fn set_tables(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 100>>::store::<100>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::TABLES_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tables(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 100>>::load::<_, 100>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn dispatch_table0(&self) -> Tagged<WasmDispatchTable> {
        self.read_protected_pointer_field::<WasmDispatchTable>(Self::PROTECTED_DISPATCH_TABLE0_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn set_dispatch_table0(&self, value: Tagged<WasmDispatchTable>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(Self::PROTECTED_DISPATCH_TABLE0_OFFSET as i32, Tagged::from_tagged(value));
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_DISPATCH_TABLE0_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn dispatch_tables(&self) -> Tagged<ProtectedFixedArray> {
        self.read_protected_pointer_field::<ProtectedFixedArray>(Self::PROTECTED_DISPATCH_TABLES_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn set_dispatch_tables(&self, value: Tagged<ProtectedFixedArray>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(Self::PROTECTED_DISPATCH_TABLES_OFFSET as i32, Tagged::from_tagged(value));
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_DISPATCH_TABLES_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn dispatch_table_for_imports(&self) -> Tagged<WasmDispatchTableForImports> {
        self.read_protected_pointer_field::<WasmDispatchTableForImports>(
            Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table_for_imports(
        &self,
        value: Tagged<WasmDispatchTableForImports>,
        mode: WriteBarrierMode,
    ) {
        self.write_protected_pointer_field(
            Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32,
            Tagged::from_tagged(value),
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_tags_table(&self) -> bool {
        !self.is_protected_pointer_field_empty(Self::PROTECTED_TAGS_TABLE_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn set_tags_table(&self, value: Tagged<TrustedFixedArray>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(Self::PROTECTED_TAGS_TABLE_OFFSET as i32, Tagged::from_tagged(value));
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_TAGS_TABLE_OFFSET as i32),
            Tagged::from_tagged(value),
            mode,
        );
    }

    #[inline]
    // DCHECK(has##name());
    pub unsafe fn tags_table(&self) -> Tagged<TrustedFixedArray> {
        self.read_protected_pointer_field::<TrustedFixedArray>(Self::PROTECTED_TAGS_TABLE_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn func_refs(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 112>>::load::<_, 112>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_func_refs(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 112>>::store::<112>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::FUNC_REFS_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_object_maps(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 116>>::load::<_, 116>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_managed_object_maps(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 116>>::store::<116>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::MANAGED_OBJECT_MAPS_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn feedback_vectors(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 120>>::load::<_, 120>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_feedback_vectors(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 120>>::store::<120>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::FEEDBACK_VECTORS_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_well_known_imports(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 124>>::store::<124>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            Tagged::from_ptr(self.p()).base,
            Tagged::from_ptr(self.p()).raw_maybe_weak_field(Self::WELL_KNOWN_IMPORTS_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn well_known_imports(&self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 124>>::load::<_, 124>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn memory_object(&self, memory_index: i32) -> Tagged<WasmMemoryObject> {
        cast::<WasmMemoryObject, Object, _, _>(self.memory_objects().get(memory_index as u32))
    }

    #[inline]
    pub unsafe fn memory_base(&self, memory_index: u32) -> Ptr<u8> {
        let bases_and_sizes_length = *Ptr::to(&mut self.memory_bases_and_sizes().length()).value_move();
        sbxcheck_eq!(bases_and_sizes_length % 2, 0, c"bases_and_sizes_length % 2u == 0u");
        sbxcheck_lt!(memory_index, bases_and_sizes_length / 2, c"memory_index < bases_and_sizes_length / 2u");
        // DCHECK_EQ(memory0_start(), reinterpret_cast<uint8_t*>(memory_bases_and_sizes()->get(0)));
        Ptr::new(self.memory_bases_and_sizes().get(2u32.wrapping_mul(memory_index)) as *mut u8)
    }

    #[inline]
    pub unsafe fn memory_size(&self, memory_index: u32) -> usize {
        let bases_and_sizes_length = *Ptr::to(&mut self.memory_bases_and_sizes().length()).value_move();
        sbxcheck_eq!(bases_and_sizes_length % 2, 0, c"bases_and_sizes_length % 2u == 0u");
        sbxcheck_lt!(memory_index, bases_and_sizes_length / 2, c"memory_index < bases_and_sizes_length / 2u");
        // DCHECK_EQ(memory0_size_or_address(), memory_bases_and_sizes()->get(1));
        let size_or_address = self.memory_bases_and_sizes().get(2u32.wrapping_mul(memory_index).wrapping_add(1));
        if *self.module().memories.index(memory_index as usize).is_shared.to_ref() {
            if size_or_address == NULL_ADDRESS {
                return 0;
            }
            return Ptr::new(size_or_address as *mut atomic<usize, __atomic_base<usize>>).load(MEMORY_ORDER_SEQ_CST);
        }
        size_or_address
    }

    #[inline]
    pub unsafe fn native_module(&self) -> Ptr<NativeModule> { self.managed_native_module().unsafe_raw() }

    #[inline]
    pub unsafe fn module_object(&self) -> Tagged<WasmModuleObject> { self.instance_object().module_object() }

    #[inline]
    pub unsafe fn module(&self) -> Ptr<WasmModule> { self.native_module().module() }

    #[inline]
    pub unsafe fn dispatch_table(&self, i: u32) -> Tagged<WasmDispatchTable> {
        if i == 0 {
            return self.dispatch_table0();
        }
        trusted_cast::<WasmDispatchTable, Union<Smi, TrustedObject>, _, _>(self.dispatch_tables().get(i))
    }
}

impl WasmInstanceObject {
    /// WasmInstanceObject
    #[inline]
    pub unsafe fn trusted_data(&self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        self.trusted_data.load_2::<{ WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(&self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        self.trusted_data.store::<_, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            self.base.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn trusted_data_allow_unpublished(&self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        let obj = self
            .raw_trusted_pointer_field(
                offset_of!(Self, trusted_data) as i32,
                CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
            )
            .relaxed_load_allow_unpublished(isolate);
        trusted_cast::<WasmTrustedInstanceData, Object, _, _>(obj)
    }

    #[inline]
    pub unsafe fn module_object(&self) -> Tagged<WasmModuleObject> { self.module_object.load() }

    #[inline]
    pub unsafe fn set_module_object(&self, value: Tagged<WasmModuleObject>, mode: WriteBarrierMode) {
        self.module_object.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn exports_object(&self) -> Tagged<JSObject> { self.exports_object.load() }

    #[inline]
    pub unsafe fn set_exports_object(&self, value: Tagged<JSObject>, mode: WriteBarrierMode) {
        self.exports_object.store(self.base.base.base.p(), value, mode);
    }
}

impl ImportedFunctionEntry {
    #[inline]
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, importing_instance_data->module()->num_imported_functions);
    pub unsafe fn new(importing_instance_data: DirectHandle<WasmTrustedInstanceData>, index: i32) -> Self {
        Self { importing_instance_data, index }
    }
}

impl WasmDispatchTable {
    // WasmDispatchTable

    /// TODO(jgruber): Spelled out (not PROTECTED_POINTER_ACCESSORS) because the
    /// macro expands to CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...),
    /// which is not valid on a V8_OBJECT / HeapObject holder. The macro
    /// needs a Tagged<T>-wrapped self; spell the accessors out until the barrier
    /// macro is updated.
    #[inline]
    // DCHECK(has_protected_offheap_data());
    pub unsafe fn protected_offheap_data(&self) -> Tagged<TrustedManaged<WasmDispatchTableData>> {
        self.read_protected_pointer_field::<TrustedManaged<WasmDispatchTableData>>(
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(
        &self,
        value: Tagged<TrustedManaged<WasmDispatchTableData>>,
        mode: WriteBarrierMode,
    ) {
        self.write_protected_pointer_field(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32, Tagged::from_tagged(value));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_protected_offheap_data(&self) -> bool {
        !self.is_protected_pointer_field_empty(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn clear_protected_offheap_data(&self) {
        self.clear_protected_pointer_field(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32);
    }
}

impl WasmDispatchTableForImports {
    /// TODO(jgruber): See the WasmDispatchTable block above:
    /// PROTECTED_POINTER_ACCESSORS expands to
    /// CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...) which does not
    /// work on a V8_OBJECT holder; spell the accessors out until the barrier
    /// macro is updated.
    #[inline]
    // DCHECK(has_protected_offheap_data());
    pub unsafe fn protected_offheap_data(&self) -> Tagged<TrustedManaged<WasmDispatchTableData>> {
        self.read_protected_pointer_field::<TrustedManaged<WasmDispatchTableData>>(
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(
        &self,
        value: Tagged<TrustedManaged<WasmDispatchTableData>>,
        mode: WriteBarrierMode,
    ) {
        self.write_protected_pointer_field(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32, Tagged::from_tagged(value));
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(self.p().cast()),
            self.raw_protected_pointer_field(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_protected_offheap_data(&self) -> bool {
        !self.is_protected_pointer_field_empty(Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32)
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn offheap_data(&self) -> Ptr<WasmDispatchTableData> {
        if !self.has_protected_offheap_data() {
            return Ptr::null();
        }
        self.protected_offheap_data().unsafe_raw()
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn offheap_data(&self) -> Ptr<WasmDispatchTableData> {
        if !self.has_protected_offheap_data() {
            return Ptr::null();
        }
        self.protected_offheap_data().unsafe_raw()
    }
}

impl WasmDispatchTable {
    /// Stores all WasmTrustedInstanceData that refer to this WasmDispatchTable.
    #[inline]
    // DCHECK(has_protected_uses());
    pub unsafe fn protected_uses(&self) -> Tagged<ProtectedWeakFixedArray> {
        self.read_protected_pointer_field::<ProtectedWeakFixedArray>(Self::PROTECTED_USES_OFFSET as i32)
    }

    /// Stores all WasmTrustedInstanceData that refer to this WasmDispatchTable.
    #[inline]
    pub unsafe fn set_protected_uses(&self, value: Tagged<ProtectedWeakFixedArray>, mode: WriteBarrierMode) {
        self.write_protected_pointer_field(Self::PROTECTED_USES_OFFSET as i32, Tagged::from_tagged(value));
        WriteBarrier::for_protected_pointer(
            Tagged::from_ptr(self.base.base.p()),
            self.raw_protected_pointer_field(Self::PROTECTED_USES_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(value),
            mode,
        );
    }

    /// Stores the canonical type of the table.
    #[inline]
    pub unsafe fn table_type(&self) -> CanonicalValueType {
        CanonicalValueType::from_raw_bit_field(self.read_field::<u32>(Self::TABLE_TYPE_OFFSET))
    }

    /// Stores the canonical type of the table.
    #[inline]
    pub unsafe fn set_table_type(&self, type_: CanonicalValueType) {
        rt::dcheck!(type_.is_function_type());
        self.write_field::<u32>(Self::TABLE_TYPE_OFFSET, type_.raw_bit_field());
    }

    #[inline]
    pub unsafe fn length_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> i32 {
        acquire_load_i32(
            Ptr::new(self.ptr().wrapping_add(Self::LENGTH_OFFSET).wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32)
                .raw(),
        )
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn length_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> i32 {
        acquire_load_i32(
            Ptr::new(self.ptr().wrapping_add(Self::LENGTH_OFFSET).wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32)
                .raw(),
        )
    }
}

impl WasmDispatchTable {
    /// The current length of this dispatch table. This is always <= the capacity.
    #[inline]
    pub unsafe fn length(&self) -> i32 { self.read_field::<i32>(Self::LENGTH_OFFSET) }
}

impl WasmDispatchTableForImports {
    /// The current length of this dispatch table. This is always <= the capacity.
    #[inline]
    pub unsafe fn length(&self) -> i32 { self.read_field::<i32>(Self::LENGTH_OFFSET) }
}

impl WasmDispatchTable {
    /// The current capacity. Can be bigger than the current length to allow for
    /// more efficient growing.
    #[inline]
    pub unsafe fn capacity(&self) -> i32 { self.read_field::<i32>(Self::CAPACITY_OFFSET) }

    /// {implicit_arg} will be a WasmImportData, a WasmTrustedInstanceData, or
    /// Smi::zero() (if the entry was cleared).
    #[inline]
    pub unsafe fn implicit_arg(&self, index: i32) -> TaggedObject {
        rt::dcheck!(index < self.length());
        let implicit_arg = TaggedObject::from_tagged_impl(
            self.read_protected_pointer_field::<TrustedObject>(
                Self::offset_of(index).wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
            )
            .base
            .base,
        );
        // DCHECK(is_wasm_trusted_instance_data(implicit_arg) || is_wasm_import_data(implicit_arg) || implicit_arg ==
        //     Smi::zero());
        implicit_arg
    }
}

impl WasmDispatchTableForImports {
    /// {implicit_arg} will be a WasmImportData, a WasmTrustedInstanceData, or
    /// Smi::zero() (if the entry was cleared).
    #[inline]
    pub unsafe fn implicit_arg(&self, index: i32) -> TaggedObject {
        rt::dcheck!(index < self.length());
        let implicit_arg = TaggedObject::from_tagged_impl(
            self.read_protected_pointer_field::<TrustedObject>(
                Self::offset_of(index).wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
            )
            .base
            .base,
        );
        // DCHECK(is_wasm_trusted_instance_data(implicit_arg) || is_wasm_import_data(implicit_arg) || implicit_arg ==
        //     Smi::zero());
        implicit_arg
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn target(&self, index: i32) -> WasmCodePointer {
        rt::dcheck!(index < self.length());
        if FlagValues::WASM_JITLESS.to_value() {
            return INVALID_WASM_CODE_POINTER;
        }
        const { assert!(size_of::<WasmCodePointer>() == size_of::<u32>()) };
        WasmCodePointer::with_value(self.read_field::<u32>(Self::offset_of(index) as usize + Self::TARGET_BIAS))
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn target(&self, index: i32) -> WasmCodePointer {
        rt::dcheck!(index < self.length());
        if FlagValues::WASM_JITLESS.to_value() {
            return INVALID_WASM_CODE_POINTER;
        }
        const { assert!(size_of::<WasmCodePointer>() == size_of::<u32>()) };
        WasmCodePointer::with_value(self.read_field::<u32>(Self::offset_of(index) as usize + Self::TARGET_BIAS))
    }
}

impl WasmDispatchTable {
    #[inline]
    // DCHECK_LT(index, length());
    pub unsafe fn sig(&self, index: i32) -> CanonicalTypeIndex {
        CanonicalTypeIndex {
            base: TypeIndex {
                index: self.read_field::<u32>((Self::offset_of(index) as usize).wrapping_add(Self::SIG_BIAS)),
            },
        }
    }
}

impl WasmImportData {
    // WasmImportData

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    // DCHECK(has_importing_instance_data());
    pub unsafe fn importing_instance_data(&self) -> Tagged<WasmTrustedInstanceData> {
        self.protected_importing_instance_data.load()
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn set_importing_instance_data(&self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        self.protected_importing_instance_data.store(self.base.base.p(), value, mode);
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn has_importing_instance_data(&self) -> bool {
        !self.protected_importing_instance_data.load().base.is_null()
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn clear_importing_instance_data(&self) {
        self.protected_importing_instance_data.store(
            self.base.base.p(),
            <Tagged<WasmTrustedInstanceData>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> { self.native_context.load() }

    #[inline]
    pub unsafe fn set_native_context(&self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        self.native_context.store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn callable(&self) -> TaggedUnion<Union<JSReceiver, Undefined>> { self.callable.load_2() }

    #[inline]
    pub unsafe fn set_callable(&self, value: TaggedUnion<Union<JSReceiver, Undefined>>, mode: WriteBarrierMode) {
        self.callable.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_wrapper_budget(&self, value: Tagged<Cell>, mode: WriteBarrierMode) {
        self.wrapper_budget.store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn sig(&self) -> Ptr<CanonicalSig> { Ptr::new(self.sig.value() as *mut CanonicalSig) }

    #[inline]
    pub unsafe fn set_sig(&self, value: Ptr<CanonicalSig>) { self.sig.set_value(value.raw() as usize); }

    #[inline]
    pub unsafe fn bit_field(&self) -> u32 { self.bit_field }

    #[inline]
    pub unsafe fn set_bit_field(&self, value: u32) { self.m().bit_field = value; }

    #[inline]
    pub unsafe fn suspend(&self) -> Suspend { <BitField<Suspend, 0, 1>>::decode(self.bit_field()) }

    #[inline]
    pub unsafe fn set_suspend(&self, value: Suspend) {
        self.set_bit_field(<BitField<Suspend, 0, 1>>::update::<{ <BitField<Suspend, 0, 1>>::MASK_SUSPEND }, 0, 0>(
            self.bit_field(),
            value,
        ));
    }
}

impl WasmInternalFunction {
    // WasmInternalFunction

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        isolate: Ptr<Isolate>,
        implicit_arg: TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>,
        function_index: i32,
        call_target: WasmCodePointer,
        sig: Ptr<CanonicalSig>,
    ) {
        ExposedTrustedObject::construct(self, witness.roots().wasm_internal_function_map());
        self.protected_implicit_arg.construct_with_witness(witness, implicit_arg);
        self.external.construct_from_read_only::<_, TaggedUnion<Union<JSFunction, Undefined>>>(
            witness.roots().undefined_value(),
        );
        self.function_index.construct_from_smi(Smi::from_int(function_index));
        self.m().call_target = call_target;
        self.sig.construct(sig.raw() as usize);
        self.init_and_publish(isolate);
    }

    /// This is the implicit first argument that must be passed along in the
    /// "instance" register when calling the given function. It is either the
    /// target instance data (for wasm functions), or a WasmImportData object (for
    /// non-wasm imports). For imported functions, this value equals the respective
    /// entry in the module's dispatch_table_for_imports.
    /// {implicit_arg} will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(&self) -> TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>> {
        self.protected_implicit_arg.load_2()
    }

    /// Returns the instance data associated with the implicit_arg.
    /// If the implicit_arg is a WasmTrustedInstanceData, it is returned directly.
    /// If it is a WasmImportData, its importing_instance_data is returned.
    #[inline]
    pub unsafe fn instance_data(&self) -> Tagged<WasmTrustedInstanceData> {
        let arg = <Tagged<TrustedObject>>::from_tagged_union(self.implicit_arg());
        if is_wasm_trusted_instance_data(arg.base) {
            return trusted_cast::<WasmTrustedInstanceData, TrustedObject, _, _>(arg);
        }
        trusted_cast::<WasmImportData, TrustedObject, _, Tagged<WasmImportData>>(arg).importing_instance_data()
    }

    #[inline]
    pub unsafe fn external(&self) -> TaggedUnion<Union<JSFunction, Undefined>> { self.external.load_2() }

    #[inline]
    pub unsafe fn set_external(&self, value: TaggedUnion<Union<JSFunction, Undefined>>, mode: WriteBarrierMode) {
        self.external.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    /// For exported Wasm functions: the function index in the defining module;
    /// {implicit_arg} is the {WasmTrustedInstanceData} of that defining module.
    /// For imported JS functions: the function index in the importing module;
    /// {implicit_arg} is a {WasmImportData} describing that importing module.
    /// For WasmCapiFunctions: -1.
    #[inline]
    pub unsafe fn function_index(&self) -> i32 { self.function_index.load_smi().value() }

    #[inline]
    pub unsafe fn sig(&self) -> Ptr<CanonicalSig> { Ptr::new(self.sig.value() as *mut CanonicalSig) }

    /// The call target (a permanent `WasmCodePointer` table index).
    #[inline]
    pub unsafe fn call_target(&self) -> WasmCodePointer { self.call_target }
}

impl WasmFuncRef {
    /// WasmFuncRef
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        internal: Tagged<WasmInternalFunction>,
        rtt: Tagged<Map>,
    ) {
        HeapObject::construct_with_witness(self, witness, rtt);
        self.trusted_internal.construct::<3>(witness, internal);
        // DCHECK_EQ(WASM_FUNC_REF_TYPE, rtt->instance_type());
        // DCHECK_EQ(WasmFuncRef::SIZE, rtt->instance_size());
    }

    #[inline]
    pub unsafe fn internal(&self, isolate: IsolateForSandbox) -> Tagged<WasmInternalFunction> {
        self.trusted_internal.load::<3>(isolate)
    }
}

impl WasmFunctionData {
    /// WasmFunctionData
    #[inline]
    // DCHECK(has_internal());
    pub unsafe fn internal(&self) -> Tagged<WasmInternalFunction> { self.protected_internal.load() }

    #[inline]
    pub unsafe fn set_internal(&self, value: Tagged<WasmInternalFunction>, mode: WriteBarrierMode) {
        self.protected_internal.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn func_ref(&self) -> Tagged<WasmFuncRef> { self.func_ref.load() }

    #[inline]
    pub unsafe fn set_func_ref(&self, value: Tagged<WasmFuncRef>, mode: WriteBarrierMode) {
        self.func_ref.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn js_promise_flags(&self) -> i32 { self.js_promise_flags.load_smi().value() }

    #[inline]
    pub unsafe fn set_js_promise_flags(&self, value: i32) {
        self.js_promise_flags.store_no_write_barrier(Smi::from_int(value));
    }
}

impl WasmExportedFunctionData {
    /// WasmExportedFunctionData
    #[inline]
    // DCHECK(has_instance_data());
    pub unsafe fn instance_data(&self) -> Tagged<WasmTrustedInstanceData> { self.protected_instance_data.load() }

    #[inline]
    pub unsafe fn set_instance_data(&self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        self.protected_instance_data.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn c_wrapper_code(&self, isolate: IsolateForSandbox) -> Tagged<Code> {
        self.c_wrapper_code.load::<13>(isolate)
    }

    #[inline]
    pub unsafe fn set_c_wrapper_code(&self, value: Tagged<Code>, mode: WriteBarrierMode) {
        self.c_wrapper_code.store_2::<13>(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn function_index(&self) -> i32 { self.function_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_function_index(&self, value: i32) {
        self.function_index.store_no_write_barrier(Smi::from_int(value));
    }

    #[inline]
    pub unsafe fn wrapper_budget(&self) -> Tagged<Cell> { self.wrapper_budget.load() }

    #[inline]
    pub unsafe fn set_wrapper_budget(&self, value: Tagged<Cell>, mode: WriteBarrierMode) {
        self.wrapper_budget.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn packed_args_size(&self) -> i32 { self.packed_args_size.load_smi().value() }

    #[inline]
    pub unsafe fn set_packed_args_size(&self, value: i32) {
        self.packed_args_size.store_no_write_barrier(Smi::from_int(value));
    }

    #[inline]
    pub unsafe fn is_promising(&self) -> bool {
        matches!(<BitField<Promise, 1, 1>>::decode(self.js_promise_flags() as u32), Promise::Promise)
    }
}

impl WasmCapiFunctionData {
    /// WasmCapiFunctionData
    #[cfg(feature = "wasm_api")]
    #[inline]
    pub unsafe fn embedder_data(&self) -> Tagged<CppGCManagedBase> { self.embedder_data.load() }

    #[inline]
    pub unsafe fn set_embedder_data(&self, value: Tagged<CppGCManagedBase>, mode: WriteBarrierMode) {
        self.embedder_data.store(self.base.base.base.base.p(), value, mode);
    }
}

impl WasmExternalFunction {
    #[inline]
    pub unsafe fn func_ref(&self) -> Tagged<WasmFuncRef> { self.shared().wasm_function_data().func_ref() }
}

impl WasmTypeInfo {
    /// WasmTypeInfo
    #[inline]
    pub unsafe fn canonical_type(&self) -> u32 { self.canonical_type }

    #[inline]
    pub unsafe fn set_canonical_type(&self, value: u32) { self.m().canonical_type = value; }

    #[inline]
    pub unsafe fn canonical_element_type(&self) -> u32 { self.canonical_element_type }

    #[inline]
    pub unsafe fn set_canonical_element_type(&self, value: u32) { self.m().canonical_element_type = value; }

    #[inline]
    pub unsafe fn supertypes_length(&self) -> i32 { self.supertypes_length.load_smi().value() }

    #[inline]
    pub unsafe fn set_supertypes_length(&self, value: i32) {
        self.supertypes_length.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    // DCHECK_GE(i, 0);
    // DCHECK_LT(i, supertypes_length());
    pub unsafe fn supertypes_with_i32(&self, i: i32) -> TaggedObject {
        self.supertypes().cast::<TaggedMember<Object>>().offset(i as isize).load_object()
    }

    #[inline]
    pub unsafe fn set_supertypes(&self, i: i32, value: TaggedObject, mode: WriteBarrierMode) {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.supertypes_length());
        self.supertypes_mut().cast::<TaggedMember<Object>>().offset(i as isize).store_object(
            self.p().cast(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 { Self::size_for(self.supertypes_length()) }

    #[inline]
    pub unsafe fn type_(&self) -> CanonicalValueType { CanonicalValueType::from_raw_bit_field(self.canonical_type()) }

    #[inline]
    pub unsafe fn type_index(&self) -> CanonicalTypeIndex { self.type_().ref_index() }

    /// Only for WasmArrays.
    #[inline]
    pub unsafe fn element_type(&self) -> CanonicalValueType {
        CanonicalValueType::from_raw_bit_field(self.canonical_element_type())
    }
}

impl WasmContinuationObject {
    #[inline]
    pub unsafe fn set_stack_obj(&self, value: Tagged<WasmStackObject>, mode: WriteBarrierMode) {
        self.stack_obj.store(self.p().cast(), value, mode);
    }
}

impl WasmTableObject {
    /// WasmTableObject
    #[inline]
    pub unsafe fn entries(&self) -> Tagged<FixedArray> { self.entries.load() }

    #[inline]
    pub unsafe fn set_entries(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.entries.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn current_length(&self) -> i32 { self.current_length.load_smi().value() }

    #[inline]
    pub unsafe fn set_current_length(&self, value: i32) {
        self.current_length.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn maximum_length(&self) -> TaggedUnionHeapNumber { self.maximum_length.load_3() }

    #[inline]
    pub unsafe fn set_maximum_length(&self, value: TaggedUnionHeapNumber, mode: WriteBarrierMode) {
        self.maximum_length.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn raw_type(&self) -> i32 { self.raw_type.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_type(&self, value: i32) {
        self.raw_type.store_smi(self.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn address_type(&self) -> AddressType { AddressType::from_raw(self.address_type) }

    #[inline]
    pub unsafe fn set_address_type(&self, value: AddressType) { self.m().address_type = value as u8; }

    #[inline]
    pub unsafe fn trusted_data(&self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        self.trusted_data.load_2::<{ WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(&self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        self.trusted_data.store::<_, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            self.base.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_trusted_data(&self) -> bool { !self.trusted_data.is_empty() }

    #[inline]
    pub unsafe fn clear_trusted_data(&self) { self.trusted_data.clear(self.base.base.base.p()); }

    #[inline]
    pub unsafe fn trusted_dispatch_table(&self, isolate: IsolateForSandbox) -> Tagged<WasmDispatchTable> {
        self.trusted_dispatch_table.load_2::<{ WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG }>(isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_dispatch_table(&self, value: Tagged<WasmDispatchTable>, mode: WriteBarrierMode) {
        self.trusted_dispatch_table.store::<_, { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG }>(
            self.base.base.base.p(),
            value,
            mode,
        );
    }
}

impl WasmResumeData {
    /// WasmResumeData
    #[inline]
    pub unsafe fn trusted_suspender(&self, isolate: IsolateForSandbox) -> Tagged<WasmSuspenderObject> {
        self.trusted_suspender.load_2::<{ WASM_SUSPENDER_TRUSTED_POINTER_TAG }>(isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_suspender(&self, value: Tagged<WasmSuspenderObject>, mode: WriteBarrierMode) {
        self.trusted_suspender.store::<_, { WASM_SUSPENDER_TRUSTED_POINTER_TAG }>(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn on_resume(&self) -> i32 { self.on_resume.load_smi().value() }

    #[inline]
    pub unsafe fn set_on_resume(&self, value: i32) {
        self.on_resume.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl WasmSuspenderObject {
    #[inline]
    // DCHECK(has_parent());
    pub unsafe fn parent(&self) -> Tagged<Self> { self.parent.load() }

    #[inline]
    pub unsafe fn set_parent(&self, value: Tagged<Self>, mode: WriteBarrierMode) {
        self.parent.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn has_parent(&self) -> bool { !self.parent.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_parent(&self) {
        self.parent.store(self.base.base.base.p(), <Tagged<Self>>::new(), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn promise(&self) -> TaggedUnion<Union<JSPromise, Undefined>> { self.promise.load_2() }

    #[inline]
    pub unsafe fn set_promise(&self, value: TaggedUnion<Union<JSPromise, Undefined>>, mode: WriteBarrierMode) {
        self.promise.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn resume(&self) -> TaggedUnion<JSObjectOrUndefined> { self.resume.load_2() }

    #[inline]
    pub unsafe fn set_resume(&self, value: TaggedUnion<JSObjectOrUndefined>, mode: WriteBarrierMode) {
        self.resume.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_reject(&self, value: TaggedUnion<JSObjectOrUndefined>, mode: WriteBarrierMode) {
        self.reject.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }
}

impl WasmTableObject {
    #[inline]
    pub unsafe fn type_(&self, module: Ptr<WasmModule>) -> ValueType {
        let type_ = self.unsafe_type();
        sbxcheck!(
            !type_.has_index() || (!module.is_null() && module.has_type(type_.ref_index())),
            c"!type.has_index() || (module != nullptr && module->has_type(type.ref_index()))"
        );
        type_
    }

    #[inline]
    pub unsafe fn canonical_type(&self, module: Ptr<WasmModule>) -> CanonicalValueType {
        let unsafe_ = self.unsafe_type();
        if !unsafe_.has_index() {
            return CanonicalValueType { base: unsafe_.base };
        }
        sbxcheck!(
            !module.is_null() && module.has_type(unsafe_.ref_index()),
            c"module != nullptr && module->has_type(unsafe.ref_index())"
        );
        module.canonical_type(unsafe_)
    }

    /// Use this when you don't care whether the type stored on the in-sandbox
    /// object might have been corrupted to contain an invalid type index.
    /// That implies that you can't even canonicalize the type!
    #[inline]
    pub unsafe fn unsafe_type(&self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::from_raw_bit_field(self.raw_type() as u32);
        sbxcheck!(type_.is_valid() && type_.is_ref(), c"type.is_valid() && type.is_ref()");
        type_
    }

    #[inline]
    pub unsafe fn is_in_bounds(&self, entry_index: u32) -> bool { entry_index < self.current_length() as u32 }

    #[inline]
    pub unsafe fn is_table64(&self) -> bool { matches!(self.address_type(), AddressType::I64) }

    /// Get the declared maximum as uint64_t or nullopt if no maximum was declared.
    #[inline]
    pub unsafe fn maximum_length_u64(&self) -> optional_2<usize> {
        let max = self.maximum_length().base;
        if is_undefined_object(max) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        if self.is_table64() {
            rt::dcheck!(is_bigint(max));
            return optional_2::from_value(
                cast::<BigInt, Union4<Smi, HeapNumber, BigInt, Undefined>, _, Tagged<BigInt>>(self.maximum_length())
                    .as_uint64(Ptr::null()),
            );
        }
        rt::dcheck!(is_number(max));
        let value = Object::number_value_object(max);
        rt::dcheck!(0.0 <= value);
        rt::dcheck!(usize::MAX as f64 >= value);
        optional_2::<usize>::from_value_f64(value)
    }
}

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn has_maximum_pages(&self) -> bool { self.maximum_pages() >= 0 }

    #[inline]
    pub unsafe fn is_memory64(&self) -> bool { matches!(self.address_type(), AddressType::I64) }
}

impl WasmObject {
    /// Returns boxed value of the object's field/element with given type and
    /// offset.
    #[inline]
    pub unsafe fn read_value_at(
        isolate: Ptr<Isolate>,
        obj: DirectHandle<HeapObject>,
        type_: CanonicalValueType,
        offset: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        let field_address = obj.get_field_address(offset as i32);
        match type_.kind() {
            ValueKind::I8 => {
                let value = *memory::<i8>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(value as i32),
                    isolate,
                ))
            }
            ValueKind::I16 => {
                let value = *memory::<i16>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(value as i32),
                    isolate,
                ))
            }
            ValueKind::I32 => {
                let value = *memory::<i32>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_from_int(value))
            }
            ValueKind::I64 => {
                let value = read_unaligned_value::<isize>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_handle_bigint(BigInt::from_int64_isolate(
                    isolate,
                    value,
                    AllocationType::Young,
                ))
            }
            ValueKind::F16 => {
                let value = *memory::<u16>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(fp16_ieee_to_fp32_value(value) as f64),
                )
            }
            ValueKind::F32 => {
                let value = *memory::<f32>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(value as f64),
                )
            }
            ValueKind::F64 => {
                let value = read_unaligned_value::<f64>(field_address);
                DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(value))
            }
            ValueKind::S128 => {
                // TODO(v8:11804): implement
                unreachable!()
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let slot = CompressedObjectSlot::new(field_address);
                direct_handle_tagged::<Object, _, Handle<Object>>(
                    slot.load_with_cage_base(PtrComprCageBase::from_isolate(isolate)),
                    isolate,
                )
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
        }
    }
}

impl WasmStruct {
    #[inline]
    pub unsafe fn encode_instance_size_in_map(instance_size: i32, map: Tagged<Map>) {
        // WasmStructs can be bigger than the {map.instance_size_in_words} field
        // can describe; yet we have to store the instance size somewhere on the
        // map so that the GC can read it without relying on any other objects
        // still being around. To solve this problem, we store the instance size
        // in two other fields that are otherwise unused for WasmStructs.
        map.set_wasm_byte1(((instance_size >> OBJECT_ALIGNMENT_BITS) & 0xff) as u8);
        map.set_wasm_byte2(instance_size.wrapping_shr((8 + OBJECT_ALIGNMENT_BITS) as u32) as u8);
    }

    #[inline]
    pub unsafe fn decode_instance_size_from_map(map: Tagged<Map>) -> i32 {
        (map.wasm_byte2() as i32).wrapping_shl((8 + OBJECT_ALIGNMENT_BITS) as u32)
            | ((map.wasm_byte1() as i32) << OBJECT_ALIGNMENT_BITS)
    }

    #[inline]
    pub unsafe fn gc_safe_size(map: Tagged<Map>) -> i32 { Self::decode_instance_size_from_map(map) }

    /// Returns the address of the field at given offset.
    #[inline]
    pub unsafe fn raw_field_address(&self, raw_offset: i32) -> usize {
        let offset = Self::HEADER_SIZE.wrapping_add(raw_offset);
        field_addr!(Tagged::from_ptr(self.p()), offset as usize)
    }

    /// Returns the ObjectSlot for tagged value at given offset.
    /// TODO(jkummerow): Stop shadowing {HeapObject::raw_field} maybe?
    #[inline]
    pub unsafe fn raw_field(&self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(self.raw_field_address(raw_offset))
    }

    #[inline]
    pub unsafe fn described_rtt(&self) -> Tagged<Map> {
        let value = <TaggedField<Map, 8>>::load::<Tagged<Map>, 8>(Tagged::from_ptr(self.p()).base, 0);
        rt::dcheck!(StructTypeBase::is_descriptor(&*Self::gc_safe_type(HeapObject::map(self))));
        value
    }

    #[inline]
    pub unsafe fn set_described_rtt(&self, value: Tagged<Map>, mode: WriteBarrierMode) {
        rt::dcheck!(StructTypeBase::is_descriptor(&*Self::gc_safe_type(HeapObject::map(self))));
        <TaggedField<Map, 8>>::store::<8>(Tagged::from_ptr(self.p()).base, value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            TaggedHeapObject::from_heap_object(self.base.base.base.p()).raw_maybe_weak_field(Self::HEADER_SIZE),
            value,
            mode,
        );
    }
}

impl WasmCustomMap {
    /// Returns the address of the field at given offset.
    #[inline]
    pub unsafe fn raw_field_address(&self, raw_offset: i32) -> usize {
        let offset = Self::HEADER_SIZE.wrapping_add(raw_offset);
        field_addr!(Tagged::from_ptr(self.p()), offset as usize)
    }

    /// Returns the ObjectSlot for tagged value at given offset.
    /// TODO(jkummerow): Stop shadowing {HeapObject::raw_field} maybe?
    #[inline]
    pub unsafe fn raw_field(&self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(self.raw_field_address(raw_offset))
    }

    #[inline]
    pub unsafe fn js_wrapper(&self) -> TaggedUnion<Union<WasmCustomMapWrapper, Null>> { self.js_wrapper.load_2() }

    #[inline]
    pub unsafe fn set_js_wrapper(
        &self,
        wrapper: TaggedUnion<Union<WasmCustomMapWrapper, Null>>,
        mode: WriteBarrierMode,
    ) {
        self.js_wrapper.store_heap_object_ptr(self.base.base.p(), wrapper, mode);
    }

    #[inline]
    pub unsafe fn native_context_for_wrapper(&self) -> Tagged<NativeContext> { self.native_context_for_wrapper.load() }

    #[inline]
    pub unsafe fn set_native_context_for_wrapper(&self, context: Tagged<NativeContext>, mode: WriteBarrierMode) {
        self.native_context_for_wrapper.store(self.base.base.p(), context, mode);
    }
}

impl WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn wrapped(&self) -> Tagged<WasmCustomMap> { self.wrapped.load() }

    #[inline]
    pub unsafe fn set_wrapped(&self, custom_map: Tagged<WasmCustomMap>, mode: WriteBarrierMode) {
        self.wrapped.store(self.base.base.base.p(), custom_map, mode);
    }
}

impl WasmArray {
    #[inline]
    pub unsafe fn length(&self) -> u32 { self.length }

    #[inline]
    pub unsafe fn set_length(&self, value: u32) { self.m().length = value; }

    #[inline]
    pub unsafe fn gc_safe_element_type(map: Tagged<Map>) -> CanonicalValueType {
        // DCHECK_EQ(WASM_ARRAY_TYPE, map->instance_type());
        let raw = cast::<HeapObject, Object, _, TaggedHeapObject>(map.constructor_or_back_pointer());
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = unchecked_cast_heap_object::<Tagged<WasmTypeInfo>>(raw);
        type_info.element_type()
    }

    #[inline]
    // DCHECK(!HeapLayout::in_read_only_space(map));
    pub unsafe fn header_size_with_map(map: Tagged<Map>) -> i32 {
        Self::header_size_with_is_shared(SharedFlag::new(HeapLayout::in_writable_shared_space(map.base)))
    }

    #[inline]
    // DCHECK(!HeapLayout::in_read_only_space(this));
    pub unsafe fn header_size(&self) -> i32 {
        Self::header_size_with_is_shared(SharedFlag::new(HeapLayout::in_writable_shared_space(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
        )))
    }

    #[inline]
    pub unsafe fn size_for(map: Tagged<Map>, length: i32) -> i32 {
        let element_size = Self::decode_element_size_from_map(map);
        Self::header_size_with_map(map)
            .wrapping_add(round_up_value_i32(element_size.wrapping_mul(length), TAGGED_SIZE as isize))
    }

    #[inline]
    pub unsafe fn size_for_i32(element_size: i32, length: i32, is_shared: SharedFlag) -> i32 {
        Self::header_size_with_is_shared(is_shared)
            .wrapping_add(round_up_value_i32(element_size.wrapping_mul(length), TAGGED_SIZE as isize))
    }

    /// Returns the offset/Address of the element at {index}.
    #[inline]
    pub unsafe fn element_offset(&self, index: u32) -> u32 {
        rt::dcheck!(index <= self.length());
        let element_size = Self::decode_element_size_from_map(self.map());
        (self.header_size() as u32).wrapping_add(index.wrapping_mul(element_size as u32))
    }

    #[inline]
    pub unsafe fn element_address(&self, index: u32) -> usize {
        self.ptr().wrapping_add(self.element_offset(index) as usize).wrapping_sub(HEAP_OBJECT_TAG as usize)
    }

    /// Get the {ObjectSlot} corresponding to the element at {index}. Requires that
    /// this is a reference array.
    #[inline]
    // DCHECK_LE(index, length());
    // DCHECK(map()->wasm_type_info()->element_type().is_ref());
    pub unsafe fn element_slot(&self, index: u32) -> CompressedObjectSlot {
        self.raw_field(self.header_size().wrapping_add(TAGGED_SIZE.wrapping_mul(index as i32)))
    }

    /// Returns boxed value of the array's element.
    #[inline]
    pub unsafe fn get_element_isolate(
        isolate: Ptr<Isolate>,
        array: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        if index >= array.length() {
            return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
        }
        let element_type = array.map().wasm_type_info().element_type();
        WasmObject::read_value_at(
            isolate,
            DirectHandle::from_direct_handle_wasm_array(array),
            element_type,
            array.element_offset(index),
        )
    }

    #[inline]
    pub unsafe fn encode_element_size_in_map(element_size: i32, map: Tagged<Map>) {
        map.set_wasm_byte1(element_size as u8);
    }

    #[inline]
    pub unsafe fn decode_element_size_from_map(map: Tagged<Map>) -> i32 { map.wasm_byte1() as i32 }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn stack(&self) -> Ptr<StackMemory> { Ptr::new(self.stack.value() as *mut StackMemory) }

    #[inline]
    pub unsafe fn set_stack(&self, value: Ptr<StackMemory>) { self.stack.set_value(value.raw() as usize); }
}

impl WasmStackObject {
    #[inline]
    pub unsafe fn init_stack(&self, isolate: IsolateForSandbox, initial_value: Ptr<StackMemory>) {
        let the_value = initial_value.cast::<InitStackC2440>().raw() as usize;
        self.init_external_pointer_field::<{ WASM_STACK_MEMORY_TAG }>(
            offset_of!(Self, stack),
            isolate,
            the_value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitStackC2440 {
    pub _empty: u8,
}

impl WasmTagObject {
    /// WasmTagObject
    #[inline]
    pub unsafe fn tag(&self) -> TaggedHeapObject { self.tag.load_heap_object() }

    #[inline]
    pub unsafe fn set_tag(&self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        self.tag.store_heap_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn canonical_type_index(&self) -> i32 { self.canonical_type_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_canonical_type_index(&self, value: i32) {
        self.canonical_type_index.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_trusted_data(&self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        self.trusted_data.store::<_, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            self.base.base.base.p(),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn clear_trusted_data(&self) { self.trusted_data.clear(self.base.base.base.p()); }
}

impl WasmExceptionTag {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, index: i32) {
        Struct::construct(self, witness.roots().wasm_exception_tag_map());
        self.index.construct_from_smi(Smi::from_int(index));
    }
}

impl WasmSuspendingObject {
    #[inline]
    pub unsafe fn callable(&self) -> Tagged<JSReceiver> { self.callable.load() }

    #[inline]
    pub unsafe fn set_callable(&self, value: Tagged<JSReceiver>, mode: WriteBarrierMode) {
        self.callable.store(self.base.base.base.p(), value, mode);
    }
}

impl WasmFastApiCallData {
    #[inline]
    pub unsafe fn set_signature(&self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        self.signature.store_heap_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn set_callback_data(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.callback_data.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn set_cached_map(&self, value: TaggedUnionMapWeak, mode: WriteBarrierMode) {
        self.cached_map.store_heap_object_ptr_3(self.p().cast(), value, mode);
    }
}

/// Utilities for handling "uses" lists. We reserve one slot for the
/// used length, then store pairs of (instance, table_index).
pub const RESERVED_SLOT_OFFSET: i32 = 1;

pub unsafe fn set_used_length(uses: Tagged<ProtectedWeakFixedArray>, length: i32) {
    // {set} includes a DCHECK for sufficient capacity.
    uses.set(0, Smi::from_int(length));
}

pub unsafe fn get_used_length(uses: Tagged<ProtectedWeakFixedArray>) -> i32 {
    if *Ptr::to(&mut TrustedFixedArrayBase::ulength(&uses)).value_move() == 0 {
        return 0;
    }
    cast::<Smi, Union3<Smi, TrustedObject, Weak<TrustedObject>>, _, TaggedSmi>(uses.get(0)).value()
}

pub unsafe fn set_entry(
    uses: Tagged<ProtectedWeakFixedArray>,
    slot_index: i32,
    user: Tagged<WasmTrustedInstanceData>,
    table_index: i32,
) {
    rt::dcheck!((slot_index & 1) != 0);
    uses.set_value(slot_index as u32, TaggedUnionTrustedObject::from_tagged_weak(make_weak(user)), DEFAULT_MODE);
    uses.set(slot_index.wrapping_add(1) as u32, Smi::from_int(table_index));
}

/// These are two separate functions because GCMole produces bogus warnings
/// when we return a std::pair<A, B> and call it as `auto [a, b] = ...`.
// DCHECK(slot_index & 1);
pub unsafe fn get_instance(uses: Tagged<ProtectedWeakFixedArray>, slot_index: i32) -> Tagged<WasmTrustedInstanceData> {
    trusted_cast::<WasmTrustedInstanceData, HeapObject, _, _>(
        uses.get(slot_index as u32).base.get_heap_object_assume_weak_weak(),
    )
}

// DCHECK(slot_index & 1);
pub unsafe fn get_table_index(uses: Tagged<ProtectedWeakFixedArray>, slot_index: i32) -> i32 {
    cast::<Smi, Union3<Smi, TrustedObject, Weak<TrustedObject>>, _, TaggedSmi>(
        uses.get(slot_index.wrapping_add(1) as u32),
    )
    .value()
}

pub unsafe fn copy_entry(
    dst: Tagged<ProtectedWeakFixedArray>,
    dst_index: i32,
    src: Tagged<ProtectedWeakFixedArray>,
    src_index: i32,
) {
    rt::dcheck!((dst_index & 1) != 0);
    rt::dcheck!((src_index & 1) != 0);
    // There shouldn't be a reason to copy cleared entries.
    rt::dcheck!(is_wasm_trusted_instance_data(
        TaggedArrayBaseProtectedWeakFixedArray::get(&src, src_index as u32).base.get_heap_object_assume_weak_weak()
    ));
    rt::dcheck!(is_smi(TaggedArrayBaseProtectedWeakFixedArray::get(&src, src_index.wrapping_add(1) as u32).base));
    dst.set_value(dst_index as u32, src.get(src_index as u32), DEFAULT_MODE);
    dst.set_value(dst_index.wrapping_add(1) as u32, src.get(src_index.wrapping_add(1) as u32), DEFAULT_MODE);
}

/// Allocates a Wasm JS wrapper object using `maybe_map` (e.g. a derived map
/// when constructed via `new` in JS), or falls back to `default_constructor`'s
/// initial map for internal allocations.
pub unsafe fn new_wasm_js_object(
    isolate: Ptr<Isolate>,
    maybe_map: MaybeDirectHandle<Map>,
    default_constructor: DirectHandle<JSFunction>,
    allocation: AllocationType,
) -> DirectHandle<JSObject> {
    let mut map = <DirectHandle<Map>>::new();
    if !maybe_map.to_handle(map.p()) {
        map = direct_handle_tagged::<Map, _, Handle_2<Map>>(default_constructor.initial_map(), isolate);
    }
    DirectHandle::from_handle(isolate.factory().new_js_object_from_map(
        map,
        allocation,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

impl WasmModuleObject {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        script: DirectHandle<Script>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        // DCHECK_EQ(script->type(), Script::Type::Wasm);
        let module_object = cast::<Self, JSObject, _, DirectHandle<Self>>(new_wasm_js_object(
            isolate,
            maybe_map,
            DirectHandle::from_handle(isolate.wasm_module_constructor()),
            AllocationType::Young,
        ));
        module_object.set_managed_native_module(
            cast::<CppGCManaged<NativeModule>, Object, _, _>(script.wasm_managed_native_module()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        module_object.set_script(script.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module_object
    }

    /// Extract a portion of the wire bytes as UTF-8 string, optionally
    /// internalized. (Prefer to internalize early if the string will be used for a
    /// property lookup anyway.)
    pub unsafe fn extract_utf8_string_from_module_bytes(
        isolate: Ptr<Isolate>,
        wire_bytes: Vector<u8>,
        ref_: WireBytesRef,
        internalize: InternalizeString,
        shared: SharedFlag,
    ) -> DirectHandle<String> {
        let name_vec = wire_bytes.sub_vector(ref_.offset() as usize, ref_.end_offset() as usize);
        // UTF8 validation happens at decode time.
        // DCHECK(unibrow::Utf8::validate_encoding(name_vec.begin(), name_vec.size()));
        let factory = isolate.factory();
        // DCHECK_IMPLIES(shared, !internalize);
        <DirectHandle<String>>::from_handle(if !matches!(internalize, InternalizeString::NoInternalize) {
            factory.internalize_utf8_string(string_view::with_value(name_vec.begin().cast(), name_vec.size()))
        } else {
            factory
                .new_string_from_utf8_u8_unicode_config(
                    name_vec,
                    UnicodeConfig::with_source_shared_and_variant(
                        Utf8Variant::LossyUtf8,
                        SharedFlag::new(false),
                        shared,
                    ),
                    AllocationType::Young,
                )
                .to_handle_checked()
        })
    }

    /// Get the module name, if set. Returns an empty handle otherwise.
    pub unsafe fn get_module_name_or_null(
        isolate: Ptr<Isolate>,
        module_object: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        let module = native_module.arrow_mut().module();
        if !module.name.is_set() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(Self::extract_utf8_string_from_module_bytes(
            isolate,
            native_module.arrow_mut().wire_bytes(),
            module.name,
            InternalizeString::NoInternalize,
            SharedFlag::new(false),
        ))
    }

    /// Get the function name of the function identified by the given index.
    /// Returns a null handle if the function is unnamed or the name is not a valid
    /// UTF-8 string.
    pub unsafe fn get_function_name_or_null(
        isolate: Ptr<Isolate>,
        module_object: DirectHandle<Self>,
        func_index: u32,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        let module = native_module.arrow_mut().module();
        // DCHECK_LT(func_index, module->functions.size());
        let name = module
            .lazily_generated_names
            .lookup_function_name(ModuleWireBytes::new(native_module.arrow_mut().wire_bytes()), func_index);
        if !name.is_set() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(Self::extract_utf8_string_from_module_bytes(
            isolate,
            native_module.arrow_mut().wire_bytes(),
            name,
            InternalizeString::NoInternalize,
            SharedFlag::new(false),
        ))
    }

    /// Get the raw bytes of the function name of the function identified by the
    /// given index.
    /// Meant to be used for debugging or frame printing.
    /// Does not allocate, hence gc-safe.
    pub unsafe fn get_raw_function_name(&self, func_index: i32) -> Vector<u8> {
        if func_index == ANONYMOUS_FUNC_INDEX {
            return Vector::with_data(Ptr::null(), 0);
        }
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_mod = self.native_module());
        let module = native_mod.arrow_mut().module();
        // DCHECK_GT(module->functions.size(), func_index);
        let wire_bytes = ModuleWireBytes::new(native_mod.arrow_mut().wire_bytes());
        let name_ref = module.lazily_generated_names.lookup_function_name(wire_bytes, func_index as u32);
        let name = wire_bytes.get_name_or_null(name_ref);
        Vector::cast(name)
    }
}

pub unsafe fn update_dispatch_table_multiple(
    isolate: Ptr<Isolate>,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    start_index: i32,
    count: i32,
    internal: DirectHandle<WasmInternalFunction>,
) {
    let func_index = internal.function_index();
    if func_index >= 0 {
        let target_instance_data =
            <DirectHandle<WasmTrustedInstanceData>>::with_object(internal.instance_data(), isolate);
        let module = target_instance_data.module();
        let _cmp = (func_index as u32 as usize) < module.functions.size();
        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(module->functions.size())>>(module->functions.size())");
        let wasm_function = module.functions.data().offset(func_index as isize);
        for i in 0..count {
            // V8_ENABLE_DRUMBRAKE
            WasmTableObject::update_dispatch_table_wasm_function(
                isolate,
                dispatch_table,
                start_index.wrapping_add(i),
                wasm_function,
                target_instance_data,
            );
        }
    } else {
        rt::dcheck!(-1 == func_index);
        let capi_function = <DirectHandle<WasmCapiFunction>>::with_object(
            cast::<WasmCapiFunction, Union<JSFunction, Undefined>, _, Tagged<WasmCapiFunction>>(internal.external()),
            isolate,
        );
        for i in 0..count {
            WasmTableObject::update_dispatch_table(isolate, dispatch_table, start_index.wrapping_add(i), capi_function);
        }
    }
}

impl WasmTableObject {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        type_: ValueType,
        canonical_type: CanonicalValueType,
        initial: u32,
        has_maximum: bool,
        maximum: usize,
        initial_value: DirectHandle<Object, Handle<Object>>,
        address_type: AddressType,
        out_dispatch_table: Ptr<DirectHandle<WasmDispatchTable>>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        check!(type_.is_ref(), c"type.is_ref()");
        rt::dcheck!(initial <= max_table_size());
        let entries = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            initial,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..initial {
            entries.set_value(i, initial_value.deref_object(), DEFAULT_MODE);
        }
        let is_function_table = canonical_type.is_function_type();
        let dispatch_table: DirectHandle<WasmDispatchTable> = if is_function_table {
            isolate.factory().new_wasm_dispatch_table(initial as i32, canonical_type)
        } else {
            <DirectHandle<WasmDispatchTable>>::from_handle(isolate.factory().empty_wasm_dispatch_table())
        };
        if is_function_table
            && initial > 0
            && !is_wasm_null(initial_value.deref_object())
            && is_wasm_func_ref(initial_value.deref_object())
        {
            let internal = <DirectHandle<WasmInternalFunction>>::with_object(
                cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(initial_value.deref_object())
                    .internal(IsolateForSandbox::from_isolate(isolate)),
                isolate,
            );
            // The entries array was filled with *initial_value above, so this loop
            // only has to do the dispatch-table half.
            update_dispatch_table_multiple(isolate, dispatch_table, 0, initial as i32, internal);
        }
        let mut max = DirectHandleSmiUndefined::from_handle_undefined(isolate.factory().undefined_value());
        if has_maximum {
            if matches!(address_type, AddressType::I32) {
                rt::dcheck!(MAX_UINT32 as usize >= maximum);
                max = DirectHandleSmiUndefined::from_handle_number(isolate.factory().new_number_young(maximum as f64));
            } else {
                max = DirectHandleSmiUndefined::from_handle_bigint(BigInt::from_uint64_isolate(
                    isolate,
                    maximum,
                    AllocationType::Young,
                ));
            }
        }
        let table_ctor =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_table_constructor(), isolate);
        let table_obj = cast::<Self, JSObject, _, DirectHandle<Self>>(new_wasm_js_object(
            isolate,
            maybe_map,
            table_ctor,
            AllocationType::Young,
        ));
        if !trusted_data.is_null() {
            table_obj.set_trusted_data(trusted_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            table_obj.clear_trusted_data();
        }
        table_obj.set_entries(entries.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        table_obj.set_current_length(initial as i32);
        table_obj.set_maximum_length(
            TaggedUnionHeapNumber::from_tagged_union_3(max.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        table_obj.set_raw_type(type_.raw_bit_field() as i32);
        table_obj.set_address_type(address_type);
        table_obj.set_padding_for_address_type_0(0);
        table_obj.set_padding_for_address_type_1(0);
        table_obj.set_trusted_dispatch_table(dispatch_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if !out_dispatch_table.is_null() {
            *out_dispatch_table.m() = dispatch_table;
        }
        table_obj
    }

    pub unsafe fn grow(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        mut dispatch_table: DirectHandle<WasmDispatchTable>,
        count: u32,
        init_value: DirectHandle<Object, Handle<Object>>,
    ) -> i32 {
        let old_size = table.current_length() as u32;
        if count == 0 {
            // Degenerate case: nothing to do.
            return old_size as i32;
        }
        // Check if growing by {count} is valid.
        const { assert!(V8_MAX_WASM_TABLE_SIZE <= MAX_UINT32 as usize) };
        let mut static_max_size = max_table_size() as usize;
        let max_size = *min(
            static_max_size.p(),
            Ptr::to(&mut Ptr::to(&mut table.maximum_length_u64()).value_or_move(static_max_size.p())),
        ) as u32;
        sbxcheck_le!(old_size, max_size, c"old_size <= max_size");
        if count > max_size.wrapping_sub(old_size) {
            return -1;
        }
        let new_size = old_size.wrapping_add(count);
        // Even with 2x over-allocation, there should not be an integer overflow.
        const { assert!(V8_MAX_WASM_TABLE_SIZE <= (MAX_INT / 2) as usize) };
        rt::dcheck!(MAX_INT as u32 >= new_size);
        let old_capacity = *Ptr::to(&mut table.entries().ulength()).value_move();
        if new_size > old_capacity {
            let mut grow = new_size.wrapping_sub(old_capacity);
            // Grow at least by the old capacity, to implement exponential growing.
            grow = grow.max(old_capacity);
            // Never grow larger than the max size.
            grow = grow.min(max_size.wrapping_sub(old_capacity));
            let new_store = isolate.factory().copy_fixed_array_and_grow(
                direct_handle_tagged(table.entries(), isolate),
                grow,
                AllocationType::Young,
            );
            table.set_entries(new_store.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        let has_dispatch_table = !dispatch_table.is_identical_to(isolate.factory().empty_wasm_dispatch_table());
        if has_dispatch_table {
            let _cmp = cmp_eq_impl_i32_lhs(old_size, dispatch_table.length());
            rt::check!(_cmp, v8_fatal, c"old_size == dispatch_table->length()");
            dispatch_table = WasmDispatchTable::grow(isolate, dispatch_table, new_size);
            table.set_trusted_dispatch_table(dispatch_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            // DCHECK_EQ(new_size, table->trusted_dispatch_table(isolate)->length());
        }
        // Only update the current length after all allocations of sub-objects
        // (in particular: the new dispatch table) are done, so that heap verification
        // can assert that the dispatch table's length matches the table's length.
        table.set_current_length(new_size as i32);
        for entry in old_size..new_size {
            Self::set(isolate, table, dispatch_table, entry, init_value);
        }
        old_size as i32
    }

    /// Thin wrapper around {JsToWasmObject}.
    pub unsafe fn js_to_wasm_element(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        entry: DirectHandle<Object, Handle<Object>>,
        error_message: Ptr<Ptr<i8>>,
    ) -> MaybeDirectHandle<Object> {
        let module: Ptr<WasmModule> = if !table.has_trusted_data() {
            Ptr::null()
        } else {
            table.trusted_data(IsolateForSandbox::from_isolate(isolate)).module()
        };
        js_to_wasm_object_wasm_module(isolate, module, entry, table.type_(module), error_message)
    }

    /// {entry} is either {WasmNull} or a {WasmFuncRef}.
    pub unsafe fn set_function_table_entry(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        entry: DirectHandle<Object, Handle<Object>>,
    ) {
        if is_wasm_null(entry.deref_object()) {
            dispatch_table.clear(entry_index, NewOrExistingEntry::ExistingEntry);
            table.entries().set_value(
                entry_index as u32,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base),
                DEFAULT_MODE,
            );
            return;
        }
        let internal = <DirectHandle<WasmInternalFunction>>::with_object(
            checked_cast::<
                WasmFuncRef,
                Object,
                _,
                Tagged<WasmFuncRef>,
                CastTraitsImpl<WasmFuncRef>,
                CastTraitsWasmFuncRef,
                (),
                _,
                CastTraitsWasmFuncRef,
                (),
                _,
                _,
                _,
                _,
            >(entry.deref_object())
            .internal(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        update_dispatch_table_multiple(isolate, dispatch_table, entry_index, 1, internal);
        table.entries().set_value(entry_index as u32, entry.deref_object(), DEFAULT_MODE);
    }

    /// Note: This needs to be handlified because it can call {new_wasm_import_data}.
    pub unsafe fn set(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        index: u32,
        entry: DirectHandle<Object, Handle<Object>>,
    ) {
        // Callers need to perform bounds checks, type check, and error handling.
        // DCHECK(table->is_in_bounds(index));
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let has_dispatch_table = !dispatch_table.is_identical_to(isolate.factory().empty_wasm_dispatch_table());
        if has_dispatch_table {
            Self::set_function_table_entry(isolate, table, dispatch_table, entry_index, entry);
        } else {
            table.entries().set_value(entry_index as u32, entry.deref_object(), DEFAULT_MODE);
        }
    }

    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        let entries = <DirectHandle<FixedArray>>::with_object(table.entries(), isolate);
        // Callers need to perform bounds checks and error handling.
        // DCHECK(table->is_in_bounds(index));
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let entry =
            DirectHandle::<Object, Handle<Object>>::with_object_object(entries.get(entry_index as u32), isolate);
        if is_wasm_null(entry.deref_object()) {
            return entry;
        }
        if is_wasm_func_ref(entry.deref_object()) {
            return entry;
        }
        if !is_tuple2(entry.deref_object()) {
            return entry;
        }
        // {entry} is a placeholder for lazy initialization.
        let tuple = cast::<Tuple2, Object, _, DirectHandle<Tuple2>>(entry);
        let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
            checked_cast::<
                WasmInstanceObject,
                Object,
                _,
                Tagged<WasmInstanceObject>,
                CastTraitsImpl<WasmInstanceObject>,
                CastTraitsWasmInstanceObject,
                (),
                _,
                CastTraitsWasmInstanceObject,
                (),
                _,
                _,
                _,
                _,
            >(tuple.value1())
            .trusted_data(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        let function_index = checked_cast::<
            Smi,
            Object,
            _,
            TaggedSmi,
            CastTraitsImpl<Smi>,
            CastTraitsSmi,
            (),
            _,
            CastTraitsSmi,
            (),
            _,
            _,
            _,
            _,
        >(tuple.value2())
        .value();
        // Create a WasmInternalFunction and WasmFuncRef for the function if it does
        // not exist yet, and store it in the table.
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            isolate,
            trusted_instance_data,
            function_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        entries.set_value(entry_index as u32, TaggedObject::from_tagged_impl(func_ref.deref().base.base), DEFAULT_MODE);
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_func_ref(func_ref)
    }

    pub unsafe fn fill(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        start: u32,
        entry: DirectHandle<Object, Handle<Object>>,
        count: u32,
    ) {
        // Bounds checks must be done by the caller.
        // DCHECK_LE(start, table->current_length());
        // DCHECK_LE(count, table->current_length());
        // DCHECK_LE(start + count, table->current_length());
        for i in 0..count {
            Self::set(isolate, table, dispatch_table, start.wrapping_add(i), entry);
        }
    }
}

/// This should be checked on all code paths that write into WasmDispatchTables.
pub unsafe fn function_sig_matches_table(sig_id: CanonicalTypeIndex, table_type: CanonicalValueType) -> bool {
    rt::dcheck!(table_type.base.is_ref());
    // This code will need updating.
    // DCHECK_EQ(table_type.is_shared(), SharedFlag{false});
    // When in-sandbox data is corrupted, we can't trust the statically
    // checked types; to prevent sandbox escapes, we have to verify actual
    // types before installing the dispatch table entry. There are three
    // alternative success conditions:
    // (1) Generic "funcref" tables can hold any function entry.
    if !table_type.has_index() {
        return table_type.generic_kind() == generic_kind::FUNC;
    }
    // (2) Most function types are expected to be final, so they can be compared
    //     cheaply by canonicalized index equality.
    let canonical_index = table_type.ref_index();
    if sig_id.eq(canonical_index) {
        return true;
    }
    // (3) In the remaining cases, perform the full subtype check.
    get_wasm_engine().type_canonicalizer().is_canonical_subtype(sig_id, table_type)
}

impl WasmTableObject {
    pub unsafe fn update_dispatch_table_wasm_function(
        isolate: Ptr<Isolate>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        func: Ptr<WasmFunction>,
        target_instance_data: DirectHandle<WasmTrustedInstanceData>,
    ) {
        // The function in the target instance was imported. Use its imports
        // table to look up the ref.
        // For wasm functions, just pass the target instance data.
        let implicit_arg: DirectHandle<TrustedObject> = if func.imported {
            direct_handle_tagged::<TrustedObject, _, Handle_2<TrustedObject>>(
                trusted_cast::<TrustedObject, Object, _, Tagged<TrustedObject>>(
                    target_instance_data.dispatch_table_for_imports().implicit_arg(func.func_index as i32),
                ),
                isolate,
            )
        } else {
            <DirectHandle<TrustedObject>>::from_direct_handle_wasm_trusted_instance_data(target_instance_data)
        };
        let target_module = target_instance_data.module();
        let sig_id = target_module.canonical_sig_id(func.sig_index);
        sbxcheck!(
            function_sig_matches_table(sig_id, dispatch_table.table_type()),
            c"FunctionSigMatchesTable(sig_id, dispatch_table->table_type())"
        );
        rt::object!(
            optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>,
            maybe_wrapper =
                target_instance_data.dispatch_table_for_imports().maybe_get_wrapper_handle(func.func_index as i32)
        );
        if maybe_wrapper.to_bool() {
            dispatch_table.set_for_wrapper(
                entry_index,
                checked_cast_tagged::<WasmImportData, _, _, CastTraitsWasmImportData, _>(implicit_arg.deref()),
                shared_ptr::new_copy(*(*maybe_wrapper).deref_mut()),
                sig_id,
                NewOrExistingEntry::ExistingEntry,
            );
        } else {
            dispatch_table.set_for_non_wrapper(
                entry_index,
                checked_cast_tagged::<WasmTrustedInstanceData, _, _, CastTraitsWasmTrustedInstanceData, _>(
                    implicit_arg.deref(),
                ),
                target_instance_data.get_call_target(func.func_index),
                sig_id,
                NewOrExistingEntry::ExistingEntry,
            );
        }
    }

    pub unsafe fn update_dispatch_table(
        isolate: Ptr<Isolate>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        capi_function: DirectHandle<WasmCapiFunction>,
    ) {
        let func_data = <DirectHandle<WasmCapiFunctionData>>::with_object(
            capi_function.shared().wasm_capi_function_data(),
            isolate,
        );
        let sig = func_data.internal().sig();
        // DCHECK(wasm::get_type_canonicalizer()->Contains(sig));
        let cache = get_wasm_import_wrapper_cache();
        let kind = ImportCallKind::WasmToCapi;
        let param_count = sig.parameter_count() as i32;
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            wrapper_handle =
                cache.get_compiled(isolate, ImportWrapperCacheKey::new(kind, sig, param_count, Suspend::NoSuspend))
        );
        let implicit_arg =
            trusted_cast::<WasmImportData, Union<WasmTrustedInstanceData, WasmImportData>, _, Tagged<WasmImportData>>(
                func_data.internal().implicit_arg(),
            );
        sbxcheck!(
            function_sig_matches_table(sig.index(), dispatch_table.table_type()),
            c"FunctionSigMatchesTable(sig->index(), dispatch_table->table_type())"
        );
        // V8_ENABLE_DRUMBRAKE
        dispatch_table.set_for_wrapper(
            entry_index,
            implicit_arg,
            shared_ptr::new_copy(wrapper_handle),
            sig.index(),
            NewOrExistingEntry::ExistingEntry,
        );
        // DCHECK(!v8_flags.wasm_jitless);
    }

    pub unsafe fn set_function_table_placeholder(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        entry_index: i32,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_index: i32,
    ) {
        // Put (instance, func_index) as a Tuple2 into the entry_index.
        // The {WasmExportedFunction} will be created lazily.
        // Allocate directly in old space as the tuples are typically long-lived, and
        // we create many of them, which would result in lots of GC when initializing
        // large tables.
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(trusted_instance_data.has_instance_object(), c"trusted_instance_data->has_instance_object()");
        let tuple = isolate.factory().new_tuple2(
            DirectHandle::from_direct_handle_wasm_instance_object(direct_handle_tagged(
                trusted_instance_data.instance_object(),
                isolate,
            )),
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(func_index), isolate)),
            AllocationType::Old,
        );
        table.entries().set_value(
            entry_index as u32,
            TaggedObject::from_tagged_impl(tuple.deref().base.base),
            DEFAULT_MODE,
        );
    }
}

impl WasmSuspendingObject {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        callable: DirectHandle<JSReceiver>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let suspending_ctor =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_suspending_constructor(), isolate);
        let suspending_obj = cast::<Self, JSObject, _, DirectHandle<Self>>(new_wasm_js_object(
            isolate,
            maybe_map,
            suspending_ctor,
            AllocationType::Young,
        ));
        suspending_obj.set_callable(callable.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        suspending_obj
    }
}

pub unsafe fn set_instance_memory(
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    mut backing_store: shared_ptr<BackingStore>,
    memory_index: u32,
) {
    let _backing_store = rt::guard(backing_store.p());
    let module = trusted_instance_data.module();
    let memory = module.memories.index(memory_index as usize);
    let use_trap_handler = matches!(memory.bounds_checks, BoundsCheckStrategy::TrapHandler);
    // ArrayBuffers allocated for Wasm do always have a BackingStore.
    rt::check!(!eq_value_ptrrtcvoid(backing_store, Ptr::null()), v8_fatal, c"(backing_store) != nullptr");
    check!(backing_store.is_wasm_memory(), c"backing_store->is_wasm_memory()");
    // Wasm modules compiled to use the trap handler don't have bounds checks,
    // so they must have a memory that has guard regions.
    // Note: This CHECK can fail when in-sandbox corruption modified a
    // WasmMemoryObject. We currently believe that this would at worst
    // corrupt the contents of other Wasm memories or ArrayBuffers, but having
    // this CHECK in release mode is nice as an additional layer of defense.
    rt::check!(
        !use_trap_handler || *backing_store.has_guard_regions().to_ref(),
        v8_fatal,
        c"use_trap_handler implies backing_store->has_guard_regions()"
    );
    // For Wasm memories, use the actual BackingStore's start and length.
    // This allows us to use this method even when {buffer} hasn't been
    // updated yet after a {memory.grow} instruction on another thread.
    let byte_length = backing_store.byte_length(MEMORY_ORDER_RELAXED);
    let base_address = backing_store.buffer_start().cast::<u8>();
    // We checked this before, but a malicious worker thread with an in-sandbox
    // corruption primitive could have modified it since then.
    sbxcheck_ge!(byte_length, memory.min_memory_size, c"byte_length >= memory.min_memory_size");
    let p = memory.is_shared.p();
    let a = backing_store.is_shared();
    let _cmp = cmp_eq_impl_6(*p, a);
    rt::check!(_cmp, v8_fatal, c"memory.is_shared == backing_store->is_shared()");
    // For shared memories, store the address of the atomic byte_length so that
    // JIT bounds checks and memory.size can observe dynamic growth atomically.
    let size_or_address: usize =
        if *memory.is_shared.to_ref() { backing_store.byte_length_address().raw() as usize } else { byte_length };
    trusted_instance_data.set_raw_memory(memory_index, base_address, size_or_address);
}

impl WasmMemoryObject {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        maybe_buffer: MaybeDirectHandle<JSArrayBuffer>,
        mut backing_store: shared_ptr<BackingStore>,
        maximum: i32,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let _backing_store = rt::guard(backing_store.p());
        rt::dcheck!(maximum == Self::NO_MAXIMUM || maximum >= 0);
        const { assert!(SPEC_MAX_MEMORY32_PAGES <= MAX_INT as usize) };
        const { assert!(SPEC_MAX_MEMORY64_PAGES <= MAX_INT as usize) };
        rt::dcheck!(
            maximum as i128
                <= if matches!(address_type, AddressType::I64) {
                    SPEC_MAX_MEMORY64_PAGES
                } else {
                    SPEC_MAX_MEMORY32_PAGES
                } as i128
        );
        // Note: On serialization, we set up a `WasmMemoryObject` without AB and
        // without backing store; they are created and linked later.
        let byte_size: usize = if backing_store.to_bool() {
            backing_store.byte_length(MEMORY_ORDER_RELAXED)
        } else if !maybe_buffer.is_empty() {
            maybe_buffer.to_handle_checked().get_byte_length()
        } else {
            0
        };
        let managed_backing_store =
            <DirectHandle<CppGCManaged<BackingStore>>>::from_handle(CppGCManaged::<BackingStore>::create(
                isolate,
                byte_size,
                shared_ptr::new_copy(backing_store),
                AllocationType::Old,
            ));
        let memory_ctor =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_memory_constructor(), isolate);
        let memory_object = cast::<Self, JSObject, _, DirectHandle<Self>>(new_wasm_js_object(
            isolate,
            maybe_map,
            memory_ctor,
            AllocationType::Old,
        ));
        memory_object.set_array_buffer(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        memory_object.set_managed_backing_store(managed_backing_store.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        memory_object.set_maximum_pages(maximum);
        memory_object.set_address_type(address_type);
        memory_object.set_padding_for_flags_0(0);
        memory_object.set_padding_for_flags_1(0);
        memory_object.set_instances(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_weak_array_list()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut buffer = <DirectHandle<JSArrayBuffer>>::new();
        if maybe_buffer.to_handle(buffer.p()) {
            // DCHECK_EQ(backing_store, buffer->get_backing_store());
            // DCHECK(!backing_store || buffer->is_shared() == backing_store->is_shared());
            Self::set_new_buffer(isolate, memory_object, buffer);
        } else if backing_store.to_bool() && *backing_store.is_shared().to_ref() {
            // Only Wasm memory can be shared (in contrast to asm.js memory).
            // DCHECK(backing_store->is_wasm_memory());
            GlobalBackingStoreRegistry::add_shared_wasm_memory_object(
                isolate,
                shared_ptr::new_copy(backing_store),
                memory_object,
            );
        }
        memory_object
    }

    pub unsafe fn make_i32(
        isolate: Ptr<Isolate>,
        initial: i32,
        maximum: i32,
        shared: SharedFlag,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<Self> {
        let has_maximum = maximum != Self::NO_MAXIMUM;
        let engine_maximum: i32 =
            if matches!(address_type, AddressType::I64) { max_mem64_pages() as i32 } else { max_mem32_pages() as i32 };
        if initial > engine_maximum {
            return MaybeDirectHandle::new();
        }
        let heuristic_maximum: i32 = if has_maximum { engine_maximum.min(maximum) } else { engine_maximum };
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate_wasm_memory(isolate, initial as usize, heuristic_maximum as usize, if matches!(address_type, AddressType::I32) { WasmMemoryFlag::WasmMemory32 } else { WasmMemoryFlag::WasmMemory64 }, shared));
        if !backing_store.to_bool() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(Self::make(
            isolate,
            MaybeDirectHandle::new(),
            shared_ptr::from_unique_ptr(backing_store.p()),
            maximum,
            address_type,
            maybe_map,
        ))
    }

    pub unsafe fn use_in_instance(
        isolate: Ptr<Isolate>,
        memory: DirectHandle<Self>,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        memory_index_in_instance: u32,
    ) {
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = Ptr::to(&mut rt::scoped(memory.backing_store()).0).as_shared_ptr_move()
        );
        if *trusted_instance_data.module().memories.index(memory_index_in_instance as usize).is_shared.to_ref() {
            // Keep the shared BackingStore alive in trusted space so that
            // WasmTrustedInstanceData's raw pointer to BackingStore::byte_length
            // cannot dangle if in-sandbox references are overwritten.
            // Pass 0 as estimated_size because the WasmMemoryObject's
            // CppGCManaged<BackingStore> already accounts for external memory.
            let managed_backing_store =
                TrustedManaged::<BackingStore>::from(isolate, 0, shared_ptr::new_copy(backing_store));
            trusted_instance_data.shared_memory_backing_stores().set_value(
                memory_index_in_instance,
                TaggedUnion::from_tagged(managed_backing_store.deref()),
                DEFAULT_MODE,
            );
        } else {
            // Shared memories always grow in place, so only non-shared memories need to
            // track their using instances for updating on grow.
            let mut instances = <DirectHandle<WeakArrayList>>::with_object(memory.instances(), isolate);
            let weak_instance_object = MaybeObjectDirectHandle::weak_tagged(
                TaggedObject::from_tagged_impl(trusted_instance_data.instance_object().base.base),
                isolate,
            );
            instances = WeakArrayList::append(isolate, instances, weak_instance_object, AllocationType::Young);
            memory.set_instances(instances.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        set_instance_memory(
            trusted_instance_data.deref(),
            shared_ptr::new_move(backing_store.p()),
            memory_index_in_instance,
        );
    }

    /// Assign a new (grown) buffer to this memory, also updating the shortcut
    /// fields of all instances that use this memory.
    pub unsafe fn set_new_buffer(
        isolate: Ptr<Isolate>,
        memory: DirectHandle<Self>,
        new_buffer: DirectHandle<JSArrayBuffer>,
    ) {
        let is_shared = new_buffer.is_shared();
        let is_resizable = new_buffer.is_resizable_by_js();
        if *is_shared.to_ref() {
            if *is_resizable.to_ref() {
                // GSABs read the byte length from the backing store. Fix this before
                // doing any allocation, as allocations can trigger GC and GC will fail
                // with a DCHECK if a byte length is still set.
                new_buffer.set_byte_length(0);
            }
            // Per spec, freeze the buffer. This cannot fail.
            JSReceiver::set_integrity_level(
                isolate,
                DirectHandle::from_direct_handle_js_array_buffer(new_buffer),
                FROZEN,
                ShouldThrow::DontThrow,
            )
            .check();
            // Only Wasm memory can be shared, and it always has a backing store.
            rt::scoped!(shared_ptr<BackingStore>, backing_store = new_buffer.get_backing_store());
            // DCHECK(backing_store->is_wasm_memory());
            GlobalBackingStoreRegistry::add_shared_wasm_memory_object(
                isolate,
                shared_ptr::new_copy(backing_store),
                memory,
            );
        }
        if *is_resizable.to_ref() {
            memory.fix_up_resizable_array_buffer(new_buffer.deref());
        }
        memory.set_array_buffer(TaggedUnion::from_tagged(new_buffer.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Memorize a link from the JSArrayBuffer to its owning WasmMemoryObject
        // instance.
        let symbol = <DirectHandle<Symbol>>::from_handle(isolate.factory().array_buffer_wasm_memory_symbol());
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_array_buffer(new_buffer),
            DirectHandle::from_direct_handle_symbol(symbol),
            DirectHandle::from_direct_handle_wasm_memory_object(memory),
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
    }

    /// Updates all WebAssembly instances that use this (non-shared) Memory, after
    /// growing the memory. Shared memories do not need to update instances because
    /// their buffer start and byte_length address never change.
    pub unsafe fn update_instances(&self, isolate: Ptr<Isolate>) {
        // set_instance_memory has an SBXCHECK for this later.
        // DCHECK(!backing_store()->is_shared());
        let instances = self.instances();
        let instances_len = *Ptr::to(&mut instances.length()).value_move();
        for i in 0..instances_len {
            let elem = instances.get(i);
            if elem.is_cleared_weak() {
                continue;
            }
            let instance_object = cast::<WasmInstanceObject, HeapObject, _, Tagged<WasmInstanceObject>>(
                elem.get_heap_object_assume_weak_weak(),
            );
            let trusted_data = instance_object.trusted_data(IsolateForSandbox::from_isolate(isolate));
            // TODO(clemensb): Avoid the iteration by also remembering the memory index
            // if we ever see larger numbers of memories.
            let memory_objects = trusted_data.memory_objects();
            let num_memories = *Ptr::to(&mut memory_objects.ulength()).value_move();
            for mem_idx in 0..num_memories {
                if memory_objects.get(mem_idx).eq(Tagged::from_ptr(self.p()).base.base) {
                    set_instance_memory(
                        trusted_data,
                        Ptr::to(&mut rt::scoped(self.backing_store()).0).as_shared_ptr_move(),
                        mem_idx,
                    );
                }
            }
        }
    }

    /// Fix up a resizable ArrayBuffer that exposes Wasm memory.
    ///
    /// Usually, an ArrayBuffer is setup from metadata on its BackingStore.
    /// However, ABs that are actually WebAssembly memories may have metadata that
    /// diverge from their BackingStore's.
    ///
    /// SABs' is_resizable_by_js may be true even when the BackingStore's
    /// equivalent field is false. This happens when there are both growable and
    /// non-growable SABs pointing to the same shared WebAssembly memory.
    ///
    /// AB and SABs' max_byte_length is the requested max passed to the
    /// WebAssembly.Memory constructor, while the BackingStore's max is an
    /// engine-determined heuristic that may be smaller.
    ///
    /// Both divergences are impossible for JS-created buffers.
    pub unsafe fn fix_up_resizable_array_buffer(&self, new_buffer: Tagged<JSArrayBuffer>) {
        rt::dcheck!(self.has_maximum_pages());
        // DCHECK(new_buffer->is_resizable_by_js());
        // DCHECK_IMPLIES(new_buffer->is_shared(), new_buffer->byte_length_unchecked() == 0);
        // Unlike JS-created resizable buffers, Wasm memories' backing store maximum
        // may differ from the exposed maximum.
        let max_byte_length = (self.maximum_pages() as usize).wrapping_mul(WASM_PAGE_SIZE);
        new_buffer.set_max_byte_length(max_byte_length);
    }

    /// Makes a new buffer backed by backing_store and update all the links.
    /// The resizability of the new AB is determined by the bit on the backing
    /// store, except if `override_resizable` is given (for shared ABs where the
    /// bit on the backing store is not authoritative).
    pub unsafe fn refresh_buffer(
        isolate: Ptr<Isolate>,
        memory_object: DirectHandle<Self>,
        mut backing_store: CppGCManagedPtr<BackingStore>,
        override_resizable: optional_3<ResizableFlag>,
    ) -> DirectHandle<JSArrayBuffer> {
        let _backing_store = rt::guard(backing_store.p());
        // DCHECK_EQ(backing_store.raw(), memory_object->backing_store().raw());
        let bs_shared = backing_store.arrow_mut().is_shared();
        // DCHECK_IMPLIES(override_resizable.has_value(), bs_shared);
        let new_buffer: DirectHandle<JSArrayBuffer>;
        if *bs_shared.to_ref() {
            new_buffer = <DirectHandle<JSArrayBuffer>>::from_handle(
                isolate.factory().new_js_shared_array_buffer(backing_store.as_shared_ptr()),
            );
            if override_resizable.base.has_value() {
                new_buffer.set_is_resizable_by_js(*override_resizable.deref_mut_2());
            }
        } else {
            new_buffer = <DirectHandle<JSArrayBuffer>>::from_handle(
                isolate.factory().new_js_array_buffer(backing_store.as_shared_ptr_move(), AllocationType::Young),
            );
        }
        Self::set_new_buffer(isolate, memory_object, new_buffer);
        new_buffer
    }

    pub unsafe fn grow(
        isolate: Ptr<Isolate>,
        memory_object: DirectHandle<Self>,
        mut pages: u32,
        mode: GrowMode,
    ) -> i32 {
        rt::scoped!(CppGCManagedPtr<BackingStore>, backing_store = memory_object.backing_store());
        // DCHECK_NOT_NULL(backing_store);
        let mut maybe_old_buffer = <DirectHandle<JSArrayBuffer>>::new();
        let has_old_buffer = try_cast_direct_handle_union::<_, _, TaggedHeapObject, CastTraitsJSArrayBuffer>(
            direct_handle_tagged::<Union<JSArrayBuffer, Undefined>, _, Handle<Union<JSArrayBuffer, Undefined>>>(
                memory_object.array_buffer(),
                isolate,
            ),
            maybe_old_buffer.p(),
        );
        // Check for maximum memory size.
        // Note: The {wasm::max_mem_pages()} limit is already checked in
        // {BackingStore::copy_wasm_memory}, and is irrelevant for
        // {grow_wasm_memory_in_place} because memory is never allocated with more
        // capacity than that limit.
        let old_size = backing_store.arrow_mut().byte_length(MEMORY_ORDER_SEQ_CST);
        rt::dcheck!(0 == old_size % WASM_PAGE_SIZE);
        let mut old_pages = old_size / WASM_PAGE_SIZE;
        let mut max_pages = if memory_object.is_memory64() { max_mem64_pages() } else { max_mem32_pages() } as usize;
        if memory_object.has_maximum_pages() {
            max_pages = max_pages.min(memory_object.maximum_pages() as usize);
        }
        rt::dcheck!(max_pages >= old_pages);
        if if matches!(mode, GrowMode::GrowTo) {
            pages as usize > max_pages
        } else {
            pages as usize > max_pages.wrapping_sub(old_pages)
        } {
            return -1;
        }
        let must_grow_in_place = *backing_store.arrow_mut().is_shared().to_ref()
            || *backing_store.arrow_mut().has_guard_regions().to_ref()
            || *backing_store.arrow_mut().is_resizable_by_js().to_ref()
            || pages == 0;
        // Disallow growing unshared memories during API interrupts (such as
        // inspector pauses or debugger stepping). Growing and relocating the memory
        // backing store at this point would invalidate cached memory base pointers in
        // compiled loop code, leading to a Use-after-Free, and even in-place growth
        // of unshared memories would invalidate cached memory sizes in compiled loop
        // code.
        if isolate.is_executing_api_interrupt()
            && !*backing_store.arrow_mut().is_shared().to_ref()
            && if matches!(mode, GrowMode::GrowTo) { pages as usize > old_pages } else { pages != 0 }
        {
            return -1;
        }
        let try_grow_in_place = must_grow_in_place || !V8_FLAGS.stress_wasm_memory_moving.to_value();
        let result_inplace: optional_2<usize> = if try_grow_in_place {
            backing_store.arrow_mut().grow_wasm_memory_in_place(isolate, pages as usize, max_pages, mode)
        } else {
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        };
        if must_grow_in_place && !result_inplace.has_value() {
            // There are different limits per platform, thus crash if the correctness
            // fuzzer is running.
            if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
                fatal_no_security_impact(c"could not grow wasm memory".p(), rt::va!());
            }
            return -1;
        }
        if matches!(mode, GrowMode::GrowTo) {
            // DCHECK(result_inplace.has_value());
            old_pages = *result_inplace.value_mut();
            if old_pages > pages as usize {
                return old_pages as i32;
            }
            pages = pages.wrapping_sub(old_pages as u32);
        }
        // Handle shared memory first.
        if *backing_store.arrow_mut().is_shared().to_ref() {
            // DCHECK(result_inplace.has_value());
            backing_store.arrow_mut().broadcast_shared_wasm_memory_grow(isolate);
            if pages > 0 {
                if has_old_buffer && !*maybe_old_buffer.is_resizable_by_js().to_ref() {
                    // Independent of potential concurrent grows in other threads: After we
                    // grew the shared memory, broadcasting should have reset the
                    // ArrayBuffer so we reallocate it on the next access to the `buffer`
                    // property of the Wasm memory.
                    check!(
                        is_undefined(memory_object.array_buffer().base),
                        c"IsUndefined(memory_object->array_buffer())"
                    );
                }
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                memory_object.managed_backing_store().update_estimated_size(
                    bit_ceil(backing_store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED)),
                    isolate,
                );
            }
            // As {old_pages} was read racefully, we return here the synchronized
            // value provided by {grow_wasm_memory_in_place}, to provide the atomic
            // read-modify-write behavior required by the spec.
            // success
            return *result_inplace.value_mut() as i32;
        }
        let new_pages = old_pages.wrapping_add(pages as usize);
        // Check for overflow (should be excluded via {max_pages} above).
        rt::dcheck!(old_pages <= new_pages);
        // Check if the non-shared memory could grow in-place.
        if result_inplace.has_value() {
            if has_old_buffer && *maybe_old_buffer.is_resizable_by_js().to_ref() {
                maybe_old_buffer.set_byte_length(new_pages.wrapping_mul(WASM_PAGE_SIZE));
            } else if has_old_buffer {
                JSArrayBuffer::detach(maybe_old_buffer, true, DirectHandle::new()).check();
                memory_object.set_array_buffer(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            memory_object.update_instances(isolate);
            // DCHECK_EQ(result_inplace.value(), old_pages);
            if pages > 0 {
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                memory_object.managed_backing_store().update_estimated_size(
                    bit_ceil(backing_store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED)),
                    isolate,
                );
            }
            // success
            return *result_inplace.value_mut() as i32;
        }
        // DCHECK(!has_old_buffer || !maybe_old_buffer->is_resizable_by_js());
        // We should only try growing by copying if we actually grow.
        rt::dcheck!(old_pages < new_pages);
        // Try allocating a new backing store and copying.
        // To avoid overall quadratic complexity of many small grow operations, we
        // grow by at least 0.5 MB + 12.5% of the existing memory size.
        // These numbers are kept small because we must be careful about address
        // space consumption on 32-bit platforms.
        let min_growth = old_pages.wrapping_add(8).wrapping_add(old_pages >> 3);
        // First apply {min_growth}, then {max_pages}. The order is important, because
        // {min_growth} can be bigger than {max_pages}, and in that case we want to
        // cap to {max_pages}.
        let new_capacity = max_pages.min(new_pages.max(min_growth));
        rt::dcheck!(new_pages <= new_capacity);
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, new_backing_store = backing_store.arrow_mut().copy_wasm_memory(isolate, new_pages, new_capacity, if memory_object.is_memory64() { WasmMemoryFlag::WasmMemory64 } else { WasmMemoryFlag::WasmMemory32 }));
        if !new_backing_store.to_bool() {
            // Crash on out-of-memory if the correctness fuzzer is running.
            if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
                fatal_no_security_impact(c"could not grow wasm memory".p(), rt::va!());
            }
            // Set the non-determinism flag in the WasmEngine.
            WasmEngine::set_had_nondeterminism();
            return -1;
        }
        // DCHECK_EQ(backing_store.raw(), memory_object->backing_store().raw());
        let new_byte_length = new_backing_store.byte_length(MEMORY_ORDER_RELAXED);
        // Report the grown memory size rounded up to the next power of two to avoid
        // triggering too many GCs when growing memory in a loop.
        memory_object.managed_backing_store().set_managed_object::<{ TypeIdForManaged::<BackingStore>::VALUE as u32 }>(
            shared_ptr::from_unique_ptr(new_backing_store.p()),
            isolate,
            bit_ceil(new_byte_length),
        );
        if has_old_buffer {
            JSArrayBuffer::detach(maybe_old_buffer, true, DirectHandle::new()).check();
            memory_object.set_array_buffer(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        memory_object.update_instances(isolate);
        // success
        old_pages as i32
    }

    pub unsafe fn get_array_buffer(
        isolate: Ptr<Isolate>,
        memory_object: DirectHandle<Self>,
    ) -> DirectHandle<JSArrayBuffer> {
        let buffer: DirectHandle<JSArrayBuffer> = if is_undefined(memory_object.array_buffer().base) {
            Self::refresh_buffer(isolate, memory_object, memory_object.backing_store(), optional_3::new())
        } else {
            <DirectHandle<JSArrayBuffer>>::from_handle(handle::<_, Handle_2<JSArrayBuffer>>(
                cast::<JSArrayBuffer, Union<JSArrayBuffer, Undefined>, _, Tagged<JSArrayBuffer>>(
                    memory_object.array_buffer(),
                ),
                isolate,
            ))
        };
        // DCHECK_EQ(memory_object->backing_store(), buffer->get_backing_store());
        // DCHECK_EQ(memory_object->backing_store()->is_shared(), buffer->is_shared());
        // DCHECK_EQ(memory_object->backing_store()->is_resizable_by_js().value(), !buffer->is_shared() &&
        //     buffer->is_resizable_by_js());
        buffer
    }

    /// Changes resizability of the attached ArrayBuffer.
    /// Detaches the existing buffer if it is not shared.
    pub unsafe fn change_array_buffer_resizability(
        isolate: Ptr<Isolate>,
        memory_object: DirectHandle<Self>,
        new_resizability: ResizableFlag,
    ) -> DirectHandle<JSArrayBuffer> {
        let mut buffer = <DirectHandle<JSArrayBuffer>>::new();
        if try_cast_direct_handle_union::<_, _, TaggedHeapObject, CastTraitsJSArrayBuffer>(
            direct_handle_tagged::<Union<JSArrayBuffer, Undefined>, _, Handle<Union<JSArrayBuffer, Undefined>>>(
                memory_object.array_buffer(),
                isolate,
            ),
            buffer.p(),
        ) && eq(buffer.is_resizable_by_js(), new_resizability)
        {
            // The existing AB meets the requirement.
            return buffer;
        }
        rt::scoped!(CppGCManagedPtr<BackingStore>, backing_store = memory_object.backing_store());
        // For shared memory the flag on the backing store is not authoritative.
        // Since the AB is never detached, we just update the AB and use that as the
        // authoritative source of resizability.
        // DCHECK_IMPLIES(backing_store->is_shared(), !backing_store->is_resizable_by_js());
        if *backing_store.arrow_mut().is_shared().to_ref() {
            return Self::refresh_buffer(
                isolate,
                memory_object,
                CppGCManagedPtr::new_move(backing_store.p()),
                optional_3::from_value_2(new_resizability),
            );
        }
        // Potentially update the bit on the backing store and detach the old buffer.
        if !eq(backing_store.arrow_mut().is_resizable_by_js(), new_resizability) {
            backing_store.arrow_mut().make_wasm_memory_resizable_by_js(new_resizability);
            if !buffer.is_null() {
                JSArrayBuffer::detach(buffer, true, DirectHandle::new()).check();
            }
        }
        // Finally make a new buffer which uses the potentially updated bit on the
        // backing store.
        Self::refresh_buffer(isolate, memory_object, CppGCManagedPtr::new_move(backing_store.p()), optional_3::new())
    }
}

impl WasmGlobalObject {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        maybe_buffer: MaybeDirectHandle<Union<ByteArray, FixedArray>>,
        type_: ValueType,
        mut offset: i32,
        is_mutable: bool,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<Self> {
        let global_ctor =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_global_constructor(), isolate);
        let mut buffer = DirectHandleByteArray::new();
        if !maybe_buffer.to_handle_direct_handle_ptr(buffer.p()) {
            // If no buffer was provided, create one.
            check_eq!(0, offset, c"0 == offset");
            if type_.is_ref() {
                offset = MIN_REF_OFFSET_FROM_TAGGED_BUFFER;
                buffer = DirectHandleByteArray::from_handle_fixed_array(isolate.factory().new_fixed_array(
                    1,
                    AllocationType::Old,
                    AllocationHint::new(),
                ));
            } else {
                offset = MIN_NUM_OFFSET_FROM_TAGGED_BUFFER;
                let byte_buffer = <DirectHandle<ByteArray>>::from_handle(isolate.factory().new_byte_array(
                    type_.value_kind_size() as u32,
                    AllocationType::Old,
                    AllocationAlignment::TaggedAligned,
                ));
                fill_u8(byte_buffer.begin(), byte_buffer.end(), Ptr::to(&mut 0));
                buffer = DirectHandleByteArray::from_direct_handle_byte_array(byte_buffer);
            }
        }
        // `offset` needs to be within the data part of `buffer`.
        rt::dcheck!(
            if type_.base.is_ref() { MIN_REF_OFFSET_FROM_TAGGED_BUFFER } else { MIN_NUM_OFFSET_FROM_TAGGED_BUFFER }
                <= offset
        );
        // DCHECK_LE(offset + type.value_kind_size(), buffer->Size() - HEAP_OBJECT_TAG);
        let global_obj = cast::<Self, JSObject, _, DirectHandle<Self>>(new_wasm_js_object(
            isolate,
            maybe_map,
            global_ctor,
            AllocationType::Young,
        ));
        // Disallow GC until all fields have acceptable types.
        if !trusted_data.is_null() {
            global_obj.set_trusted_data(trusted_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            global_obj.clear_trusted_data();
        }
        global_obj.set_unsafe_type(type_);
        global_obj.set_offset(offset);
        global_obj.set_is_mutable(is_mutable as i32);
        global_obj.set_buffer(buffer.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeDirectHandle::from_direct_handle(global_obj)
    }
}

pub const MIN_REF_OFFSET_FROM_TAGGED_BUFFER: i32 =
    offset_of!(FixedArray, flexible_array_member_data) as i32 + 0 * ELEMENT_SIZE - HEAP_OBJECT_TAG;

pub const MIN_NUM_OFFSET_FROM_TAGGED_BUFFER: i32 = offset_of!(ByteArray, flexible_array_member_data) as i32
    + 0 * fixed_primitive_array::ELEMENT_SIZE
    - HEAP_OBJECT_TAG;

impl ImportedFunctionEntry {
    pub unsafe fn set_wasm_to_wrapper(
        &self,
        isolate: Ptr<Isolate>,
        callable: DirectHandle<JSReceiver>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
        suspend: Suspend,
        sig: Ptr<CanonicalSig>,
    ) {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        let import_data = isolate.factory().new_wasm_import_data(
            DirectHandle::from_direct_handle_js_receiver(callable),
            suspend,
            MaybeDirectHandle::from_direct_handle(self.importing_instance_data),
            sig,
        );
        let dispatch_table = self.importing_instance_data.dispatch_table_for_imports();
        // V8_ENABLE_DRUMBRAKE
        dispatch_table.set_for_wrapper(
            self.index,
            import_data.deref(),
            shared_ptr::new_move(wrapper_handle.p()),
            NewOrExistingEntry::NewEntry,
        );
    }

    /// Initialize this entry as a call to a re-exported JS function, reusing the
    /// existing WasmImportData and import wrapper from the exporting instance.
    pub unsafe fn set_reexported_js_function(
        &self,
        import_data: Tagged<WasmImportData>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        // DCHECK(!v8_flags.wasm_jitless);
        // DCHECK_NOT_NULL(wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        self.importing_instance_data.dispatch_table_for_imports().set_for_wrapper(
            self.index,
            import_data,
            shared_ptr::new_move(wrapper_handle.p()),
            NewOrExistingEntry::NewEntry,
        );
    }

    /// Initialize this entry as a Wasm to Wasm call.
    pub unsafe fn set_wasm_to_wasm(
        &self,
        target_instance_data: Tagged<WasmTrustedInstanceData>,
        call_target: WasmCodePointer,
    ) {
        let dispatch_table = self.importing_instance_data.dispatch_table_for_imports();
        // V8_ENABLE_DRUMBRAKE
        dispatch_table.set_for_non_wrapper(
            self.index,
            target_instance_data,
            call_target,
            NewOrExistingEntry::ExistingEntry,
        );
    }

    /// Returns an empty Tagged<Object>() if no callable is available, a JSReceiver
    /// otherwise.
    pub unsafe fn maybe_callable(&self) -> TaggedObject {
        let data = self.implicit_arg();
        if !is::<
            Object,
            _,
            CastTraitsImpl<WasmImportData>,
            CastTraitsWasmImportData,
            (),
            _,
            CastTraitsWasmImportData,
            (),
            _,
            _,
            _,
            _,
        >(data)
        {
            return TaggedObject::new();
        }
        let import_data = trusted_cast::<WasmImportData, Object, _, Tagged<WasmImportData>>(data);
        TaggedObject::from_tagged_impl(import_data.callable().base.base)
    }

    pub unsafe fn callable(&self) -> Tagged<JSReceiver> {
        cast::<JSReceiver, Union<JSReceiver, Undefined>, _, _>(
            trusted_cast::<WasmImportData, Object, _, Tagged<WasmImportData>>(self.implicit_arg()).callable(),
        )
    }

    pub unsafe fn implicit_arg(&self) -> TaggedObject {
        self.importing_instance_data.dispatch_table_for_imports().implicit_arg(self.index)
    }

    pub unsafe fn target(&self) -> WasmCodePointer {
        self.importing_instance_data.dispatch_table_for_imports().target(self.index)
    }
}

impl WasmTrustedInstanceData {
    /// Sets memory base and size/address for {memory_index}.
    /// For unshared memories, {size_or_address} is the byte length.
    /// For shared memories, it is the Address of the backing store's atomic
    /// byte_length (std::atomic<size_t>*), and shared_memory_backing_stores()
    /// must already hold the corresponding TrustedManaged<BackingStore> at
    /// {memory_index}. To read the actual byte length, callers must use
    /// memory_size(index).
    pub unsafe fn set_raw_memory(&self, memory_index: u32, mem_start: Ptr<u8>, size_or_address: usize) {
        let _cmp = (memory_index as usize) < self.module().memories.size();
        rt::check!(_cmp, v8_fatal, c"memory_index < module()->memories.size()");
        if !*self.module().memories.index(memory_index as usize).is_shared.to_ref() {
            check_le!(size_or_address, (if self.module().memories.index(memory_index as usize).is_memory64() { max_mem64_bytes() } else { max_mem32_bytes() }), c"size_or_address <= module()->memories[memory_index].is_memory64() ? wasm::max_mem64_bytes() : wasm::max_mem32_bytes()");
        } else {
            let _cmp = size_or_address != NULL_ADDRESS;
            rt::check!(_cmp, v8_fatal, c"size_or_address != kNullAddress");
            check!(is_aligned(size_or_address, align_of::<usize>()), c"IsAligned(size_or_address, alignof(size_t))");
            // Verify that the shared BackingStore is kept alive in trusted space.
            check_lt!(
                memory_index,
                *Ptr::to(&mut TrustedFixedArrayBase::ulength(&self.shared_memory_backing_stores())).value_move(),
                c"memory_index < shared_memory_backing_stores()->ulength().value()"
            );
            let backing_store_obj = self.shared_memory_backing_stores().get(memory_index).base;
            check_eq!(size_or_address, (*trusted_cast::<TrustedManaged<BackingStore>, Object, _, Tagged<TrustedManaged<BackingStore>>>(backing_store_obj).arrow()).raw(DisallowGarbageCollection::new()).byte_length_address().raw() as usize, c"size_or_address == reinterpret_cast<Address>( TrustedCast<TrustedManaged<BackingStore>>(backing_store_obj) ->raw(DisallowGarbageCollection{}) ->byte_length_address())");
        }
        // All memory bases and sizes (or addresses of atomic sizes for shared
        // memories) are stored in a TrustedFixedAddressArray.
        let bases_and_sizes = self.memory_bases_and_sizes();
        bases_and_sizes.set(memory_index.wrapping_mul(2), mem_start.raw() as usize);
        bases_and_sizes.set(memory_index.wrapping_mul(2).wrapping_add(1), size_or_address);
        // Memory 0 has fast-access fields.
        if memory_index == 0 {
            self.set_memory0_start(mem_start);
            self.set_memory0_size_or_address(size_or_address);
        }
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        module_object: DirectHandle<WasmModuleObject>,
        mut native_module: shared_ptr<NativeModule>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let _native_module = rt::guard(native_module.p());
        // We don't read the NativeModule from the WasmModuleObject here to guard
        // against swapping attacks.
        // DCHECK_EQ(native_module.get(), module_object->native_module().raw());
        // Do first allocate all objects that will be stored in instance fields,
        // because otherwise we would have to allocate when the instance is not fully
        // initialized yet, which can lead to heap verification errors.
        let module = native_module.module();
        let num_imported_functions = module.num_imported_functions;
        let dispatch_table_for_imports =
            isolate.factory().new_wasm_dispatch_table_for_imports(num_imported_functions as i32);
        let well_known_imports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            num_imported_functions,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let func_refs = isolate
            .factory()
            .new_fixed_array_with_zeroes::<Isolate>(module.functions.size() as u32, AllocationType::Young);
        let num_imported_mutable_globals = module.num_imported_mutable_globals;
        let imported_mutable_globals_buffers = <DirectHandle<FixedArray>>::from_handle(FixedArray::make_isolate(
            isolate,
            num_imported_mutable_globals,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let imported_mutable_globals_offsets = <DirectHandle<FixedUInt32Array>>::from_handle(FixedUInt32Array::make(
            isolate,
            num_imported_mutable_globals,
            Ptr::to(&mut AllocationType::Young),
        ));
        let data_segments = TrustedPodArray::<WireBytesRef>::make(isolate, module.num_declared_data_segments);
        const { assert!(V8_MAX_WASM_MEMORIES < (MAX_INT / 2) as usize) };
        let num_memories = module.memories.size() as u32;
        let memory_objects = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            num_memories,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let memory_bases_and_sizes = TrustedFixedAddressArray::make(isolate, 2u32.wrapping_mul(num_memories));
        // TODO(clemensb): Should we have singleton empty dispatch table in the
        // trusted space?
        let empty_dispatch_table =
            isolate.factory().new_wasm_dispatch_table(0, WASM_FUNC_REF.to_canonical_value_type());
        let empty_protected_fixed_array =
            <DirectHandle<ProtectedFixedArray>>::from_handle(isolate.factory().empty_protected_fixed_array());
        let has_shared_memory =
            any_of(module.memories.begin(), module.memories.end(), |mem: Ptr<WasmMemory>| *mem.is_shared.value());
        let shared_memory_backing_stores: DirectHandle<ProtectedFixedArray> = if has_shared_memory {
            <DirectHandle<ProtectedFixedArray>>::from_handle(isolate.factory().new_protected_fixed_array(num_memories))
        } else {
            empty_protected_fixed_array
        };
        // Use the same memory estimate as the (untrusted) Managed in
        // WasmModuleObject. This is not security critical, and we at least always
        // read the memory estimation of *some* NativeModule here.
        let estimated_size = module_object.managed_native_module().estimated_size();
        let trusted_managed_native_module =
            TrustedManaged::<NativeModule>::from(isolate, estimated_size, shared_ptr::new_copy(native_module));
        // Now allocate the WasmTrustedInstanceData.
        // During this step, no more allocations should happen because the instance is
        // incomplete yet, so we should not trigger heap verification at this point.
        let trusted_data = isolate.factory().new_wasm_trusted_instance_data();
        // Some constants:
        let empty_backing_store_buffer = sandbox::empty_backing_store_buffer().cast::<u8>();
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let empty_fixed_array = Tagged::from_tagged_read_only(ro_roots.empty_fixed_array());
        trusted_data.set_untagged_globals_buffer(
            Tagged::from_tagged_read_only(ro_roots.empty_byte_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_tagged_globals_buffer(
            Tagged::from_tagged_read_only(ro_roots.empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_tables(
            Tagged::from_tagged_read_only(ro_roots.empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data
            .set_dispatch_table_for_imports(dispatch_table_for_imports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_imported_mutable_globals_buffers(
            imported_mutable_globals_buffers.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_imported_mutable_globals_offsets(
            imported_mutable_globals_offsets.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_dispatch_table0(empty_dispatch_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_dispatch_tables(empty_protected_fixed_array.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_data_segments(data_segments.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_element_segments(empty_fixed_array, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data
            .set_managed_native_module(trusted_managed_native_module.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_native_context(isolate.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_jump_table_start(native_module.jump_table_start());
        trusted_data.set_hook_on_function_call_address(isolate.debug().hook_on_function_call_address());
        trusted_data.set_managed_object_maps(
            isolate.factory().empty_fixed_array().deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_well_known_imports(well_known_imports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_func_refs(func_refs.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_feedback_vectors(
            isolate.factory().empty_fixed_array().deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_tiering_budget_array(native_module.tiering_budget_array());
        trusted_data.set_break_on_entry(module_object.script().break_on_entry() as u8);
        trusted_data.init_data_segment_arrays(native_module.get());
        trusted_data.set_memory0_start(empty_backing_store_buffer);
        trusted_data.set_memory0_size_or_address(0);
        trusted_data.set_memory_objects(memory_objects.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_memory_bases_and_sizes(memory_bases_and_sizes.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_shared_memory_backing_stores(
            shared_memory_backing_stores.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        for i in 0..num_memories {
            memory_bases_and_sizes.set(2u32.wrapping_mul(i), empty_backing_store_buffer.raw() as usize);
            memory_bases_and_sizes.set(2u32.wrapping_mul(i).wrapping_add(1), 0);
        }
        // Publish WasmTrustedInstanceData now that all body fields are fully
        // initialized.
        trusted_data.publish(isolate);
        // Allocate the WasmInstanceObject (JS wrapper).
        let instance_cons =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_instance_constructor(), isolate);
        let instance_object = cast::<WasmInstanceObject, JSObject, _, DirectHandle<WasmInstanceObject>>(
            new_wasm_js_object(isolate, maybe_instance_map, instance_cons, AllocationType::Old),
        );
        instance_object.set_trusted_data(trusted_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance_object.set_module_object(module_object.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data.set_instance_object(instance_object.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        trusted_data
    }

    pub unsafe fn init_data_segment_arrays(&self, native_module: Ptr<NativeModule>) {
        let module = native_module.module();
        let num_data_segments = module.num_declared_data_segments;
        // The number of declared data segments will be zero if there is no DataCount
        // section. These arrays will not be allocated nor initialized in that case,
        // since they cannot be used (since the validator checks that number of
        // declared data segments when validating the memory.init and memory.drop
        // instructions).
        // DCHECK(num_data_segments == 0 || num_data_segments == module->data_segments.size());
        for i in 0..num_data_segments {
            let segment = module.data_segments.index(i as usize);
            // Set the active segments to being already dropped, since memory.init on
            // a dropped passive segment and an active segment have the same
            // behavior.
            let length: u32 = if segment.active { 0 } else { segment.source.length() };
            self.data_segments().set(i, Ptr::to(&mut WireBytesRef::with_offset(segment.source.offset(), length)));
        }
    }

    pub unsafe fn get_call_target(&self, func_index: u32) -> WasmCodePointer {
        let native_module = self.native_module();
        sbxcheck_bounds!(func_index, native_module.num_functions(), c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(native_module->num_functions())>>(native_module->num_functions())");
        if func_index < native_module.num_imported_functions() {
            return self.dispatch_table_for_imports().target(func_index as i32);
        }
        if FlagValues::WASM_JITLESS.to_value() {
            return INVALID_WASM_CODE_POINTER;
        }
        native_module.get_code_pointer_handle(func_index as i32)
    }

    /// Copies table entries. Returns {false} if the ranges are out-of-bounds.
    pub unsafe fn copy_table_entries(
        isolate: Ptr<Isolate>,
        trusted_instance_data: DirectHandle<Self>,
        table_dst_index: u32,
        table_src_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> bool {
        let table_len = *Ptr::to(&mut trusted_instance_data.tables().ulength()).value_move();
        check_lt!(table_dst_index, table_len, c"table_dst_index < table_len");
        check_lt!(table_src_index, table_len, c"table_src_index < table_len");
        let table_dst = direct_handle_tagged::<WasmTableObject, _, Handle_2<WasmTableObject>>(
            cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
                trusted_instance_data.tables().get(table_dst_index),
            ),
            isolate,
        );
        let table_src = direct_handle_tagged::<WasmTableObject, _, Handle_2<WasmTableObject>>(
            cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
                trusted_instance_data.tables().get(table_src_index),
            ),
            isolate,
        );
        let max_dst = table_dst.current_length() as u32;
        let max_src = table_src.current_length() as u32;
        let copy_backward = src < dst;
        if !is_in_bounds_u32(dst, count, max_dst) || !is_in_bounds_u32(src, count, max_src) {
            return false;
        }
        // no-op
        if (dst == src && table_dst_index == table_src_index) || count == 0 {
            return true;
        }
        let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
            trusted_instance_data.dispatch_table(table_dst_index),
            isolate,
        );
        for i in 0..count {
            let src_index: u32 = if copy_backward {
                src.wrapping_add(count).wrapping_sub(i).wrapping_sub(1)
            } else {
                src.wrapping_add(i)
            };
            let dst_index: u32 = if copy_backward {
                dst.wrapping_add(count).wrapping_sub(i).wrapping_sub(1)
            } else {
                dst.wrapping_add(i)
            };
            let value = WasmTableObject::get(isolate, table_src, src_index);
            WasmTableObject::set(isolate, table_dst, dispatch_table, dst_index, value);
        }
        true
    }

    /// Loads a range of elements from element segment into a table.
    /// Returns the empty {Optional} if the operation succeeds, or an {Optional}
    /// with the error {MessageTemplate} if it fails.
    pub unsafe fn init_table_entries(
        isolate: Ptr<Isolate>,
        trusted_instance_data: DirectHandle<Self>,
        table_index: u32,
        segment_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> optional_2<MessageTemplate> {
        let table_object = <DirectHandle<WasmTableObject>>::with_object(
            cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
                trusted_instance_data.tables().get(table_index),
            ),
            isolate,
        );
        // If needed, try to lazily initialize the element segment.
        let opt_error = initialize_element_segment(
            isolate,
            trusted_instance_data,
            segment_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        if opt_error.has_value() {
            return opt_error;
        }
        let elem_segment = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(
                trusted_instance_data.element_segments().get(segment_index),
            ),
            isolate,
        );
        if !is_in_bounds_usize(dst as usize, count as usize, table_object.current_length() as usize) {
            return optional_2::from_value(MessageTemplate::WasmTrapTableOutOfBounds);
        }
        if !is_in_bounds_usize(
            src as usize,
            count as usize,
            *Ptr::to(&mut elem_segment.ulength()).value_move() as usize,
        ) {
            return optional_2::from_value(MessageTemplate::WasmTrapElementSegmentOutOfBounds);
        }
        let dispatch_table =
            <DirectHandle<WasmDispatchTable>>::with_object(trusted_instance_data.dispatch_table(table_index), isolate);
        for i in 0..count as usize {
            WasmTableObject::set(
                isolate,
                table_object,
                dispatch_table,
                (dst as usize + i) as u32,
                direct_handle_tagged(elem_segment.get((src as usize + i) as u32), isolate),
            );
        }
        optional_2::new()
    }

    /// Read a WasmFuncRef from the func_refs FixedArray. Returns true on success
    /// and writes the result in the output parameter. Returns false if no func_ref
    /// exists yet for this function. Use get_or_create_func_ref to always create one.
    pub unsafe fn try_get_func_ref(&self, index: i32, result: Ptr<Tagged<WasmFuncRef>>) -> bool {
        let val = self.func_refs().get(index as u32);
        if HeapObject::is_smi_object(val) {
            return false;
        }
        *result.m() = cast::<WasmFuncRef, Object, _, _>(val);
        true
    }
}

#[inline(always)]
pub unsafe fn create_exported_function(
    isolate: Ptr<Isolate>,
    function_index: i32,
    func_ref: DirectHandle<WasmFuncRef>,
    internal_function: DirectHandle<WasmInternalFunction>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> DirectHandle<WasmExportedFunction> {
    // DCHECK_EQ(func_ref->internal(isolate), *internal_function);
    let sig = internal_function.sig();
    let wrapper_code = WasmExportedFunction::get_wrapper(isolate, sig);
    let arity = sig.parameter_count() as i32;
    WasmExportedFunction::make(
        isolate,
        trusted_instance_data,
        func_ref,
        internal_function,
        arity,
        wrapper_code,
        function_index,
    )
}

impl WasmTrustedInstanceData {
    /// Acquires the {WasmFuncRef} for a given {function_index} from the cache of
    /// the given {trusted_instance_data}, or creates a new {WasmInternalFunction}
    /// and {WasmFuncRef} if it does not exist yet. The new objects are added to
    /// the cache of the {trusted_instance_data} immediately.
    /// {precreate_external}: Allocate the corresponding WasmExportedFunction
    /// immediately (which is slightly more efficient than letting
    /// {WasmInternalFunction::get_or_create_external} do the work separately).
    pub unsafe fn get_or_create_func_ref(
        isolate: Ptr<Isolate>,
        trusted_instance_data: DirectHandle<Self>,
        function_index: i32,
        precreate_external: PrecreateExternal,
    ) -> DirectHandle<WasmFuncRef> {
        let _cmp = (function_index as u32 as usize) < trusted_instance_data.module().functions.size();
        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(function_index)>>(function_index) < static_cast<std::make_unsigned_t<decltype(trusted_instance_data->module()->functions.size())>>(trusted_instance_data->module()->functions.size())");
        let mut existing_func_ref = <Tagged<WasmFuncRef>>::new();
        if trusted_instance_data.try_get_func_ref(function_index, existing_func_ref.p()) {
            // Note: if {precreate_external}, we could add a check here that the
            // WasmExportedFunction exists as well. It's fine to skip that check on
            // this fast path, as {get_or_create_external} will do what's necessary.
            return direct_handle_tagged(existing_func_ref, isolate);
        }
        let module = trusted_instance_data.module();
        let is_import = function_index < module.num_imported_functions as i32;
        let sig_id = module.functions.index(function_index as usize).sig_index;
        let implicit_arg: DirectHandle<TrustedObject> = if is_import {
            direct_handle_tagged::<TrustedObject, _, Handle_2<TrustedObject>>(
                trusted_cast::<TrustedObject, Object, _, Tagged<TrustedObject>>(
                    trusted_instance_data.dispatch_table_for_imports().implicit_arg(function_index),
                ),
                isolate,
            )
        } else {
            <DirectHandle<TrustedObject>>::from_direct_handle_wasm_trusted_instance_data(trusted_instance_data)
        };
        let canonical_sig_id = module.canonical_sig_id(sig_id);
        let sig = get_type_canonicalizer().lookup_function_signature(canonical_sig_id);
        // Imported Wasm functions and re-exported JS functions from another instance
        // should always have a cached func ref. Recreating the `WasmInternalFunction`
        // below does not work for them because `function_index` is an import index in
        // `trusted_instance_data`, which cannot be interpreted in the context of
        // another `WasmTrustedInstanceData`.
        if is_import {
            let mut import_data = <Tagged<WasmImportData>>::new();
            sbxcheck!(try_cast_tagged::<WasmImportData, _, _, _, CastTraitsWasmImportData, _>(implicit_arg.deref(), import_data.p()) && import_data.has_importing_instance_data() && import_data.importing_instance_data().base.base.eq(trusted_instance_data.deref().base.base) && import_data.sig() == sig, c"TryCast<WasmImportData>(*implicit_arg, &import_data) && import_data->has_importing_instance_data() && import_data->importing_instance_data() == *trusted_instance_data && import_data->sig() == sig");
        }
        // TODO(14034): Create funcref RTTs lazily?
        let rtt = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(trusted_instance_data.managed_object_maps().get(sig_id.index)),
            isolate,
        );
        // Reuse the call target of the instance. In case of import wrappers, the
        // wrapper will automatically get tiered up together since it will use the
        // same CPT entry.
        let internal_function = isolate.factory().new_wasm_internal_function(
            implicit_arg,
            function_index,
            trusted_instance_data.get_call_target(function_index as u32),
            sig,
        );
        let func_ref = isolate.factory().new_wasm_func_ref(internal_function, rtt);
        trusted_instance_data.func_refs().set_value(
            function_index as u32,
            TaggedObject::from_tagged_impl(func_ref.deref().base.base),
            DEFAULT_MODE,
        );
        if matches!(precreate_external, PrecreateExternal::PrecreateExternal) {
            create_exported_function(isolate, function_index, func_ref, internal_function, trusted_instance_data);
        }
        func_ref
    }
}

impl WasmInternalFunction {
    /// Get the external function if it exists. Returns true and writes to the
    /// output parameter if an external function exists. Returns false otherwise.
    pub unsafe fn try_get_external(&self, result: Ptr<Tagged<JSFunction>>) -> bool {
        if is_undefined(self.external().base) {
            return false;
        }
        *result.m() = cast::<JSFunction, Union<JSFunction, Undefined>, _, _>(self.external());
        true
    }

    pub unsafe fn get_or_create_external(internal: DirectHandle<Self>) -> DirectHandle<JSFunction> {
        let isolate = Isolate::Current();
        let mut existing_external = <Tagged<JSFunction>>::new();
        if internal.try_get_external(existing_external.p()) {
            return direct_handle_tagged(existing_external, isolate);
        }
        // {this} can either be:
        // - a declared function, i.e. {implicit_arg()} is a WasmTrustedInstanceData,
        // - or an imported callable, i.e. {implicit_arg()} is a WasmImportData which
        //   refers to the importing instance.
        // It cannot be a C API function as for those, the external function is set at
        // creation.
        let instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(internal.instance_data(), isolate);
        let function_index = internal.function_index();
        let func_ref = <DirectHandle<WasmFuncRef>>::with_object(
            cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(instance_data.func_refs().get(function_index as u32)),
            isolate,
        );
        DirectHandle::from_direct_handle_wasm_exported_function(create_exported_function(
            isolate,
            function_index,
            func_ref,
            internal,
            instance_data,
        ))
    }
}

impl WasmExportedFunction {
    /// Returns the generic wrapper, or a cached compiled wrapper, or
    /// a freshly-compiled wrapper.
    pub unsafe fn get_wrapper(isolate: Ptr<Isolate>, sig: Ptr<CanonicalSig>) -> DirectHandle<Code> {
        let entry = WasmExportWrapperCache::get(isolate, sig.index());
        if !entry.base.is_null() {
            return direct_handle_tagged(entry, isolate);
        }
        if can_use_generic_js_to_wasm_wrapper(sig) {
            if V8_FLAGS.stress_wasm_stack_switching.to_value() {
                return DirectHandle::from_handle(isolate.builtins().code_handle(builtin::WasmStressSwitch));
            }
            return DirectHandle::from_handle(isolate.builtins().code_handle(builtin::JSToWasmWrapper));
        }
        // Otherwise compile a wrapper.
        let compiled = JSToWasmWrapperCompilationUnit::compile_js_to_wasm_wrapper(isolate, sig);
        // This should have added an entry in the per-isolate cache.
        // DCHECK_EQ(*compiled, wasm::WasmExportWrapperCache::Get(isolate, sig->index()));
        compiled
    }
}

impl WasmTrustedInstanceData {
    /// Get a raw pointer to the location where the given global is stored.
    pub unsafe fn get_global_storage(&self, global: Ptr<WasmGlobal>, p2: Ptr<DisallowGarbageCollection>) -> usize {
        if global.mutability && global.imported {
            let buffer = cast::<Union<ByteArray, FixedArray>, Object, _, TaggedUnion<Union<ByteArray, FixedArray>>>(
                self.imported_mutable_globals_buffers().get(global.mutable_imported_global_index),
            );
            let offset = self.imported_mutable_globals_offsets().get(global.mutable_imported_global_index);
            return buffer.base.base.ptr().wrapping_add(offset as usize);
        }
        let buffer: usize = if global.type_.is_ref() {
            self.tagged_globals_buffer().base.address()
        } else {
            self.untagged_globals_buffer().base.address()
        };
        let offset: i32 = if global.type_.is_ref() {
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*global.index_in_buffer() as i32)
        } else {
            <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*global.index_in_buffer() as i32)
        };
        buffer.wrapping_add(offset as usize)
    }

    /// Get the value of a global.
    pub unsafe fn get_global_value(&self, isolate: Ptr<Isolate>, global: Ptr<WasmGlobal>) -> WasmValue {
        let no_gc = DisallowGarbageCollection::new();
        let storage = self.get_global_storage(global, no_gc.p());
        if global.type_.is_ref() {
            let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                CompressedObjectSlot::new(storage).load(),
                isolate,
            );
            rt::local!(v = WasmValue::construct_with_ref(value, self.module().canonical_type(global.type_)));
            return *v;
        }
        match global.type_.kind() {
            ValueKind::I32 => {
                rt::local!(v = WasmValue::construct_from_i32(read_unaligned_value::<i32>(storage)));
                *v
            }
            ValueKind::I64 => {
                rt::local!(v = WasmValue::construct_from_isize(read_unaligned_value::<isize>(storage)));
                *v
            }
            ValueKind::F32 => {
                rt::local!(v = WasmValue::construct_from_f32(read_unaligned_value::<f32>(storage)));
                *v
            }
            ValueKind::F64 => {
                rt::local!(v = WasmValue::construct_from_f64(read_unaligned_value::<f64>(storage)));
                *v
            }
            ValueKind::S128 => {
                rt::local!(v = WasmValue::construct_from_simd128(read_unaligned_value_2(storage)));
                *v
            }
            _ => unreachable!(),
        }
    }
}

impl WasmStruct {
    pub unsafe fn gc_safe_type(map: Tagged<Map>) -> Ptr<CanonicalStructType> {
        // DCHECK(map->instance_type() == WASM_STRUCT_TYPE || map->instance_type() == WASM_CUSTOM_MAP_TYPE);
        let raw = cast::<HeapObject, Object, _, TaggedHeapObject>(map.constructor_or_back_pointer());
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = unchecked_cast_heap_object::<Tagged<WasmTypeInfo>>(raw);
        get_type_canonicalizer().lookup_struct(type_info.type_index())
    }

    /// Only for structs whose type describes another type.
    /// TODO(jkummerow): To be replaced by WasmCustomMap::allocate_uninitialized.
    /// Allocates a Wasm Struct that is a descriptor for another type, leaving
    /// its fields uninitialized.
    /// Descriptor structs have a 1:1 relationship with the internal "RTT" (aka
    /// v8::internal::Map) of the struct type they are describing, so this RTT
    /// is allocated along with the descriptor below, and the links between them
    /// are set up. RTTs with custom descriptors always are subtypes of the
    /// canonical RTT for the same type, so that canonical RTT is installed as the
    /// super-RTT of the customized RTT.
    /// The RTT/map of the descriptor itself is provided by the caller as {map}.
    ///
    /// The eventual on-heap object structure will be something like the following,
    /// where (A) is the object returned by this function, and (B) is allocated
    /// along with it. There will likely be many instances of (C), and they will be
    /// allocated (much) later, by one or more {struct.new} instructions that
    /// take (A) as input and retrieve (B) from it.
    /// (D) is the {map} passed to this function.
    ///
    ///   Wasm struct (C):                    Wasm Descriptor Struct (A):
    ///   +-----------+                       +-----------+
    ///   | Map       |------\                | Map (D)   |
    ///   +-----------+      |                +-----------+
    ///   | hash      |      |                | hash      |
    ///   +-----------+      |       /--------| RTT       |
    ///   | fields... |      v  (B)  v        +-----------+
    ///   |           |   +-------------+     | fields... |
    ///   +-----------+   | Meta-map    |     |           |
    ///                   +-------------+     +-----------+
    ///                   | ...         |         ^
    ///                   | Descriptor  |---------/
    ///                   | ...         |
    ///                   +-------------+
    pub unsafe fn allocate_descriptor_uninitialized(
        isolate: Ptr<Isolate>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        index: ModuleTypeIndex,
        map: DirectHandle<Map>,
        first_field: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Self> {
        // DCHECK(!v8_flags.wasm_merged_descriptors);
        let module = trusted_data.module();
        let type_ = module.type_(index);
        rt::dcheck!(type_.is_descriptor());
        // TODO(jkummerow): Figure out support for shared objects.
        if *type_.is_shared.to_ref() {
            unimplemented!();
        }
        let described_index = module.canonical_type_id(type_.describes);
        let rtt_parent = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(trusted_data.managed_object_maps().get(type_.describes.index)),
            isolate,
        );
        let context = <DirectHandle<NativeContext>>::with_object(
            cast::<NativeContext, NativeContext, _, Tagged<NativeContext>>(trusted_data.native_context()),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let num_supertypes = module.type_(type_.describes).subtyping_depth as i32 + 1;
        let rtt = create_struct_map(isolate, described_index, rtt_parent, num_supertypes, context);
        rtt.set_immediate_supertype_map(rtt_parent.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if V8_FLAGS.wasm_js_interop.to_value()
            && !HeapObject::is_smi_object(first_field.deref_object())
            && is_js_receiver_heap_object(cast::<HeapObject, Object, _, _>(first_field.deref_object()))
        {
            let prototype =
                DirectHandle::<JSPrototype, Handle<JSPrototype>>::from_direct_handle_js_receiver(direct_handle_tagged(
                    cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(first_field.deref_object()),
                    isolate,
                ));
            Map::set_prototype_isolate(isolate, rtt, prototype, true);
        }
        let descriptor = <DirectHandle<Self>>::from_handle(isolate.factory().new_wasm_struct_uninitialized(
            *type_.struct_type(),
            map,
            AllocationType::Old,
        ));
        // The struct's body is uninitialized. As soon as we return, callers will
        // take care of that. Until then, no allocations are allowed.
        descriptor.set_described_rtt(rtt.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        rtt.set_custom_descriptor(descriptor.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        descriptor
    }
}

impl WasmCustomMap {
    /// Allocates a Wasm Struct that is a descriptor for another type, leaving
    /// its fields uninitialized.
    /// Custom Descriptor structs are subtypes of Map, so they begin with all the
    /// inherited Map fields, and add their custom struct fields afterwards.
    /// RTTs with custom descriptors always are subtypes of the canonical RTT for
    /// the same type, so that canonical RTT is installed as the super-RTT.
    /// The RTT/map of the descriptor itself is provided by the caller as {map}.
    ///
    /// The eventual on-heap object structure will be something like the following,
    /// where (A) is the object returned by this function. There will likely be
    /// many instances of (C), and they will be allocated (much) later, by one or
    /// more {struct.new} instructions that take (A) as input.
    /// (D) is the {map} passed to this function.
    /// Notably, (D) encodes how big (A) is; its instance_size field will have
    /// the {VARIABLE_SIZE_SENTINEL}, and it will use the {encode_instance_size_in_map}
    /// machinery to store the actual instance size.
    ///
    ///   Wasm struct (C):          Wasm Custom Map (A):
    ///   +-----------+             +------------+
    ///   | Map       |------------>| Map (D)    |
    ///   +-----------+             +------------+
    ///   | hash      |             | ...        |
    ///   +-----------+             | Map fields |
    ///   | fields... |             | ...        |
    ///   |           |             +------------+
    ///   +-----------+             | fields...  |
    ///                             |            |
    ///                             +------------+
    pub unsafe fn allocate_uninitialized(
        isolate: Ptr<Isolate>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        index: ModuleTypeIndex,
        map: DirectHandle<Map>,
        first_field: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Self> {
        // DCHECK(v8_flags.wasm_merged_descriptors);
        let module = trusted_data.module();
        let type_ = module.type_(index);
        rt::dcheck!(type_.is_descriptor());
        // TODO(jkummerow): Figure out support for shared objects.
        if *type_.is_shared.to_ref() {
            unimplemented!();
        }
        let described_index = module.canonical_type_id(type_.describes);
        let rtt_parent = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(trusted_data.managed_object_maps().get(type_.describes.index)),
            isolate,
        );
        // DCHECK_EQ(trusted_data->native_context(), isolate->raw_native_context());
        // There's always at least one supertype for {rtt_parent}.
        let described_type = module.type_(type_.describes);
        let num_supertypes = described_type.subtyping_depth as i32 + 1;
        let mut prototype = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        if V8_FLAGS.wasm_js_interop.to_value()
            && !HeapObject::is_smi_object(first_field.deref_object())
            && is_js_receiver_heap_object(cast::<HeapObject, Object, _, _>(first_field.deref_object()))
        {
            prototype =
                DirectHandle::<JSPrototype, Handle<JSPrototype>>::from_direct_handle_js_receiver(direct_handle_tagged(
                    cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(first_field.deref_object()),
                    isolate,
                ));
            // Optimize {prototype} as prototype, so that {Map::set_prototype} below
            // won't allocate while trying to do that implicitly.
            if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref_2().base) {
                JSObject::optimize_as_prototype(cast::<JSObject, JSPrototype, _, _>(prototype), true);
            }
        }
        let described_size: i32 = if described_type.is_descriptor() {
            Self::size(*described_type.struct_type())
        } else {
            WasmStruct::size(*described_type.struct_type())
        };
        let described_instance_type: InstanceType = if described_type.is_descriptor() {
            instance_types::WASM_CUSTOM_MAP_TYPE
        } else {
            instance_types::WASM_STRUCT_TYPE
        };
        let descriptor = <DirectHandle<Self>>::from_handle(isolate.factory().new_wasm_custom_map_uninitialized(
            *type_.struct_type(),
            described_index,
            described_size,
            described_instance_type,
            rtt_parent,
            num_supertypes,
            map,
        ));
        // DCHECK(!type.is_shared);
        // TODO(manoskouk): If the above check is violated (i.e. we have shared custom
        // descriptors), remove it and add a publish guard:
        // SharedObjectConditionalSafePublishGuard publish_guard(*descriptor,
        //                                                       type.is_shared);
        if !prototype.is_null() {
            Map::set_prototype_isolate(
                isolate,
                DirectHandle::from_direct_handle_wasm_custom_map(descriptor),
                prototype,
                true,
            );
        }
        descriptor
    }
}

pub unsafe fn get_field_value_impl(obj: Ptr<HeapObject>, index: u32, header_size: i32) -> WasmValue {
    let type_ = get_type_canonicalizer().lookup_struct(obj.map().wasm_type_info().type_index());
    let field_type = type_.field(index);
    let field_offset = header_size.wrapping_add(type_.field_offset(index) as i32);
    let field_address = obj.get_field_address(field_offset);
    match field_type.kind() {
        ValueKind::I8 => {
            rt::local!(v = WasmValue::construct(read_unaligned_value::<i8>(field_address)));
            *v
        }
        ValueKind::I16 => {
            rt::local!(v = WasmValue::construct_from_i16(read_unaligned_value::<i16>(field_address)));
            *v
        }
        ValueKind::I32 => {
            rt::local!(v = WasmValue::construct_from_i32(read_unaligned_value::<i32>(field_address)));
            *v
        }
        ValueKind::I64 => {
            rt::local!(v = WasmValue::construct_from_isize(read_unaligned_value::<isize>(field_address)));
            *v
        }
        ValueKind::F32 => {
            rt::local!(v = WasmValue::construct_from_f32(read_unaligned_value::<f32>(field_address)));
            *v
        }
        ValueKind::F64 => {
            rt::local!(v = WasmValue::construct_from_f64(read_unaligned_value::<f64>(field_address)));
            *v
        }
        ValueKind::S128 => {
            rt::local!(v = WasmValue::construct_from_simd128(read_unaligned_value_2(field_address)));
            *v
        }
        ValueKind::F16 => {
            rt::local!(
                v = WasmValue::construct_from_f32(fp16_ieee_to_fp32_value(read_unaligned_value::<u16>(field_address)))
            );
            *v
        }
        ValueKind::Ref | ValueKind::RefNull => {
            let ref_ = DirectHandle::<Object, Handle<Object>>::with_object_object(
                <TaggedField<Object>>::load_2(TaggedHeapObject::from_heap_object(obj), field_offset),
                Isolate::Current(),
            );
            rt::local!(v = WasmValue::construct_with_ref(ref_, field_type));
            *v
        }
        ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
    }
}

// Atomic accesses to fields in descriptors require 8-byte alignment.
const _: () = assert!(WasmCustomMap::HEADER_SIZE % 8 == 0);

impl WasmStruct {
    pub unsafe fn get_field_value(&self, index: u32) -> WasmValue {
        get_field_value_impl(self.base.base.base.p(), index, Self::HEADER_SIZE)
    }
}

impl WasmCustomMap {
    pub unsafe fn get_field_value(&self, index: u32) -> WasmValue {
        get_field_value_impl(self.base.base.p(), index, Self::HEADER_SIZE)
    }

    /// Populates the {js_wrapper} slot with a suitable wrapper object.
    pub unsafe fn create_js_wrapper(
        isolate: Ptr<Isolate>,
        wasm_custom_map: DirectHandle<Self>,
    ) -> DirectHandle<WasmCustomMapWrapper> {
        // DCHECK(is_null(wasm_custom_map->js_wrapper()));
        let shared = wasm_custom_map.wasm_type_info().type_().is_shared();
        // Create a fresh map because WasmCustomMaps are conceptually tied to
        // prototypes and shouldn't share their maps.
        let map_allocation: AllocationType =
            if *shared.to_ref() { AllocationType::SharedMap } else { AllocationType::Map };
        let obj_allocation: AllocationType =
            if *shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old };
        let meta_map =
            <DirectHandle<Map>>::with_object(wasm_custom_map.native_context_for_wrapper().meta_map(), isolate);
        let num_properties: i32 = 0;
        let instance_size = WasmCustomMapWrapper::HEADER_SIZE;
        let map = isolate.factory().new_map_with_meta_map(
            meta_map,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            num_properties,
            map_allocation,
        );
        let wrapper =
            <DirectHandle<WasmCustomMapWrapper>>::from_handle(cast::<
                WasmCustomMapWrapper,
                JSObject,
                _,
                Handle_2<WasmCustomMapWrapper>,
            >(isolate.factory().new_js_object_from_map(
                map,
                obj_allocation,
                MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
                NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
            )));
        wrapper.set_wrapped(wasm_custom_map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let maybe_prototype = wasm_custom_map.map().prototype();
        if !is_null(maybe_prototype.base) {
            wrapper.map().set_prototype(maybe_prototype, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        wrapper.map().set_is_extensible(false);
        wasm_custom_map
            .set_js_wrapper(TaggedUnion::from_tagged(wrapper.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        wrapper
    }
}

impl WasmArray {
    pub unsafe fn get_element(&self, index: u32) -> WasmValue {
        let element_type = self.map().wasm_type_info().element_type();
        let element_offset = self.element_offset(index) as i32;
        let element_address = self.field_address(element_offset as usize);
        match element_type.kind() {
            ValueKind::I8 => {
                rt::local!(v = WasmValue::construct(read_unaligned_value::<i8>(element_address)));
                *v
            }
            ValueKind::I16 => {
                rt::local!(v = WasmValue::construct_from_i16(read_unaligned_value::<i16>(element_address)));
                *v
            }
            ValueKind::I32 => {
                rt::local!(v = WasmValue::construct_from_i32(read_unaligned_value::<i32>(element_address)));
                *v
            }
            ValueKind::I64 => {
                rt::local!(v = WasmValue::construct_from_isize(read_unaligned_value::<isize>(element_address)));
                *v
            }
            ValueKind::F32 => {
                rt::local!(v = WasmValue::construct_from_f32(read_unaligned_value::<f32>(element_address)));
                *v
            }
            ValueKind::F64 => {
                rt::local!(v = WasmValue::construct_from_f64(read_unaligned_value::<f64>(element_address)));
                *v
            }
            ValueKind::S128 => {
                rt::local!(v = WasmValue::construct_from_simd128(read_unaligned_value_2(element_address)));
                *v
            }
            ValueKind::F16 => {
                rt::local!(
                    v = WasmValue::construct_from_f32(fp16_ieee_to_fp32_value(read_unaligned_value::<u16>(
                        element_address
                    )))
                );
                *v
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let ref_ = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    <TaggedField<Object>>::load_2(
                        TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                        element_offset,
                    ),
                    Isolate::Current(),
                );
                rt::local!(v = WasmValue::construct_with_ref(ref_, element_type));
                *v
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
        }
    }

    pub unsafe fn set_tagged_element(
        &self,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(map()->wasm_type_info()->element_type().is_ref());
        <TaggedField<Object>>::store_i32(
            Tagged::from_ptr(self.p()).base,
            self.element_offset(index) as i32,
            value.deref_object(),
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_object(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            TaggedHeapObject::from_heap_object(self.base.base.base.p())
                .raw_maybe_weak_field(self.element_offset(index) as i32),
            value.deref_object(),
            mode,
        );
    }
}

impl WasmTagObject {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        sig: Ptr<FunctionSig>,
        type_index: CanonicalTypeIndex,
        tag: DirectHandle<HeapObject>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let tag_cons =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_tag_constructor(), isolate);
        let tag_object = new_wasm_js_object(isolate, maybe_map, tag_cons, AllocationType::Old);
        let tag_wrapper = cast::<Self, JSObject, _, DirectHandle<Self>>(tag_object);
        tag_wrapper.set_canonical_type_index(type_index.index as i32);
        tag_wrapper.set_tag(tag.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if !trusted_data.is_null() {
            tag_wrapper.set_trusted_data(trusted_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            tag_wrapper.clear_trusted_data();
        }
        tag_wrapper
    }

    /// Checks whether the given {sig} has the same parameter types as the
    /// serialized signature stored within this tag object.
    pub unsafe fn matches_signature(&self, expected_index: CanonicalTypeIndex) -> bool {
        CanonicalTypeIndex { base: TypeIndex { index: self.canonical_type_index() as u32 } }.eq(expected_index)
    }
}

impl WasmCapiFunction {
    /// TODO(clemensb): Remove this accessor.
    pub unsafe fn sig(&self) -> Ptr<CanonicalSig> { self.shared().wasm_capi_function_data().internal().sig() }
}

impl WasmDispatchTableData {
    pub unsafe fn maybe_get_wrapper_handle(
        &self,
        ret: Ptr<optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>>,
        index: i32,
    ) {
        let it = self.wrappers.find_2(index.p());
        if eq_hash_const_iterator(it, self.wrappers.end()) {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = optional::from_value_4(it.second);
    }

    pub unsafe fn add(&self, mut index: i32, mut wrapper_handle: shared_ptr<WasmWrapperHandle>) {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        self.wrappers.emplace_ref_2(index.p(), wrapper_handle.p());
        // DCHECK(was_inserted);
    }

    pub unsafe fn remove(&self, index: i32) { self.wrappers.erase_value_2(index.p()); }
}

pub unsafe fn set_for_non_wrapper_wasm_dispatch_table(
    dispatch_table: Tagged<WasmDispatchTable>,
    index: i32,
    implicit_arg: Tagged<WasmTrustedInstanceData>,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, dispatch_table.length() as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    // DCHECK(is_wasm_trusted_instance_data(implicit_arg));
    let offset = WasmDispatchTable::offset_of(index);
    if !FlagValues::WASM_JITLESS.to_value() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            dispatch_table.offheap_data().remove(index);
        }
        dispatch_table
            .write_field::<u32>((offset as usize).wrapping_add(WasmDispatchTable::TARGET_BIAS), call_target.value());
    }
    dispatch_table.write_protected_pointer_field(
        offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<TrustedObject, WasmTrustedInstanceData, _, _>(implicit_arg),
    );
    WriteBarrier::for_value(
        dispatch_table.base,
        dispatch_table.raw_maybe_weak_field(offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32)),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    // DCHECK(sig_id.valid());
    dispatch_table.write_field::<u32>((offset as usize).wrapping_add(WasmDispatchTable::SIG_BIAS), sig_id.index);
}

pub unsafe fn set_for_non_wrapper_wasm_dispatch_table_for_imports(
    dispatch_table: Tagged<WasmDispatchTableForImports>,
    index: i32,
    implicit_arg: Tagged<WasmTrustedInstanceData>,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, dispatch_table.length() as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    // DCHECK(is_wasm_trusted_instance_data(implicit_arg));
    let offset = WasmDispatchTableForImports::offset_of(index);
    if !FlagValues::WASM_JITLESS.to_value() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            dispatch_table.offheap_data().remove(index);
        }
        dispatch_table.write_field::<u32>(
            (offset as usize).wrapping_add(WasmDispatchTableForImports::TARGET_BIAS),
            call_target.value(),
        );
    }
    dispatch_table.write_protected_pointer_field(
        offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<TrustedObject, WasmTrustedInstanceData, _, _>(implicit_arg),
    );
    WriteBarrier::for_value(
        dispatch_table.base,
        dispatch_table.raw_maybe_weak_field(offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32)),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    // DCHECK(!sig_id.valid());
}

impl WasmDispatchTable {
    /// Set an entry for indirect calls that don't go to a WasmToJS wrapper.
    /// Wrappers are special since we own the CPT entries for the wrappers.
    /// {implicit_arg} has to be a WasmTrustedInstanceData.
    pub unsafe fn set_for_non_wrapper(
        &self,
        index: i32,
        implicit_arg: Tagged<WasmTrustedInstanceData>,
        call_target: WasmCodePointer,
        sig_id: CanonicalTypeIndex,
        new_or_existing: NewOrExistingEntry,
    ) {
        set_for_non_wrapper_wasm_dispatch_table(
            Tagged::from_ptr(self.p()),
            index,
            implicit_arg,
            call_target,
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    /// Set an entry for indirect calls that don't go to a WasmToJS wrapper.
    /// Wrappers are special since we own the CPT entries for the wrappers.
    /// {implicit_arg} has to be a WasmTrustedInstanceData.
    pub unsafe fn set_for_non_wrapper(
        &self,
        index: i32,
        implicit_arg: Tagged<WasmTrustedInstanceData>,
        call_target: WasmCodePointer,
        new_or_existing: NewOrExistingEntry,
    ) {
        set_for_non_wrapper_wasm_dispatch_table_for_imports(
            Tagged::from_ptr(self.p()),
            index,
            implicit_arg,
            call_target,
            CanonicalTypeIndex::invalid(),
            new_or_existing,
        );
    }
}

pub unsafe fn set_for_wrapper_wasm_dispatch_table(
    dispatch_table: Tagged<WasmDispatchTable>,
    index: i32,
    implicit_arg: Tagged<WasmImportData>,
    mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(wrapper_handle.p());
    // DCHECK_NE(implicit_arg, Smi::zero());
    sbxcheck!(
        FlagValues::WASM_JITLESS.to_value() || !wrapper_handle.has_code() || !wrapper_handle.code().is_dying(),
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    sbxcheck_bounds!(index as u32, dispatch_table.length() as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::offset_of(index);
    dispatch_table.write_protected_pointer_field(
        offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<TrustedObject, WasmImportData, _, _>(implicit_arg),
    );
    WriteBarrier::for_value(
        dispatch_table.base,
        dispatch_table.raw_maybe_weak_field(offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32)),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if !FlagValues::WASM_JITLESS.to_value() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            dispatch_table.offheap_data().remove(index);
        }
        dispatch_table.write_field::<u32>(
            (offset as usize).wrapping_add(WasmDispatchTable::TARGET_BIAS),
            wrapper_handle.code_pointer().value(),
        );
        (*dispatch_table.offheap_data()).add(index, shared_ptr::new_move(wrapper_handle.p()));
    }
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    // DCHECK(sig_id.valid());
    dispatch_table.write_field::<u32>((offset as usize).wrapping_add(WasmDispatchTable::SIG_BIAS), sig_id.index);
}

pub unsafe fn set_for_wrapper_wasm_dispatch_table_for_imports(
    dispatch_table: Tagged<WasmDispatchTableForImports>,
    index: i32,
    implicit_arg: Tagged<WasmImportData>,
    mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(wrapper_handle.p());
    // DCHECK_NE(implicit_arg, Smi::zero());
    sbxcheck!(
        FlagValues::WASM_JITLESS.to_value() || !wrapper_handle.has_code() || !wrapper_handle.code().is_dying(),
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    sbxcheck_bounds!(index as u32, dispatch_table.length() as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::offset_of(index);
    dispatch_table.write_protected_pointer_field(
        offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<TrustedObject, WasmImportData, _, _>(implicit_arg),
    );
    WriteBarrier::for_value(
        dispatch_table.base,
        dispatch_table.raw_maybe_weak_field(offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32)),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if !FlagValues::WASM_JITLESS.to_value() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            dispatch_table.offheap_data().remove(index);
        }
        dispatch_table.write_field::<u32>(
            (offset as usize).wrapping_add(WasmDispatchTableForImports::TARGET_BIAS),
            wrapper_handle.code_pointer().value(),
        );
        (*dispatch_table.offheap_data()).add(index, shared_ptr::new_move(wrapper_handle.p()));
    }
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    // DCHECK(!sig_id.valid());
}

impl WasmDispatchTable {
    /// Set an entry for indirect calls to a WasmToJS wrapper.
    pub unsafe fn set_for_wrapper(
        &self,
        index: i32,
        implicit_arg: Tagged<WasmImportData>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
        sig_id: CanonicalTypeIndex,
        new_or_existing: NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        // V8_ENABLE_DRUMBRAKE
        set_for_wrapper_wasm_dispatch_table(
            Tagged::from_ptr(self.p()),
            index,
            implicit_arg,
            shared_ptr::new_copy(wrapper_handle),
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    /// Set an entry for indirect calls to a WasmToJS wrapper.
    pub unsafe fn set_for_wrapper(
        &self,
        index: i32,
        implicit_arg: Tagged<WasmImportData>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
        new_or_existing: NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        // V8_ENABLE_DRUMBRAKE
        set_for_wrapper_wasm_dispatch_table_for_imports(
            Tagged::from_ptr(self.p()),
            index,
            implicit_arg,
            shared_ptr::new_move(wrapper_handle.p()),
            CanonicalTypeIndex::invalid(),
            new_or_existing,
        );
    }
}

pub unsafe fn dispatch_table_clear_wasm_dispatch_table(
    dispatch_table: Tagged<WasmDispatchTable>,
    index: i32,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, dispatch_table.length() as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::offset_of(index);
    // When clearing an existing entry, we must update the refcount of any
    // wrappers. When clear-initializing new entries, we must not read
    // uninitialized memory.
    if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
        dispatch_table.offheap_data().remove(index);
    }
    dispatch_table.clear_protected_pointer_field(offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32));
    dispatch_table.write_field::<u32>(
        (offset as usize).wrapping_add(WasmDispatchTable::TARGET_BIAS),
        INVALID_WASM_CODE_POINTER.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    dispatch_table.write_field::<i32>((offset as usize).wrapping_add(WasmDispatchTable::SIG_BIAS), -1);
}

pub unsafe fn dispatch_table_clear_wasm_dispatch_table_for_imports(
    dispatch_table: Tagged<WasmDispatchTableForImports>,
    index: i32,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, dispatch_table.length() as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::offset_of(index);
    // When clearing an existing entry, we must update the refcount of any
    // wrappers. When clear-initializing new entries, we must not read
    // uninitialized memory.
    if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
        dispatch_table.offheap_data().remove(index);
    }
    dispatch_table
        .clear_protected_pointer_field(offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32));
    dispatch_table.write_field::<u32>(
        (offset as usize).wrapping_add(WasmDispatchTableForImports::TARGET_BIAS),
        INVALID_WASM_CODE_POINTER.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
}

impl WasmDispatchTable {
    pub unsafe fn clear(&self, index: i32, new_or_existing: NewOrExistingEntry) {
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            sbxcheck!(self.table_type().is_nullable(), c"table_type().is_nullable()");
        }
        dispatch_table_clear_wasm_dispatch_table(Tagged::from_ptr(self.p()), index, new_or_existing);
    }
}

impl WasmDispatchTableForImports {
    pub unsafe fn clear(&self, index: i32, new_or_existing: NewOrExistingEntry) {
        dispatch_table_clear_wasm_dispatch_table_for_imports(Tagged::from_ptr(self.p()), index, new_or_existing);
    }

    pub unsafe fn maybe_get_wrapper_handle(
        &self,
        ret: Ptr<optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>>,
        index: i32,
    ) {
        self.offheap_data().maybe_get_wrapper_handle(ret, index);
    }
}

impl WasmDispatchTable {
    pub unsafe fn add_use(
        isolate: Ptr<Isolate>,
        dispatch_table: DirectHandle<Self>,
        instance: DirectHandle<WasmTrustedInstanceData>,
        table_index: i32,
    ) {
        let uses = Self::maybe_grow_uses_list(isolate, dispatch_table);
        let cursor = get_used_length(uses);
        // {maybe_grow_uses_list} ensures that we have enough capacity.
        set_entry(uses, cursor, instance.deref(), table_index);
        set_used_length(uses, cursor.wrapping_add(2));
    }

    /// Internal helpers for management of the uses list. These could be factored
    /// out into a class similar to WeakArrayList if there are additional use
    /// cases for them.
    /// The first slot in the list is the used length. After that, we store
    /// pairs of <instance, table_index>.
    pub unsafe fn maybe_grow_uses_list(
        isolate: Ptr<Isolate>,
        dispatch_table: DirectHandle<Self>,
    ) -> Tagged<ProtectedWeakFixedArray> {
        let mut uses = dispatch_table.protected_uses();
        let capacity = *Ptr::to(&mut TrustedFixedArrayBase::ulength(&uses)).value_move();
        if capacity == 0 {
            let initial_length: u32 = 3; // 1 slot + 1 pair.
            let new_uses = <DirectHandle<ProtectedWeakFixedArray>>::from_handle(
                isolate.factory().new_protected_weak_fixed_array::<Isolate>(initial_length),
            );
            set_used_length(new_uses.deref(), RESERVED_SLOT_OFFSET);
            dispatch_table.set_protected_uses(new_uses.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return new_uses.deref();
        }
        let int_used_length = get_used_length(uses);
        rt::dcheck!(int_used_length >= 0);
        let mut used_length = int_used_length as u32;
        if used_length < capacity {
            return uses;
        }
        // Try to compact, grow if that doesn't free up enough space.
        let mut cleared_entries: u32 = 0;
        let mut write_cursor = RESERVED_SLOT_OFFSET as u32;
        let mut i = RESERVED_SLOT_OFFSET as u32;
        while i < capacity {
            'next: {
                rt::dcheck!(TaggedArrayBaseProtectedWeakFixedArray::get(&uses, i).base.is_weak_or_cleared_weak());
                if uses.get(i).base.is_cleared_weak() {
                    cleared_entries = cleared_entries.wrapping_add(1);
                    break 'next;
                }
                if write_cursor != i {
                    copy_entry(uses, write_cursor as i32, uses, i as i32);
                }
                write_cursor = write_cursor.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        // We need at least one free entry. We want at least half the array to be
        // empty; each entry needs two slots.
        let min_free_entries: u32 = 1 + (capacity >> 2);
        if cleared_entries >= min_free_entries {
            set_used_length(uses, write_cursor as i32);
            return uses;
        }
        // Grow by 50%, at least one entry.
        let uses_handle = <DirectHandle<ProtectedWeakFixedArray>>::with_object(uses, isolate);
        uses = <Tagged<ProtectedWeakFixedArray>>::new();
        let old_entries = capacity >> 1; // Two slots per entry.
        let new_entries = (old_entries + 1).max(old_entries + (old_entries >> 1));
        let new_capacity = new_entries.wrapping_mul(2).wrapping_add(RESERVED_SLOT_OFFSET as u32);
        let new_uses = <DirectHandle<ProtectedWeakFixedArray>>::from_handle(
            isolate.factory().new_protected_weak_fixed_array::<Isolate>(new_capacity),
        );
        // The allocation could have triggered GC, freeing more entries.
        // The previous compaction's {write_cursor} is the new upper bound on
        // existing entries.
        used_length = write_cursor;
        uses = uses_handle.deref();
        write_cursor = RESERVED_SLOT_OFFSET as u32;
        let mut i = RESERVED_SLOT_OFFSET as u32;
        while i < used_length {
            'next: {
                if uses.get(i).base.is_cleared_weak() {
                    break 'next;
                }
                copy_entry(new_uses.deref(), write_cursor as i32, uses, i as i32);
                write_cursor = write_cursor.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        set_used_length(new_uses.deref(), write_cursor as i32);
        dispatch_table.set_protected_uses(new_uses.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        new_uses.deref()
    }

    pub unsafe fn grow(isolate: Ptr<Isolate>, old_table: DirectHandle<Self>, new_length: u32) -> DirectHandle<Self> {
        let old_length = old_table.length() as u32;
        // This method should only be called if we actually grow. For sandbox
        // purposes we also want to ensure tables can never shrink below their
        // static minimum size.
        sbxcheck_lt!(old_length, new_length, c"old_length < new_length");
        // We should never try to grow the empty dispatch table; it has a too generic
        // type.
        sbxcheck!(
            !old_table.is_identical_to(isolate.factory().empty_wasm_dispatch_table()),
            c"!old_table.is_identical_to( isolate->factory()->empty_wasm_dispatch_table())"
        );
        let old_capacity = old_table.capacity() as u32;
        // Catch possible corruption. {new_length} is computed from untrusted data.
        sbxcheck_le!(new_length, max_table_size(), c"new_length <= wasm::max_table_size()");
        // {old_length} and {old_capacity} are read from trusted space, so we trust
        // them. The DCHECKs give fuzzers a chance to catch potential bugs.
        rt::dcheck!(old_length <= max_table_size());
        rt::dcheck!(old_capacity <= max_table_size());
        if new_length < old_capacity {
            release_store_i32(
                Ptr::new(old_table.ptr().wrapping_add(Self::LENGTH_OFFSET).wrapping_sub(HEAP_OBJECT_TAG as usize)
                    as *mut i32)
                .raw(),
                new_length as i32,
            );
            // All fields within the old capacity are already cleared (see below).
            return old_table;
        }
        // Grow table exponentially to guarantee amortized constant allocation and gc
        // time.
        let limit = (Self::MAX_LENGTH as u32).min(max_table_size());
        let max_grow = limit.wrapping_sub(old_capacity);
        let min_grow = new_length.wrapping_sub(old_capacity);
        check_le!(min_grow, max_grow, c"min_grow <= max_grow");
        // Grow by old capacity, and at least by 8. Clamp to min_grow and max_grow.
        let exponential_grow = old_capacity.max(8);
        let grow = *clamp(exponential_grow.p(), min_grow.p(), max_grow.p());
        let new_capacity = old_capacity.wrapping_add(grow);
        rt::dcheck!(new_capacity <= limit);
        let new_table = isolate.factory().new_wasm_dispatch_table(new_capacity as i32, old_table.table_type());
        // Writing non-atomically is fine here because this is a freshly allocated
        // object.
        new_table.write_field::<i32>(Self::LENGTH_OFFSET, new_length as i32);
        for i in 0..old_length {
            let call_target = old_table.target(i as i32);
            let implicit_arg = old_table.implicit_arg(i as i32);
            if implicit_arg.eq(Smi::zero().base) {
                dispatch_table_clear_wasm_dispatch_table(new_table.deref(), i as i32, NewOrExistingEntry::NewEntry);
                continue;
            }
            let offset = Self::offset_of(i as i32);
            if !FlagValues::WASM_JITLESS.to_value() {
                new_table.write_field::<u32>(offset as usize + Self::TARGET_BIAS, call_target.value());
            }
            new_table.write_protected_pointer_field(
                offset.wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
                trusted_cast::<TrustedObject, Object, _, _>(implicit_arg),
            );
            // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
            WriteBarrier::for_value_object(
                new_table.deref().base,
                new_table.deref().raw_maybe_weak_field(offset.wrapping_add(Self::IMPLICIT_ARG_BIAS as i32)),
                implicit_arg,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            new_table.write_field::<u32>((offset as usize).wrapping_add(Self::SIG_BIAS), old_table.sig(i as i32).index);
        }
        if old_table.has_protected_offheap_data() {
            new_table.offheap_data().wrappers.assign_move(old_table.offheap_data().wrappers.p());
        }
        // Update users.
        let uses = old_table.protected_uses();
        new_table.set_protected_uses(uses, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let used_length = get_used_length(uses);
        let mut i = RESERVED_SLOT_OFFSET;
        while i < used_length {
            'next: {
                if uses.get(i as u32).base.is_cleared_weak() {
                    break 'next;
                }
                let instance = get_instance(uses, i);
                let table_index = get_table_index(uses, i);
                // DCHECK_EQ(instance->dispatch_tables()->get(table_index), *old_table);
                instance.dispatch_tables().set_value(
                    table_index as u32,
                    TaggedUnion::from_tagged(new_table.deref()),
                    DEFAULT_MODE,
                );
                if table_index == 0 {
                    // DCHECK_EQ(instance->dispatch_table0(), *old_table);
                    instance.set_dispatch_table0(new_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            }
            i = i.wrapping_add(2);
        }
        // Make the old table inaccessible to avoid dangling uses via in-sandbox
        // corruption.
        old_table.unpublish(IsolateForSandbox::from_isolate(isolate));
        // As an additional layer of defense against stale pointers from other
        // trusted objects, we also clear the old table.
        old_table.set_protected_uses(
            isolate.factory().empty_protected_weak_fixed_array().deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        for i in 0..old_length {
            // Note: We pass `NewEntry` here since the offheap data was already moved
            // to the new table and we do not want to update anything there.
            dispatch_table_clear_wasm_dispatch_table(old_table.deref(), i as i32, NewOrExistingEntry::NewEntry);
        }
        new_table
    }
}

impl WasmCapiFunction {
    /// Checks whether the given {sig} has the same parameter types as the
    /// serialized signature stored within this C-API function object.
    pub unsafe fn matches_signature(&self, other_canonical_sig_index: CanonicalTypeIndex) -> bool {
        let sig = self.shared().wasm_capi_function_data().internal().sig();
        // TODO(14034): Check for subtyping instead if C API functions can define
        // signature supertype.
        sig.index().eq(other_canonical_sig_index)
    }
}

impl WasmExceptionPackage {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        exception_tag: DirectHandle<WasmExceptionTag>,
        size: i32,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let values = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            size as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        Self::make_fixed_array(isolate, exception_tag, values, maybe_map)
    }

    pub unsafe fn make_fixed_array(
        isolate: Ptr<Isolate>,
        exception_tag: DirectHandle<WasmExceptionTag>,
        values: DirectHandle<FixedArray>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let exception_cons =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().wasm_exception_constructor(), isolate);
        let exception = new_wasm_js_object(isolate, maybe_map, exception_cons, AllocationType::Young);
        exception.in_object_property_put_at_index(
            Self::TAG_INDEX as i32,
            TaggedObject::from_tagged_impl(exception_tag.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        exception.in_object_property_put_at_index(
            Self::VALUES_INDEX as i32,
            TaggedObject::from_tagged_impl(values.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cast::<Self, JSObject, _, _>(exception)
    }

    /// The below getters return {undefined} in case the given exception package
    /// does not carry the requested values (i.e. is of a different type).
    pub unsafe fn get_exception_tag(
        isolate: Ptr<Isolate>,
        exception_package: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let mut tag = DirectHandle::<Object, Handle<Object>>::new();
        if JSReceiver::get_property(
            isolate,
            DirectHandle::from_direct_handle_wasm_exception_package(exception_package),
            DirectHandle::from_handle_symbol(isolate.factory().wasm_exception_tag_symbol()),
        )
        .to_handle_direct_handle_direct_handle_ptr(tag.p())
        {
            return tag;
        }
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value())
    }

    pub unsafe fn get_exception_values(
        isolate: Ptr<Isolate>,
        exception_package: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let mut values = DirectHandle::<Object, Handle<Object>>::new();
        if JSReceiver::get_property(
            isolate,
            DirectHandle::from_direct_handle_wasm_exception_package(exception_package),
            DirectHandle::from_handle_symbol(isolate.factory().wasm_exception_values_symbol()),
        )
        .to_handle_direct_handle_direct_handle_ptr(values.p())
        {
            rt::dcheck!(!!is_undefined_object(values.deref_object()) || is_fixed_array(values.deref_object()));
            return values;
        }
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value())
    }
}

pub unsafe fn encode_i32_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: Ptr<u32>,
    value: u32,
) {
    encoded_values.set(
        {
            let v = *encoded_index;
            *encoded_index.m() = v.wrapping_add(1);
            v
        },
        Smi::from_int((value >> 16) as i32),
    );
    encoded_values.set(
        {
            let v = *encoded_index;
            *encoded_index.m() = v.wrapping_add(1);
            v
        },
        Smi::from_int((value & 0xffff) as i32),
    );
}

pub unsafe fn encode_i64_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: Ptr<u32>,
    value: usize,
) {
    encode_i32_exception_value(encoded_values, encoded_index, (value >> 32) as u32);
    encode_i32_exception_value(encoded_values, encoded_index, value as u32);
}

pub unsafe fn decode_i32_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: Ptr<u32>,
    value: Ptr<u32>,
) {
    let msb = cast::<Smi, Object, _, TaggedSmi>(encoded_values.get({
        let v = *encoded_index;
        *encoded_index.m() = v.wrapping_add(1);
        v
    }))
    .value() as u32;
    let lsb = cast::<Smi, Object, _, TaggedSmi>(encoded_values.get({
        let v = *encoded_index;
        *encoded_index.m() = v.wrapping_add(1);
        v
    }))
    .value() as u32;
    *value.m() = (msb << 16) | (lsb & 0xffff);
}

pub unsafe fn decode_i64_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: Ptr<u32>,
    value: Ptr<usize>,
) {
    let mut lsb: u32 = 0;
    let mut msb: u32 = 0;
    decode_i32_exception_value(encoded_values, encoded_index, msb.p());
    decode_i32_exception_value(encoded_values, encoded_index, lsb.p());
    *value.m() = ((msb as usize) << 32) | lsb as usize;
}

pub unsafe fn use_generic_wasm_to_js_wrapper(kind: ImportCallKind, sig: Ptr<CanonicalSig>, suspend: Suspend) -> bool {
    if !matches!(kind, ImportCallKind::JSFunction) {
        return false;
    }
    rt::dcheck!(is_js_compatible_signature(sig));
    if !matches!(suspend, Suspend::NoSuspend) {
        return false;
    }
    V8_FLAGS.wasm_generic_wrapper.to_value()
}

impl WasmExceptionPackage {
    /// Determines the size of the array holding all encoded exception values.
    pub unsafe fn get_encoded_size_wasm_module(module: Ptr<WasmModule>, tag: Ptr<WasmTag>) -> u32 {
        let index = module.canonical_sig_id(tag.sig_index);
        let csig = get_type_canonicalizer().lookup_function_signature(index);
        Self::get_encoded_size(csig)
    }

    pub unsafe fn get_encoded_size(sig: Ptr<CanonicalSig>) -> u32 {
        let mut encoded_size: u32 = 0;
        for i in 0..sig.parameter_count() {
            match sig.get_param(i).kind() {
                ValueKind::I32 | ValueKind::F32 => {
                    // DCHECK_EQ(2, ComputeEncodedElementSize(sig->GetParam(i)));
                    encoded_size = encoded_size.wrapping_add(2);
                }
                ValueKind::I64 | ValueKind::F64 => {
                    // DCHECK_EQ(4, ComputeEncodedElementSize(sig->GetParam(i)));
                    encoded_size = encoded_size.wrapping_add(4);
                }
                ValueKind::S128 => {
                    // DCHECK_EQ(8, ComputeEncodedElementSize(sig->GetParam(i)));
                    encoded_size = encoded_size.wrapping_add(8);
                }
                ValueKind::Ref | ValueKind::RefNull => {
                    encoded_size = encoded_size.wrapping_add(1);
                }
                ValueKind::Void
                | ValueKind::Top
                | ValueKind::Bottom
                | ValueKind::I8
                | ValueKind::I16
                | ValueKind::F16 => {
                    unreachable!();
                }
            }
        }
        encoded_size
    }
}

impl WasmExportedFunction {
    pub unsafe fn is_wasm_exported_function(object: TaggedObject) -> bool {
        if !is_js_function(object) {
            return false;
        }
        let js_function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(object);
        let isolate = get_current_isolate_for_sandbox();
        let code = js_function.code(isolate);
        // V8_ENABLE_DRUMBRAKE
        if !matches!(code.kind(), CodeKind::JS_TO_WASM_FUNCTION)
            && code.builtin_id() != builtin::JSToWasmWrapper
            && code.builtin_id() != builtin::WasmStressSwitch
        {
            return false;
        }
        let mut function_data = <Tagged<WasmExportedFunctionData>>::new();
        let has_function_data =
            try_cast_tagged_union::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData, _>(
                js_function.shared().get_trusted_data(isolate),
                function_data.p(),
            );
        sbxcheck!(has_function_data, c"has_function_data");
        !function_data.is_promising()
    }
}

impl WasmCapiFunction {
    pub unsafe fn is_wasm_capi_function(object: TaggedObject) -> bool {
        if !is_js_function(object) {
            return false;
        }
        let js_function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(object);
        // TODO(jkummerow): Enable this when there is a JavaScript wrapper
        // able to call this function.
        // if (js_function->code()->kind() != CodeKind::WASM_TO_CAPI_FUNCTION) {
        //   return false;
        // }
        // DCHECK(js_function->shared()->has_wasm_capi_function_data(
        //        get_current_isolate_for_sandbox()));
        // return true;
        js_function.shared().has_wasm_capi_function_data(get_current_isolate_for_sandbox())
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        mut call_target: usize,
        embedder_data: DirectHandle<CppGCManagedBase>,
        sig: Ptr<CanonicalSig>,
    ) -> DirectHandle<Self> {
        // TODO(jkummerow): Install a JavaScript wrapper. For now, calling
        // these functions directly is unsupported; they can only be called
        // from Wasm code.

        // To support simulator builds, we potentially have to redirect the
        // call target (which is an address pointing into the C++ binary).
        call_target = ExternalReference::create_usize(call_target, ExternalReferenceType::BUILTIN_CALL).address();
        let rtt = <DirectHandle<Map>>::from_handle(isolate.factory().wasm_func_ref_map());
        let fun_data = isolate.factory().new_wasm_capi_function_data(call_target, embedder_data, rtt, sig);
        let shared = isolate.factory().new_shared_function_info_for_wasm_capi_function(fun_data);
        let result: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared,
                    <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
                )
            );
            <DirectHandle<JSFunction>>::from_handle(
                t.set_code(<DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::Illegal))).build(),
            )
        };
        fun_data
            .internal()
            .set_external(TaggedUnion::from_tagged(result.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cast::<Self, JSFunction, _, _>(result)
    }
}

pub unsafe fn create_js_function_for_wasm_wrapper(
    isolate: Ptr<Isolate>,
    instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_ref: DirectHandle<WasmFuncRef>,
    internal_function: DirectHandle<WasmInternalFunction>,
    arity: i32,
    wrapper: DirectHandle<Code>,
    func_index: i32,
    promise: Promise,
) -> DirectHandle<JSFunction> {
    // DCHECK(CodeKind::JS_TO_WASM_FUNCTION == wrapper->kind() || (wrapper->is_builtin() && (wrapper->builtin_id()
    //     == Builtin::kJSToWasmWrapper || #if V8_ENABLE_DRUMBRAKE wrapper->builtin_id() ==
    //     Builtin::kJSToWasmInterpreterWrapper || #endif (promise == wasm::kPromise && wrapper->builtin_id() ==
    //     Builtin::kWasmPromising) || wrapper->builtin_id() == Builtin::kWasmStressSwitch)));
    let factory = isolate.factory();
    let function_data = factory.new_wasm_exported_function_data(
        instance_data,
        func_ref,
        internal_function,
        V8_FLAGS.wasm_wrapper_tiering_budget.to_value(),
        promise,
    );
    let name = <DirectHandle<String>>::from_handle(factory.size_to_string(func_index as usize, true));
    let shared = factory.new_shared_function_info_for_wasm_exported_function(name, function_data, arity, ADAPT);
    let function_map = <DirectHandle<Map>>::from_handle(isolate.wasm_exported_function_map());
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let js_function: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(isolate, shared, DirectHandle::from_direct_handle_native_context(context))
        );
        <DirectHandle<JSFunction>>::from_handle(t.set_map(function_map).set_code(wrapper).build())
    };
    // According to the spec, exported and promising functions should not have a
    // [[Construct]] method.
    // DCHECK(!IsConstructor(*js_function));
    if instance_data.has_instance_object() {
        shared.set_script(
            instance_data.module_object().script().base,
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    } else {
        shared.set_script(
            isolate.factory().undefined_value().deref().base,
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    js_function
}

impl WasmExportedFunction {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_ref: DirectHandle<WasmFuncRef>,
        internal_function: DirectHandle<WasmInternalFunction>,
        arity: i32,
        export_wrapper: DirectHandle<Code>,
        func_index: i32,
    ) -> DirectHandle<Self> {
        let js_function = create_js_function_for_wasm_wrapper(
            isolate,
            instance_data,
            func_ref,
            internal_function,
            arity,
            export_wrapper,
            func_index,
            Promise::NoPromise,
        );
        internal_function
            .set_external(TaggedUnion::from_tagged(js_function.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cast::<Self, JSFunction, _, _>(js_function)
    }
}

/// Creates a JS wrapper function for `WebAssembly.promising(wasm_fn)`. Unlike
/// `WasmExportedFunction`, the returned function is a plain JS function rather
/// than a WebAssembly Exported Function.
pub unsafe fn new_promising_wasm_function(
    isolate: Ptr<Isolate>,
    data: DirectHandle<WasmExportedFunctionData>,
) -> DirectHandle<JSFunction> {
    let instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(data.instance_data(), isolate);
    let func_ref = <DirectHandle<WasmFuncRef>>::with_object(data.func_ref(), isolate);
    let internal_function = <DirectHandle<WasmInternalFunction>>::with_object(data.internal(), isolate);
    let sig = internal_function.sig();
    let wrapper: DirectHandle<Code> = if is_js_compatible_signature(sig) {
        <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::WasmPromising))
    } else {
        WasmExportedFunction::get_wrapper(isolate, sig)
    };
    create_js_function_for_wasm_wrapper(
        isolate,
        instance_data,
        func_ref,
        internal_function,
        sig.parameter_count() as i32,
        wrapper,
        data.function_index(),
        Promise::Promise,
    )
}

impl WasmExportedFunction {
    /// Return a null-terminated string with the debug name in the form
    /// 'js-to-wasm:<sig>'.
    pub unsafe fn get_debug_name(sig: Ptr<CanonicalSig>) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        // prefix + parameters + delimiter + returns + zero byte
        let len: usize = 11usize.wrapping_add(sig.all().size()).wrapping_add(2);
        rt::object!(mut buffer = UniqueArray::<i8>::make(len));
        rt::memcpy_inline(buffer.begin().cast::<rt::c_void>(), GET_DEBUG_NAME_PREFIX.p().cast::<rt::c_void>(), 11usize);
        print_signature(Vector::from_span(buffer.subspan(11, DYNAMIC_EXTENT)), sig, b':' as i8);
        buffer.release_data()
    }
}

pub static GET_DEBUG_NAME_PREFIX: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"js-to-wasm:"));

pub unsafe fn create_struct_map(
    isolate: Ptr<Isolate>,
    struct_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
    opt_native_context: DirectHandle<NativeContext>,
) -> DirectHandle<Map> {
    let type_ = get_type_canonicalizer().lookup_struct(struct_index);
    let shared = get_type_canonicalizer().is_shared(struct_index);
    let inobject_properties: i32 = 0;
    // We have to use the variable size sentinel because the instance size
    // stored directly in a Map is capped at 255 pointer sizes.
    let map_instance_size = VARIABLE_SIZE_SENTINEL;
    let real_instance_size: i32;
    let instance_type: InstanceType;
    if type_.is_descriptor() && V8_FLAGS.wasm_merged_descriptors.to_value() {
        instance_type = instance_types::WASM_CUSTOM_MAP_TYPE;
        real_instance_size = WasmCustomMap::size_canonical_struct_type(type_);
    } else {
        instance_type = instance_types::WASM_STRUCT_TYPE;
        real_instance_size = WasmStruct::size_canonical_struct_type(type_);
    }
    // TODO(jkummerow): If NO_ELEMENTS were supported, we could use that here.
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = WASM_BOTTOM.to_canonical_value_type();
    // If we had a CanonicalHeapType, we could use that here.
    let heaptype = CanonicalValueType::ref_(struct_index, shared, RefTypeKind::Struct);
    let type_info =
        isolate.factory().new_wasm_type_info(heaptype, no_array_element, opt_rtt_parent, num_supertypes, shared);
    // TODO(manoskouk): Combine `shared` with contextful maps.
    let map: DirectHandle<Map> = if *shared.to_ref() {
        isolate.factory().new_map_with_meta_map(
            DirectHandle::from_handle(isolate.factory().meta_map()),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::SharedMap,
        )
    } else if opt_native_context.is_null() {
        <DirectHandle<Map>>::from_handle(isolate.factory().new_contextless_map(
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::Map,
        ))
    } else {
        // DCHECK(!v8_flags.wasm_merged_descriptors);
        isolate.factory().new_contextful_map_native_context(
            opt_native_context,
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::Map,
        )
    };
    let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.deref().base, shared));
    map.set_wasm_type_info(type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    map.set_is_extensible(false);
    WasmStruct::encode_instance_size_in_map(real_instance_size, map.deref());
    map
}

pub unsafe fn create_array_map(
    isolate: Ptr<Isolate>,
    array_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
) -> DirectHandle<Map> {
    let type_ = get_type_canonicalizer().lookup_array(array_index);
    let element_type = type_.element_type();
    let shared = get_type_canonicalizer().is_shared(array_index);
    let inobject_properties: i32 = 0;
    let map_instance_size = VARIABLE_SIZE_SENTINEL;
    let instance_type = instance_types::WASM_ARRAY_TYPE;
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let heaptype = CanonicalValueType::ref_(array_index, shared, RefTypeKind::Array);
    let type_info =
        isolate.factory().new_wasm_type_info(heaptype, element_type, opt_rtt_parent, num_supertypes, shared);
    let map: DirectHandle<Map> = if *shared.to_ref() {
        isolate.factory().new_map_with_meta_map(
            DirectHandle::from_handle(isolate.factory().meta_map()),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::SharedMap,
        )
    } else {
        <DirectHandle<Map>>::from_handle(isolate.factory().new_contextless_map(
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::Map,
        ))
    };
    let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.deref().base, shared));
    map.set_wasm_type_info(type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    map.set_instance_descriptors_i32(
        isolate.factory().empty_descriptor_array().deref(),
        0,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    map.set_is_extensible(false);
    WasmArray::encode_element_size_in_map(element_type.value_kind_size() as i32, map.deref());
    map
}

pub unsafe fn create_func_ref_map(
    isolate: Ptr<Isolate>,
    type_: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
) -> DirectHandle<Map> {
    let inobject_properties: i32 = 0;
    let instance_type = instance_types::WASM_FUNC_REF_TYPE;
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = WASM_BOTTOM.to_canonical_value_type();
    let heaptype = CanonicalValueType::ref_(type_, SharedFlag::new(false), RefTypeKind::Function);
    let type_info = isolate.factory().new_wasm_type_info(
        heaptype,
        no_array_element,
        opt_rtt_parent,
        num_supertypes,
        SharedFlag::new(false),
    );
    let instance_size = WasmFuncRef::SIZE;
    // DCHECK_EQ(kInstanceSize, Cast<Map>(isolate->root(RootIndex::WasmFuncRefMap))->instance_size());
    let map = <DirectHandle<Map>>::from_handle(isolate.factory().new_contextless_map(
        instance_type,
        instance_size,
        elements_kind,
        inobject_properties,
        AllocationType::Map,
    ));
    map.set_wasm_type_info(type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    map
}

pub unsafe fn create_cont_ref_map(isolate: Ptr<Isolate>, type_: CanonicalTypeIndex) -> DirectHandle<Map> {
    let inobject_properties: i32 = 0;
    let instance_type = instance_types::WASM_CONTINUATION_OBJECT_TYPE;
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = WASM_BOTTOM.to_canonical_value_type();
    let heaptype = CanonicalValueType::ref_(type_, SharedFlag::new(false), RefTypeKind::Cont);
    let type_info = isolate.factory().new_wasm_type_info(
        heaptype,
        no_array_element,
        DirectHandle::new(),
        0,
        SharedFlag::new(false),
    );
    let instance_size = WasmContinuationObject::SIZE;
    // DCHECK_EQ(kInstanceSize, Cast<Map>(isolate->root(RootIndex::WasmContinuationObjectMap)) ->instance_size());
    let map = <DirectHandle<Map>>::from_handle(isolate.factory().new_contextless_map(
        instance_type,
        instance_size,
        elements_kind,
        inobject_properties,
        AllocationType::Map,
    ));
    map.set_wasm_type_info(type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    map
}

impl WasmExternalFunction {
    pub unsafe fn is_wasm_external_function(object: TaggedObject) -> bool {
        WasmExportedFunction::is_wasm_exported_function(object) || WasmCapiFunction::is_wasm_capi_function(object)
    }
}

impl WasmExceptionTag {
    pub unsafe fn make(isolate: Ptr<Isolate>, mut index: i32) -> DirectHandle<Self> {
        FactoryBase::<Factory>::make_3::<Self, { AllocationType::Old as u8 }, Ptr<i32>, i32>(
            &*isolate.factory(),
            index.p(),
        )
    }
}

/// Tries to canonicalize a HeapNumber to an i31ref Smi. If it fails, tries to
/// share the input if necessary; otherwise returns the original HeapNumber.
pub unsafe fn canonicalize_heap_number(
    number: DirectHandle<Object, Handle<Object>>,
    isolate: Ptr<Isolate>,
    is_shared: SharedFlag,
) -> DirectHandle<Object, Handle<Object>> {
    let heap_number = cast::<HeapNumber, Object, _, DirectHandle<HeapNumber>>(number);
    let double_value = heap_number.value();
    if double_value >= INT31_MIN_VALUE as f64
        && double_value <= INT31_MAX_VALUE as f64
        && !is_minus_zero(double_value)
        && double_value == fast_i2_d(fast_d2_i(double_value))
    {
        return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
            Smi::from_int(fast_d2_i(double_value)),
            isolate,
        ));
    }
    if *is_shared.to_ref() && !HeapLayout::in_any_shared_space(heap_number.deref().base) {
        return DirectHandle::from_handle_heap_number(isolate.factory().new_heap_number_shared_old(double_value));
    }
    number
}

/// Tries to canonicalize a Smi into an i31 Smi. Returns a HeapNumber if it
/// fails.
pub unsafe fn canonicalize_smi(
    smi: DirectHandle<Object, Handle<Object>>,
    isolate: Ptr<Isolate>,
    is_shared: SharedFlag,
) -> DirectHandle<Object, Handle<Object>> {
    smi
}

#[inline]
pub unsafe fn check_expected_sharedness(
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
    expected: CanonicalValueType,
    error_message: Ptr<Ptr<i8>>,
) -> bool {
    if V8_FLAGS.wasm_shared.to_value() && value.deref_object().is_heap_object_strong() {
        let heap_obj = value.deref_object().cast();
        if *expected.is_shared().to_ref() && !HeapLayout::in_any_shared_space(heap_obj) {
            *error_message.m() = c"unshared object is not allowed for shared heap types".p();
            return false;
        } else if !*expected.is_shared().to_ref() && HeapLayout::in_writable_shared_space(heap_obj) {
            *error_message.m() = c"shared object is not allowed for unshared heap types".p();
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn convert_to_shared_if_expected(
    isolate: Ptr<Isolate>,
    value: Ptr<DirectHandle<Object, Handle<Object>>>,
    expected: CanonicalValueType,
    error_message: Ptr<Ptr<i8>>,
) -> bool {
    if V8_FLAGS.wasm_shared.to_value()
        && *expected.is_shared().to_ref()
        && (*value).deref_object().is_heap_object_strong()
    {
        let heap_obj = (*value).deref_object().cast();
        if !HeapLayout::in_any_shared_space(heap_obj) {
            if !Object::share_object(isolate, *value, ShouldThrow::DontThrow).to_handle_direct_handle_ptr(value) {
                *error_message.m() = c"unshared object is not allowed for shared heap types".p();
                return false;
            }
        }
    }
    true
}

#[inline]
pub unsafe fn unwrap_custom_map(
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<WasmCustomMap> {
    rt::dcheck!(is_wasm_custom_map_wrapper(value.deref_object()));
    let obj = cast::<WasmCustomMapWrapper, Object, _, DirectHandle<WasmCustomMapWrapper>>(value);
    direct_handle_tagged(obj.wrapped(), isolate)
}

/// Takes a {value} in the JS representation and typechecks it according to
/// {expected}. If the typecheck succeeds, returns the wasm representation of the
/// object; otherwise, returns the empty handle.
pub unsafe fn js_to_wasm_object(
    isolate: Ptr<Isolate>,
    mut value: DirectHandle<Object, Handle<Object>>,
    expected: CanonicalValueType,
    error_message: Ptr<Ptr<i8>>,
) -> MaybeDirectHandle<Object> {
    rt::dcheck!(expected.base.is_ref());
    if expected.is_nullable() && is_null_object(value.deref_object()) {
        if expected.is_abstract_ref() {
            match expected.generic_kind() {
                generic_kind::STRING_VIEW_WTF8 => {
                    *error_message.m() = c"stringview_wtf8 has no JS representation".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::STRING_VIEW_WTF16 => {
                    *error_message.m() = c"stringview_wtf16 has no JS representation".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::STRING_VIEW_ITER => {
                    *error_message.m() = c"stringview_iter has no JS representation".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::EXN => {
                    *error_message.m() = c"invalid type (ref null exn)".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::NO_EXN => {
                    *error_message.m() = c"invalid type (ref null noexn)".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::NO_CONT => {
                    *error_message.m() = c"invalid type (ref null nocont)".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::CONT => {
                    *error_message.m() = c"invalid type (ref null cont)".p();
                    return MaybeDirectHandle::new();
                }
                generic_kind::WAITQUEUE => {
                    *error_message.m() = c"waitqueue has no JS representation".p();
                    return MaybeDirectHandle::new();
                }
                _ => {}
            }
        }
        return MaybeDirectHandle::from_direct_handle_2(if expected.use_wasm_null() {
            DirectHandle::<Object, Handle<Object>>::from_handle_wasm_null(isolate.factory().wasm_null())
        } else {
            value
        });
    }
    if expected.has_index() {
        let canonical_index = expected.ref_index();
        let type_canonicalizer = get_wasm_engine().type_canonicalizer();
        if WasmExportedFunction::is_wasm_exported_function(value.deref_object()) {
            let function = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(value.deref_object());
            let real_type_index = function.shared().wasm_exported_function_data().internal().sig().index();
            if !type_canonicalizer.is_canonical_subtype(real_type_index, expected) {
                *error_message.m() = c"assigned exported function has to be a subtype of the expected type".p();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged(
                cast::<WasmExternalFunction, Object, _, Tagged<WasmExternalFunction>>(value.deref_object()).func_ref(),
                isolate,
            ));
        } else if WasmCapiFunction::is_wasm_capi_function(value.deref_object()) {
            if !cast::<WasmCapiFunction, Object, _, Tagged<WasmCapiFunction>>(value.deref_object())
                .matches_signature(canonical_index)
            {
                *error_message.m() = c"assigned C API function has to be a subtype of the expected type".p();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged(
                cast::<WasmExternalFunction, Object, _, Tagged<WasmExternalFunction>>(value.deref_object()).func_ref(),
                isolate,
            ));
        } else if is_wasm_struct(value.deref_object()) || is_wasm_array(value.deref_object()) {
            let wasm_obj = cast::<WasmObject, Object, _, DirectHandle<WasmObject>>(value);
            let type_info = wasm_obj.map().wasm_type_info();
            let actual_type = type_info.type_index();
            if !type_canonicalizer.is_canonical_subtype(actual_type, expected) {
                *error_message.m() = c"object is not a subtype of expected type".p();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::from_direct_handle_2(value);
        } else if is_wasm_custom_map_wrapper(value.deref_object()) {
            let wasm_obj = unwrap_custom_map(isolate, value);
            let type_info = wasm_obj.map().wasm_type_info();
            let actual_type = type_info.type_index();
            if !type_canonicalizer.is_canonical_subtype(actual_type, expected) {
                *error_message.m() = c"object is not a subtype of expected type".p();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(wasm_obj);
        } else {
            *error_message.m() = c"JS object does not match expected wasm type".p();
            return MaybeDirectHandle::new();
        }
    }
    match expected.generic_kind() {
        generic_kind::FUNC => {
            if !WasmExternalFunction::is_wasm_external_function(value.deref_object()) {
                *error_message.m() = c"function-typed object must be null (if nullable) or a Wasm function object".p();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged(
                cast::<WasmExternalFunction, Object, _, Tagged<WasmExternalFunction>>(value.deref_object()).func_ref(),
                isolate,
            ));
        }
        generic_kind::EXTERN => {
            if !convert_to_shared_if_expected(isolate, value.p(), expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if !is_null_object(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(value);
            }
            *error_message.m() = c"null is not allowed for (ref extern)".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::ANY => {
            if is_smi_object(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(canonicalize_smi(value, isolate, expected.is_shared()));
            }
            if is_heap_number(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(canonicalize_heap_number(
                    value,
                    isolate,
                    expected.is_shared(),
                ));
            }
            if !convert_to_shared_if_expected(isolate, value.p(), expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if is_wasm_custom_map_wrapper(value.deref_object()) {
                return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(unwrap_custom_map(
                    isolate, value,
                ));
            }
            if !is_null_object(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(value);
            }
            *error_message.m() = c"null is not allowed for (ref any)".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::EXN => {
            *error_message.m() = c"invalid type (ref exn)".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::CONT => {
            *error_message.m() = c"invalid type (ref cont)".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRUCT => {
            if !check_expected_sharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if is_wasm_struct(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(value);
            }
            if is_wasm_custom_map_wrapper(value.deref_object()) {
                return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(unwrap_custom_map(
                    isolate, value,
                ));
            }
            *error_message.m() = c"structref object must be null (if nullable) or a wasm struct".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::ARRAY => {
            if !check_expected_sharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if is_wasm_array(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(value);
            }
            *error_message.m() = c"arrayref object must be null (if nullable) or a wasm array".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::EQ => {
            if is_smi_object(value.deref_object()) {
                let truncated = canonicalize_smi(value, isolate, expected.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle_2(truncated);
                }
            } else if is_heap_number(value.deref_object()) {
                let truncated = canonicalize_heap_number(value, isolate, expected.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle_2(truncated);
                }
            } else if is_wasm_struct(value.deref_object()) || is_wasm_array(value.deref_object()) {
                if !check_expected_sharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::from_direct_handle_2(value);
            } else if is_wasm_custom_map_wrapper(value.deref_object()) {
                if !check_expected_sharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(unwrap_custom_map(
                    isolate, value,
                ));
            }
            *error_message.m() = c"eqref object must be null (if nullable), or a wasm struct/array, or a Number that fits in i31ref range".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::I31 => {
            if is_smi_object(value.deref_object()) {
                let truncated = canonicalize_smi(value, isolate, expected.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle_2(truncated);
                }
            } else if is_heap_number(value.deref_object()) {
                let truncated = canonicalize_heap_number(value, isolate, expected.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle_2(truncated);
                }
            }
            *error_message.m() = c"i31ref object must be null (if nullable) or a Number that fits in i31ref range".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING => {
            if is_string(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(value);
            }
            *error_message.m() = c"wrong type (expected a string)".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING_VIEW_WTF8 => {
            *error_message.m() = c"stringview_wtf8 has no JS representation".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING_VIEW_WTF16 => {
            *error_message.m() = c"stringview_wtf16 has no JS representation".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING_VIEW_ITER => {
            *error_message.m() = c"stringview_iter has no JS representation".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::WAITQUEUE => {
            *error_message.m() = c"waitqueue has no JS representation".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::NO_FUNC
        | generic_kind::NO_EXTERN
        | generic_kind::NO_EXN
        | generic_kind::NO_CONT
        | generic_kind::NO_WAITQUEUE
        | generic_kind::NONE => {
            *error_message.m() = c"only null allowed for null types".p();
            return MaybeDirectHandle::new();
        }
        generic_kind::VOID | generic_kind::TOP | generic_kind::BOTTOM | generic_kind::EXTERN_STRING => {}
        _ => {}
    }
    // Safely catch any corrupted values read from the sandbox. As of this
    // writing, callers ensure as well that no invalid types get here, but
    // it doesn't hurt to be explicit for future robustness.
    unreachable!()
}

/// Utility which canonicalizes {expected} in addition.
pub unsafe fn js_to_wasm_object_wasm_module(
    isolate: Ptr<Isolate>,
    module: Ptr<WasmModule>,
    value: DirectHandle<Object, Handle<Object>>,
    unsafe_expected_type: ValueType,
    error_message: Ptr<Ptr<i8>>,
) -> MaybeDirectHandle<Object> {
    let canonical: CanonicalValueType = if unsafe_expected_type.has_index() {
        sbxcheck!(
            !module.is_null() && module.has_type(unsafe_expected_type.ref_index()),
            c"module != nullptr && module->has_type(unsafe_expected_type.ref_index())"
        );
        module.canonical_type(unsafe_expected_type)
    } else {
        // Some code paths did check this before, but to be on the safe side we
        // check again here.
        sbxcheck!(unsafe_expected_type.is_valid(), c"unsafe_expected_type.is_valid()");
        CanonicalValueType { base: unsafe_expected_type.base }
    };
    js_to_wasm_object(isolate, value, canonical, error_message)
}

/// Takes a {value} in the Wasm representation and transforms it to the
/// respective JS representation. The caller is responsible for not providing an
/// object which cannot be transformed to JS.
pub unsafe fn wasm_to_js_object(
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
    unshare_strings: UnshareStringsMode,
) -> DirectHandle<Object, Handle<Object>> {
    if is_wasm_null(value.deref_object()) {
        return DirectHandle::<Object, Handle<Object>>::from_direct_handle_null_read_only(direct_handle_tagged(
            ReadOnlyRoots::from_isolate(isolate).null_value(),
            isolate,
        ));
    }
    if is_wasm_func_ref(value.deref_object()) {
        let internal = <DirectHandle<WasmInternalFunction>>::with_object(
            cast::<WasmFuncRef, Object, _, DirectHandle<WasmFuncRef>>(value)
                .internal(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        let mut external = <Tagged<JSFunction>>::new();
        if internal.try_get_external(external.p()) {
            return DirectHandle::from_direct_handle_js_function(direct_handle_tagged(external, isolate));
        }
        // Slow path:
        return DirectHandle::from_direct_handle_js_function(WasmInternalFunction::get_or_create_external(internal));
    }
    if is_string(value.deref_object()) {
        if !matches!(unshare_strings, UnshareStringsMode::KeepSharedStrings) {
            let string = cast::<String, Object, _, DirectHandle<String>>(value);
            if HeapLayout::in_writable_shared_space(string.deref().base) {
                return DirectHandle::from_direct_handle(String::unshare(isolate, string));
            }
        }
    } else if is_wasm_custom_map(value.deref_object()) {
        let map = cast::<WasmCustomMap, Object, _, DirectHandle<WasmCustomMap>>(value);
        let maybe_wrapper = TaggedObject::from_tagged_impl(map.js_wrapper().base.base);
        if !is_null_object(maybe_wrapper) {
            return direct_handle_tagged(maybe_wrapper, isolate);
        }
        return DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_custom_map_wrapper(
            WasmCustomMap::create_js_wrapper(isolate, map),
        );
    }
    value
}
