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
use crate::include::v8_maybe::{Destroy, New};
use crate::lib::algorithm::{clamp, min};
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::bit::bit_ceil;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, eq_x, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseWasmWrapperHandle, optional, optional_2};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapWasmWrapperHandleSharedPtr, eq_hash_const_iterator};
use crate::lib::vector::vector;
use crate::opaque::{ResizableFlagTag, SharedFlagTag};
use crate::src::base::atomicops::{acquire_load_i32, release_store_i32};
use crate::src::base::bit_field::BitField;
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::build_config::MINIMUM_OS_PAGE_SIZE;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_le, check_le_3, check_lt_2, cmp_eq_impl_10, cmp_eq_impl_8, cmp_eq_impl_i32_lhs,
    cmp_ge_impl, cmp_ne_impl_usize, fatal_no_security_impact, unimplemented, unreachable, v8_fatal,
};
use crate::src::base::macros::is_aligned;
use crate::src::base::memory::{memory, read_unaligned_value, read_unaligned_value_2, write_unaligned_value};
use crate::src::base::strong_alias::{HasGuardRegions, ResizableFlag, SafeHeapObjectSize, SharedFlag, eq};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::signature::{FunctionSig, Signature};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ADAPT, AcquireLoadTag, AllocationAlignment, AllocationHint, AllocationType, DOUBLE_SIZE, HeapObjectReferenceType,
    MAX_INT, MAX_UINT32, NewJSObjectType, OBJECT_ALIGNMENT_BITS, POINTER_ALIGNMENT_MASK, PtrComprCageBase,
    RELEASE_STORE, SYSTEM_POINTER_SIZE, ShouldThrow, StoreOrigin, TAGGED_SIZE, UINT32_SIZE, UINT8_SIZE,
    WasmCodePointer,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::{
    TrustedSpaceCompressionScheme, read_maybe_unaligned_value, write_maybe_unaligned_value,
};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::{cmp_lt_impl_lhs_u32_u32, cmp_lt_impl_lhs_usize};
use crate::src::copies::base::macros::{round_down_with_m_u32, round_up_x_i32};
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::copies::lib::algorithm::{any_of_wasm_memory, fill_u8};
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_wasm_objects::GetFieldValue;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleSmi, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::{ConstructWithIndex, ConstructWithInternal, FactoryBase};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{fast_d2_i, fast_i2_d, is_minus_zero};
use crate::src::objects::fixed_primitive_array;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry, GrowMode, WasmMemoryFlag};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraitsImpl, cast, checked_cast, checked_cast_tagged, is, trusted_cast, try_cast_tagged, try_cast_tagged_union,
    try_cast_union_direct_handle, unchecked_cast_heap_object,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, ELEMENT_SIZE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseProtectedFixedArray, TaggedArrayBaseProtectedWeakFixedArray, TrustedFixedArray, WeakArrayList,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedIntegerArrayBase, FixedUInt32Array, PrimitiveArrayBase, TrustedByteArray, TrustedFixedAddressArray,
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
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_macros::field_addr;
use crate::src::objects::object_predicates::{is_js_object_that_can_be_tracked_as_prototype_heap_object, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsJSArrayBuffer, CastTraitsWasmExportedFunctionData, CastTraitsWasmImportData,
    CastTraitsWasmTrustedInstanceData, Object, SharedObjectConditionalSafePublishGuard, VARIABLE_SIZE_SENTINEL,
    WriteBarrierMode,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{is_null, is_null_object, is_undefined, is_undefined_object, is_wasm_null};
use crate::src::objects::pod_array::{PodArrayBase, TrustedPodArray};
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::{Struct, Tuple2};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedUnionHeapNumber,
    TaggedUnionMapWeak, TaggedUnionTrustedObject, Weak, make_weak,
};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember, TaggedMemberHeapNumber, UnalignedValueMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{JSAny, JSObjectOrUndefined, JSPrototype, MaybeObject, Union, Union3, Union4};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::sandbox;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_bounds, sbxcheck_le};
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::trusted_pointer::{CodePointerMember, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::{
    WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG, WASM_SUSPENDER_TRUSTED_POINTER_TAG,
    WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::function_compiler::{JSToWasmWrapperCompilationUnit, can_use_generic_js_to_wasm_wrapper};
use crate::src::wasm::module_instantiate::{
    ImportCallKind, PrecreateExternal, Promise, Suspend, initialize_element_segment,
};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::struct_types::{ArrayType, CanonicalStructType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, RefTypeKind, TypeIndex, ValueKind,
    ValueType, WASM_BOTTOM, WASM_FUNC_REF, generic_kind,
};
use crate::src::wasm::wasm_code_manager::{INVALID_WASM_CODE_POINTER, NativeModule, WasmCode};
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
    AddressType, BoundsCheckStrategy, LazilyGeneratedNames, ModuleWireBytes, TypeDefinition, WasmDataSegment,
    WasmFunction, WasmGlobal, WasmMemory, WasmModule, WasmTag, WireBytesRef, print_signature,
};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use rt::offset_of;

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

impl WasmTableObject {
    #[inline]
    pub unsafe fn set_padding_for_address_type_0(this: *mut Self, value: u8) {
        (*this).padding_for_address_type_0 = value;
    }

    #[inline]
    pub unsafe fn set_padding_for_address_type_1(this: *mut Self, value: u16) {
        (*this).padding_for_address_type_1 = value;
    }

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

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn set_padding_for_flags_0(this: *mut Self, value: u8) { (*this).padding_for_flags_0 = value; }

    #[inline]
    pub unsafe fn set_padding_for_flags_1(this: *mut Self, value: u16) { (*this).padding_for_flags_1 = value; }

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

pub static TAGGED_FIELD_NAMES: rt::Const<array<*const i8, 13>> = rt::Const::new(array::<*const i8, 13> {
    __elems: [
        c"instance_object".as_ptr(),
        c"native_context".as_ptr(),
        c"memory_objects".as_ptr(),
        c"untagged_globals_buffer".as_ptr(),
        c"tagged_globals_buffer".as_ptr(),
        c"imported_mutable_globals_buffers".as_ptr(),
        c"imported_mutable_globals_offsets".as_ptr(),
        c"tables".as_ptr(),
        c"func_refs".as_ptr(),
        c"managed_object_maps".as_ptr(),
        c"feedback_vectors".as_ptr(),
        c"well_known_imports".as_ptr(),
        c"element_segments".as_ptr(),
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

pub static PROTECTED_FIELD_NAMES: rt::Const<array<*const i8, 8>> = rt::Const::new(array::<*const i8, 8> {
    __elems: [
        c"memory_bases_and_sizes".as_ptr(),
        c"shared_memory_backing_stores".as_ptr(),
        c"data_segments".as_ptr(),
        c"dispatch_table0".as_ptr(),
        c"dispatch_tables".as_ptr(),
        c"dispatch_table_for_imports".as_ptr(),
        c"tags_table".as_ptr(),
        c"managed_native_module".as_ptr(),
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
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapWasmWrapperHandleSharedPtr::destroy_2(&raw mut (*this).wrappers);
    }
}

rt::forward!(WasmDispatchTableData as New: new() -> Self = Self::new);
rt::forward!(WasmDispatchTableData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTable {
    pub base: ExposedTrustedObject,
}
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
    pub unsafe fn size_for(length: i32) -> i32 {
        Self::ENTRIES_OFFSET.wrapping_add((length as usize).wrapping_mul(Self::ENTRY_SIZE)) as i32
    }

    #[inline]
    pub unsafe fn offset_of(index: i32) -> i32 { Self::size_for(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableForImports {
    pub base: TrustedObject,
}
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
    pub unsafe fn size_for(length: i32) -> i32 {
        Self::ENTRIES_OFFSET.wrapping_add((length as usize).wrapping_mul(Self::ENTRY_SIZE)) as i32
    }

    #[inline]
    pub unsafe fn offset_of(index: i32) -> i32 { Self::size_for(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExceptionPackage {
    pub base: JSObject,
}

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

/// An external function exposed to Wasm via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunction {
    pub base: JSFunction,
}

/// Any external function that can be imported/exported in modules. This abstract
/// class just dispatches to the following concrete classes:
///  - {WasmExportedFunction}: A proper Wasm function exported from a module.
///  - {WasmCapiFunction}: A function constructed via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternalFunction {
    pub base: JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionData {
    pub base: ExposedTrustedObject,
    pub func_ref: TaggedMember<WasmFuncRef>,
    pub js_promise_flags: TaggedMember<Smi>,
    pub protected_internal: TaggedMember<WasmInternalFunction, TrustedSpaceCompressionScheme>,
}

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

impl WasmInternalFunction {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRef {
    pub base: HeapObject,
    pub trusted_internal: TrustedPointerMember<WasmInternalFunction>,
}

impl WasmFuncRef {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunctionData {
    pub base: WasmFunctionData,
    pub embedder_data: TaggedMember<CppGCManagedBase>,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeInfo {
    pub base: HeapObject,
    pub canonical_type: u32,
    pub canonical_element_type: u32,
    pub supertypes_length: TaggedMember<Smi>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl WasmTypeInfo {
    #[inline]
    pub unsafe fn supertypes(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn supertypes_mut(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStruct {
    pub base: WasmObject,
}

impl WasmStruct {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    #[inline]
    pub unsafe fn size(type_: *const StructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        Self::HEADER_SIZE
            .wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
            .max(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn size_canonical_struct_type(type_: *const CanonicalStructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        Self::HEADER_SIZE
            .wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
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

impl WasmCustomMap {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

impl WasmStruct {
    /// Useful for both WasmStruct and WasmCustomMap; {type} distinguishes.
    #[inline]
    pub unsafe fn field_offset(type_: *const StructType, field_index: i32) -> i32 {
        let header_size: i32 = if StructTypeBase::is_descriptor(type_ as *const StructTypeBase)
            && V8_FLAGS.wasm_merged_descriptors.to_bool()
        {
            WasmCustomMap::HEADER_SIZE
        } else {
            Self::HEADER_SIZE
        };
        header_size
            .wrapping_add(StructTypeBase::field_offset(type_ as *const StructTypeBase, field_index as u32) as i32)
    }
}

impl WasmCustomMap {
    #[inline]
    pub unsafe fn size(type_: *const StructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        const { assert!(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE <= Self::HEADER_SIZE) };
        Self::HEADER_SIZE.wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
    }

    #[inline]
    pub unsafe fn size_canonical_struct_type(type_: *const CanonicalStructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        const { assert!(Smi::MAX_VALUE <= MAX_INT) };
        const { assert!(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE <= Self::HEADER_SIZE) };
        Self::HEADER_SIZE.wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMapWrapper {
    pub base: JSObject,
    pub wrapped: TaggedMember<WasmCustomMap>,
}

impl WasmCustomMapWrapper {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArray {
    pub base: WasmObject,
    pub length: u32,
}

impl WasmArray {
    #[inline]
    pub unsafe fn max_length(type_: *const ArrayType) -> i32 {
        Self::max_length_u32((*type_).element_type().base.value_kind_size() as u32)
    }

    /// Unshared WasmArrays have a 12-byte header (when TAGGED_SIZE == 4). Shared
    /// WasmArrays are allocated with 8-byte alignment (`DoubleAligned`, which is
    /// also the only alignment supported by Large Object Space) and pad their
    /// header to a multiple of 8 bytes (`DOUBLE_SIZE`, i.e. 16 bytes when
    /// TAGGED_SIZE == 4), so that their elements are 8-byte aligned as required
    /// for atomic 8-byte-wide accesses on some platforms.
    #[inline]
    pub unsafe fn header_size_with_is_shared(is_shared: SharedFlag) -> i32 {
        (if *SharedFlag::to_bool(&raw const is_shared) {
            round_up_x_i32(size_of::<Self>() as i32, DOUBLE_SIZE as isize) as usize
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
        round_down_with_m_u32(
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

impl WasmSuspenderObject {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspendingObject {
    pub base: JSObject,
    pub callable: TaggedMember<JSReceiver>,
}

impl WasmSuspendingObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmContinuationObject {
    pub base: HeapObject,
    pub stack_obj: TaggedMember<WasmStackObject>,
}

impl WasmContinuationObject {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObject {
    pub base: HeapObject,
    pub stack: ExternalPointerMember,
}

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

impl WasmStringViewIter {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNull {
    pub base: HeapObject,
}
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
    pub unsafe fn managed_native_module(this: *const Self) -> Tagged<CppGCManaged<NativeModule>> {
        (*this).managed_native_module.load()
    }

    #[inline]
    pub unsafe fn set_managed_native_module(
        this: *mut Self,
        value: Tagged<CppGCManaged<NativeModule>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<NativeModule>>>::store(
            &raw mut (*this).managed_native_module,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged<Script> { (*this).script.load() }

    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: Tagged<Script>, mode: WriteBarrierMode) {
        <TaggedMember<Script>>::store(&raw mut (*this).script, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> CppGCManagedPtr<NativeModule> {
        CppGCManaged::<NativeModule>::ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(
            Self::managed_native_module(this).arrow(),
        )
    }
}

impl WasmMemoryObject {
    /// WasmMemoryObject
    #[inline]
    pub unsafe fn array_buffer(this: *const Self) -> TaggedUnion<Union<JSArrayBuffer, Undefined>> {
        (*this).array_buffer.load_2()
    }

    #[inline]
    pub unsafe fn set_array_buffer(
        this: *mut Self,
        value: TaggedUnion<Union<JSArrayBuffer, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<JSArrayBuffer, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).array_buffer,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_backing_store(this: *const Self) -> Tagged<CppGCManaged<BackingStore>> {
        (*this).managed_backing_store.load()
    }

    #[inline]
    pub unsafe fn set_managed_backing_store(
        this: *mut Self,
        value: Tagged<CppGCManaged<BackingStore>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<BackingStore>>>::store(
            &raw mut (*this).managed_backing_store,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn maximum_pages(this: *const Self) -> i32 { (*this).maximum_pages.load_smi().value() }

    #[inline]
    pub unsafe fn set_maximum_pages(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).maximum_pages,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn instances(this: *const Self) -> Tagged<WeakArrayList> { (*this).instances.load() }

    #[inline]
    pub unsafe fn set_instances(this: *mut Self, value: Tagged<WeakArrayList>, mode: WriteBarrierMode) {
        <TaggedMember<WeakArrayList>>::store(&raw mut (*this).instances, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn address_type(this: *const Self) -> AddressType { AddressType::from_raw((*this).address_type) }

    #[inline]
    pub unsafe fn set_address_type(this: *mut Self, value: AddressType) { (*this).address_type = value as u8; }

    #[inline]
    pub unsafe fn backing_store(this: *const Self) -> CppGCManagedPtr<BackingStore> {
        CppGCManaged::<BackingStore>::ptr::<{ TypeIdForManaged::<BackingStore>::VALUE as u32 }>(
            Self::managed_backing_store(this).arrow(),
        )
    }
}

impl WasmGlobalObject {
    /// WasmGlobalObject
    #[inline]
    pub unsafe fn buffer(this: *const Self) -> TaggedUnion<Union<ByteArray, FixedArray>> { (*this).buffer.load_2() }

    #[inline]
    pub unsafe fn set_buffer(
        this: *mut Self,
        value: TaggedUnion<Union<ByteArray, FixedArray>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<ByteArray, FixedArray>>>::store_heap_object_ptr(
            &raw mut (*this).buffer,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).raw_type.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).raw_type,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> i32 { (*this).offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).offset,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn is_mutable(this: *const Self) -> i32 { (*this).is_mutable.load_smi().value() }

    #[inline]
    pub unsafe fn set_is_mutable(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).is_mutable,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn trusted_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        TrustedPointerMember::<WasmTrustedInstanceData>::load::<{ WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            &raw const (*this).trusted_data,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<WasmTrustedInstanceData>::store::<
            Tagged<WasmTrustedInstanceData>,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(&raw mut (*this).trusted_data, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember::<WasmTrustedInstanceData>::is_empty(&raw const (*this).trusted_data)
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember::<WasmTrustedInstanceData>::clear(
            &raw mut (*this).trusted_data,
            &raw mut (*this).base.base.base,
        );
    }

    #[inline]
    pub unsafe fn unsafe_type(this: *const Self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::from_raw_bit_field(Self::raw_type(this) as u32);
        sbxcheck!(type_.base.is_valid(), c"type.is_valid()");
        type_
    }

    #[inline]
    pub unsafe fn set_unsafe_type(this: *mut Self, value: ValueType) {
        Self::set_raw_type(this, value.base.raw_bit_field() as i32);
    }

    #[inline]
    pub unsafe fn get_i32(this: *const Self) -> i32 { read_unaligned_value::<i32>(Self::storage(this)) }

    #[inline]
    pub unsafe fn get_i64(this: *const Self) -> isize { read_unaligned_value::<isize>(Self::storage(this)) }

    #[inline]
    pub unsafe fn get_f32(this: *const Self) -> f32 { read_unaligned_value::<f32>(Self::storage(this)) }

    #[inline]
    pub unsafe fn get_f64(this: *const Self) -> f64 { read_unaligned_value::<f64>(Self::storage(this)) }

    #[inline]
    pub unsafe fn get_s128_raw_bytes(this: *const Self) -> *mut u8 { Self::storage(this) as *mut u8 }

    #[inline]
    pub unsafe fn get_ref(this: *const Self) -> DirectHandle<Object> {
        // We use this getter for externref, funcref, and stringref.
        direct_handle_tagged::<TaggedObject, Object>(
            CompressedObjectSlot::new(Self::storage(this)).load(),
            Isolate::Current(),
        )
    }

    #[inline]
    pub unsafe fn set_i32(this: *mut Self, value: i32) { write_unaligned_value::<i32>(Self::storage(this), value); }

    #[inline]
    pub unsafe fn set_i64(this: *mut Self, value: isize) { write_unaligned_value::<isize>(Self::storage(this), value); }

    #[inline]
    pub unsafe fn set_f32(this: *mut Self, value: f32) { write_unaligned_value::<f32>(Self::storage(this), value); }

    #[inline]
    pub unsafe fn set_f64(this: *mut Self, value: f64) { write_unaligned_value::<f64>(Self::storage(this), value); }

    /// {value} must be an object in Wasm representation.
    #[inline]
    pub unsafe fn set_ref(this: *mut Self, value: DirectHandle<Object>) {
        let slot = CompressedMaybeObjectSlot::new(Self::storage(this));
        // Use relaxed store (like `FixedArray::set`) to avoid races with concurrent
        // marking.
        slot.relaxed_store(
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                value.deref_object(),
            ),
        );
        WriteBarrier::for_value_object(
            Self::buffer(this).base,
            slot,
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns a raw pointer into the buffer where this global's value is stored.
    #[inline]
    pub unsafe fn storage(this: *const Self) -> usize {
        // Quick verification that the returned pointer is within the buffer's data.
        HeapObject::ptr(Self::buffer(this).base.arrow()).wrapping_add(Self::offset(this) as usize)
    }
}

impl WasmTrustedInstanceData {
    // WasmTrustedInstanceData

    #[inline]
    pub unsafe fn set_memory0_start(this: *mut Self, value: *mut u8) {
        // WasmTrustedInstanceData

        write_maybe_unaligned_value::<*mut u8>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::MEMORY0_START_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    /// For unshared memory, stores the byte size directly. For shared memory,
    /// stores the address of the atomic byte length (std::atomic<size_t>*).
    #[inline]
    pub unsafe fn set_memory0_size_or_address(this: *mut Self, value: usize) {
        write_maybe_unaligned_value::<usize>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::MEMORY0_SIZE_OR_ADDRESS_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn managed_native_module(this: *const Self) -> Tagged<TrustedManaged<NativeModule>> {
        TrustedObject::read_protected_pointer_field::<TrustedManaged<NativeModule>>(
            &raw const (*this).base.base,
            Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_managed_native_module(
        this: *mut Self,
        value: Tagged<TrustedManaged<NativeModule>>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<TrustedManaged<NativeModule>>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_MANAGED_NATIVE_MODULE_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedManaged<NativeModule>>(value),
            mode,
        );
    }

    /// `imported_mutable_globals_buffers`: Stores (per imported mutable global)
    /// the `FixedArray` (for ref-typed globals) or `ByteArray` (non-ref) that
    /// stores the global's value (similar to `WasmGlobalObject::buffer`).
    /// TODO(clemensb): Merge this with `imported_mutable_globals_offsets` into a
    /// single data structure (for faster access).
    #[inline]
    pub unsafe fn imported_mutable_globals_buffers(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 16>>::load::<Tagged<FixedArray>, 16>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_buffers(
        this: *mut Self,
        value: Tagged<FixedArray>,
        mode: WriteBarrierMode,
    ) {
        <TaggedField<FixedArray, 16>>::store::<16>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
            ),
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
    pub unsafe fn imported_mutable_globals_offsets(this: *const Self) -> Tagged<FixedUInt32Array> {
        <TaggedField<FixedUInt32Array, 20>>::load::<Tagged<FixedUInt32Array>, 20>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_offsets(
        this: *mut Self,
        value: Tagged<FixedUInt32Array>,
        mode: WriteBarrierMode,
    ) {
        <TaggedField<FixedUInt32Array, 20>>::store::<20>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedUInt32Array>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_jump_table_start(this: *mut Self, value: usize) {
        write_maybe_unaligned_value::<usize>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::JUMP_TABLE_START_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_hook_on_function_call_address(this: *mut Self, value: usize) {
        write_maybe_unaligned_value::<usize>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_tiering_budget_array(this: *mut Self, value: *mut atomic<u32, AtomicBaseTrue<u32>>) {
        write_maybe_unaligned_value::<*mut atomic<u32, AtomicBaseTrue<u32>>>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::TIERING_BUDGET_ARRAY_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn tiering_budget_array(this: *const Self) -> *mut atomic<u32, AtomicBaseTrue<u32>> {
        read_maybe_unaligned_value::<*mut atomic<u32, AtomicBaseTrue<u32>>>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::TIERING_BUDGET_ARRAY_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
        )
    }

    #[inline]
    pub unsafe fn memory_bases_and_sizes(this: *const Self) -> Tagged<TrustedFixedAddressArray> {
        TrustedObject::read_protected_pointer_field::<TrustedFixedAddressArray>(
            &raw const (*this).base.base,
            Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_memory_bases_and_sizes(
        this: *mut Self,
        value: Tagged<TrustedFixedAddressArray>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<TrustedFixedAddressArray>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedFixedAddressArray>(value),
            mode,
        );
    }

    /// Indexed by memory index: holds a TrustedManaged<BackingStore> for each
    /// shared memory (and Smi::zero() for non-shared memories) to keep the
    /// BackingStore and its atomic byte_length (referenced by
    /// memory0_size_or_address and memory_bases_and_sizes) alive from trusted
    /// space. Empty if the module has no shared memories.
    #[inline]
    pub unsafe fn set_shared_memory_backing_stores(
        this: *mut Self,
        value: Tagged<ProtectedFixedArray>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<ProtectedFixedArray>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<ProtectedFixedArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn shared_memory_backing_stores(this: *const Self) -> Tagged<ProtectedFixedArray> {
        TrustedObject::read_protected_pointer_field::<ProtectedFixedArray>(
            &raw const (*this).base.base,
            Self::PROTECTED_SHARED_MEMORY_BACKING_STORES_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn data_segments(this: *const Self) -> Tagged<TrustedPodArray<WireBytesRef>> {
        TrustedObject::read_protected_pointer_field::<TrustedPodArray<WireBytesRef>>(
            &raw const (*this).base.base,
            Self::PROTECTED_DATA_SEGMENTS_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_data_segments(
        this: *mut Self,
        value: Tagged<TrustedPodArray<WireBytesRef>>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_DATA_SEGMENTS_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<TrustedPodArray<WireBytesRef>>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_DATA_SEGMENTS_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedPodArray<WireBytesRef>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn element_segments(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 76>>::load::<Tagged<FixedArray>, 76>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_element_segments(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 76>>::store::<76>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::ELEMENT_SEGMENTS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_break_on_entry(this: *mut Self, value: u8) {
        write_maybe_unaligned_value::<u8>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::BREAK_ON_ENTRY_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn has_instance_object(this: *const Self) -> bool {
        let value = <TaggedField<Object, 80>>::load::<TaggedObject, 80>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        );
        !is_undefined_object(value)
    }

    #[inline]
    pub unsafe fn instance_object(this: *const Self) -> Tagged<WasmInstanceObject> {
        <TaggedField<WasmInstanceObject, 80>>::load::<Tagged<WasmInstanceObject>, 80>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_instance_object(this: *mut Self, value: Tagged<WasmInstanceObject>, mode: WriteBarrierMode) {
        <TaggedField<WasmInstanceObject, 80>>::store::<80>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<WasmInstanceObject>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::INSTANCE_OBJECT_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged<NativeContext> {
        <TaggedField<NativeContext, 84>>::load::<Tagged<NativeContext>, 84>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        <TaggedField<NativeContext, 84>>::store::<84>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<NativeContext>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::NATIVE_CONTEXT_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn memory_objects(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 88>>::load::<Tagged<FixedArray>, 88>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_memory_objects(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 88>>::store::<88>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::MEMORY_OBJECTS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    /// `untagged_globals_buffer`: Storage for non-ref globals.
    #[inline]
    pub unsafe fn set_untagged_globals_buffer(this: *mut Self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        <TaggedField<ByteArray, 92>>::store::<92>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<ByteArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn untagged_globals_buffer(this: *const Self) -> Tagged<ByteArray> {
        <TaggedField<ByteArray, 92>>::load::<Tagged<ByteArray>, 92>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    /// `tagged_globals_buffer`: Storage for ref-typed globals.
    #[inline]
    pub unsafe fn set_tagged_globals_buffer(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 96>>::store::<96>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tagged_globals_buffer(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 96>>::load::<Tagged<FixedArray>, 96>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    /// tables: FixedArray of WasmTableObject.
    #[inline]
    pub unsafe fn set_tables(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 100>>::store::<100>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::TABLES_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tables(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 100>>::load::<Tagged<FixedArray>, 100>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn dispatch_table0(this: *const Self) -> Tagged<WasmDispatchTable> {
        TrustedObject::read_protected_pointer_field::<WasmDispatchTable>(
            &raw const (*this).base.base,
            Self::PROTECTED_DISPATCH_TABLE0_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table0(this: *mut Self, value: Tagged<WasmDispatchTable>, mode: WriteBarrierMode) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_DISPATCH_TABLE0_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<WasmDispatchTable>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_DISPATCH_TABLE0_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<WasmDispatchTable>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_tables(this: *const Self) -> Tagged<ProtectedFixedArray> {
        TrustedObject::read_protected_pointer_field::<ProtectedFixedArray>(
            &raw const (*this).base.base,
            Self::PROTECTED_DISPATCH_TABLES_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_tables(this: *mut Self, value: Tagged<ProtectedFixedArray>, mode: WriteBarrierMode) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_DISPATCH_TABLES_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<ProtectedFixedArray>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_DISPATCH_TABLES_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<ProtectedFixedArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_table_for_imports(this: *const Self) -> Tagged<WasmDispatchTableForImports> {
        TrustedObject::read_protected_pointer_field::<WasmDispatchTableForImports>(
            &raw const (*this).base.base,
            Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table_for_imports(
        this: *mut Self,
        value: Tagged<WasmDispatchTableForImports>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<WasmDispatchTableForImports>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<WasmDispatchTableForImports>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_tags_table(this: *const Self) -> bool {
        !TrustedObject::is_protected_pointer_field_empty(
            &raw const (*this).base.base,
            Self::PROTECTED_TAGS_TABLE_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_tags_table(this: *mut Self, value: Tagged<TrustedFixedArray>, mode: WriteBarrierMode) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_TAGS_TABLE_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<TrustedFixedArray>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_TAGS_TABLE_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedFixedArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn tags_table(this: *const Self) -> Tagged<TrustedFixedArray> {
        TrustedObject::read_protected_pointer_field::<TrustedFixedArray>(
            &raw const (*this).base.base,
            Self::PROTECTED_TAGS_TABLE_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn func_refs(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 112>>::load::<Tagged<FixedArray>, 112>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_func_refs(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 112>>::store::<112>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::FUNC_REFS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_object_maps(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 116>>::load::<Tagged<FixedArray>, 116>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_managed_object_maps(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 116>>::store::<116>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::MANAGED_OBJECT_MAPS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn feedback_vectors(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 120>>::load::<Tagged<FixedArray>, 120>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_feedback_vectors(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 120>>::store::<120>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::FEEDBACK_VECTORS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_well_known_imports(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedField<FixedArray, 124>>::store::<124>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value::<FixedArray>(
            <Tagged<Self>>::from_ptr(this).base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<Self>>::from_ptr(this).arrow() as *const HeapObject,
                Self::WELL_KNOWN_IMPORTS_OFFSET as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn well_known_imports(this: *const Self) -> Tagged<FixedArray> {
        <TaggedField<FixedArray, 124>>::load::<Tagged<FixedArray>, 124>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn memory_object(this: *const Self, memory_index: i32) -> Tagged<WasmMemoryObject> {
        cast::<TaggedObject, Tagged<WasmMemoryObject>, WasmMemoryObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                Self::memory_objects(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                memory_index as u32,
            ),
        )
    }

    #[inline]
    pub unsafe fn memory_base(this: *const Self, memory_index: u32) -> *mut u8 {
        let bases_and_sizes_length = *SafeHeapObjectSize::value_move(&mut FixedIntegerArrayBase::<
            usize,
            TrustedByteArray,
        >::length::<TrustedFixedArrayBase>(
            Self::memory_bases_and_sizes(this).arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
        ));
        let _cmp = cmp_eq_impl_8(bases_and_sizes_length % 2, 0);
        rt::check!(_cmp, v8_fatal, c"bases_and_sizes_length % 2u == 0u");
        let _cmp = cmp_lt_impl_lhs_u32_u32(memory_index, bases_and_sizes_length / 2);
        rt::check!(_cmp, v8_fatal, c"memory_index < bases_and_sizes_length / 2u");
        FixedIntegerArrayBase::<usize, TrustedByteArray>::get(
            Self::memory_bases_and_sizes(this).arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
            2u32.wrapping_mul(memory_index),
        ) as *mut u8
    }

    #[inline]
    pub unsafe fn memory_size(this: *const Self, memory_index: u32) -> usize {
        let bases_and_sizes_length = *SafeHeapObjectSize::value_move(&mut FixedIntegerArrayBase::<
            usize,
            TrustedByteArray,
        >::length::<TrustedFixedArrayBase>(
            Self::memory_bases_and_sizes(this).arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
        ));
        let _cmp = cmp_eq_impl_8(bases_and_sizes_length % 2, 0);
        rt::check!(_cmp, v8_fatal, c"bases_and_sizes_length % 2u == 0u");
        let _cmp = cmp_lt_impl_lhs_u32_u32(memory_index, bases_and_sizes_length / 2);
        rt::check!(_cmp, v8_fatal, c"memory_index < bases_and_sizes_length / 2u");
        let size_or_address = FixedIntegerArrayBase::<usize, TrustedByteArray>::get(
            Self::memory_bases_and_sizes(this).arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
            2u32.wrapping_mul(memory_index).wrapping_add(1),
        );
        if *SharedFlag::to_bool(
            &raw const (*vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*Self::module(this)).memories,
                memory_index as usize,
            ))
            .is_shared,
        ) {
            if size_or_address == NULL_ADDRESS {
                return 0;
            }
            return __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*(size_or_address as *const atomic<usize, AtomicBaseTrue<usize>>)).base.base,
                MEMORY_ORDER_SEQ_CST,
            );
        }
        size_or_address
    }

    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule {
        TrustedManaged::<NativeModule>::unsafe_raw(Self::managed_native_module(this).arrow())
    }

    #[inline]
    pub unsafe fn module_object(this: *const Self) -> Tagged<WasmModuleObject> {
        WasmInstanceObject::module_object(Self::instance_object(this).arrow())
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *const WasmModule { NativeModule::module(Self::native_module(this)) }

    #[inline]
    pub unsafe fn dispatch_table(this: *const Self, i: u32) -> Tagged<WasmDispatchTable> {
        if i == 0 {
            return Self::dispatch_table0(this);
        }
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            Tagged<WasmDispatchTable>,
            WasmDispatchTable,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get(
            Self::dispatch_tables(this).arrow() as *const TaggedArrayBaseProtectedFixedArray,
            i,
        ))
    }
}

impl WasmInstanceObject {
    /// WasmInstanceObject
    #[inline]
    pub unsafe fn trusted_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        TrustedPointerMember::<WasmTrustedInstanceData>::load::<{ WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            &raw const (*this).trusted_data,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<WasmTrustedInstanceData>::store::<
            Tagged<WasmTrustedInstanceData>,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(&raw mut (*this).trusted_data, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn trusted_data_allow_unpublished(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged<WasmTrustedInstanceData> {
        let obj = TrustedPointerSlot::relaxed_load_allow_unpublished(
            &HeapObject::raw_trusted_pointer_field(
                &raw const (*this).base.base.base,
                offset_of!(Self, trusted_data) as i32,
                CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
            ),
            isolate,
        );
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(obj)
    }

    #[inline]
    pub unsafe fn module_object(this: *const Self) -> Tagged<WasmModuleObject> { (*this).module_object.load() }

    #[inline]
    pub unsafe fn set_module_object(this: *mut Self, value: Tagged<WasmModuleObject>, mode: WriteBarrierMode) {
        <TaggedMember<WasmModuleObject>>::store(
            &raw mut (*this).module_object,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn exports_object(this: *const Self) -> Tagged<JSObject> { (*this).exports_object.load() }

    #[inline]
    pub unsafe fn set_exports_object(this: *mut Self, value: Tagged<JSObject>, mode: WriteBarrierMode) {
        <TaggedMember<JSObject>>::store(&raw mut (*this).exports_object, &raw mut (*this).base.base.base, value, mode);
    }
}

impl ImportedFunctionEntry {
    #[inline]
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
    pub unsafe fn protected_offheap_data(this: *const Self) -> Tagged<TrustedManaged<WasmDispatchTableData>> {
        TrustedObject::read_protected_pointer_field::<TrustedManaged<WasmDispatchTableData>>(
            &raw const (*this).base.base,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(
        this: *mut Self,
        value: Tagged<TrustedManaged<WasmDispatchTableData>>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<TrustedManaged<WasmDispatchTableData>>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedManaged<WasmDispatchTableData>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_protected_offheap_data(this: *const Self) -> bool {
        !TrustedObject::is_protected_pointer_field_empty(
            &raw const (*this).base.base,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn clear_protected_offheap_data(this: *mut Self) {
        TrustedObject::clear_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        );
    }
}

impl WasmDispatchTableForImports {
    /// TODO(jgruber): See the WasmDispatchTable block above:
    /// PROTECTED_POINTER_ACCESSORS expands to
    /// CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...) which does not
    /// work on a V8_OBJECT holder; spell the accessors out until the barrier
    /// macro is updated.
    #[inline]
    pub unsafe fn protected_offheap_data(this: *const Self) -> Tagged<TrustedManaged<WasmDispatchTableData>> {
        TrustedObject::read_protected_pointer_field::<TrustedManaged<WasmDispatchTableData>>(
            this as *const TrustedObject,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(
        this: *mut Self,
        value: Tagged<TrustedManaged<WasmDispatchTableData>>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::write_protected_pointer_field(
            this as *mut TrustedObject,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<TrustedManaged<WasmDispatchTableData>>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(this as *const TrustedObject),
            TrustedObject::raw_protected_pointer_field(
                this as *const TrustedObject,
                Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedManaged<WasmDispatchTableData>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_protected_offheap_data(this: *const Self) -> bool {
        !TrustedObject::is_protected_pointer_field_empty(
            this as *const TrustedObject,
            Self::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
        )
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn offheap_data(this: *const Self) -> *mut WasmDispatchTableData {
        if !Self::has_protected_offheap_data(this) {
            return std::ptr::null_mut::<WasmDispatchTableData>();
        }
        TrustedManaged::<WasmDispatchTableData>::unsafe_raw(Self::protected_offheap_data(this).arrow())
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn offheap_data(this: *const Self) -> *mut WasmDispatchTableData {
        if !Self::has_protected_offheap_data(this) {
            return std::ptr::null_mut::<WasmDispatchTableData>();
        }
        TrustedManaged::<WasmDispatchTableData>::unsafe_raw(Self::protected_offheap_data(this).arrow())
    }
}

impl WasmDispatchTable {
    /// Stores all WasmTrustedInstanceData that refer to this WasmDispatchTable.
    #[inline]
    pub unsafe fn protected_uses(this: *const Self) -> Tagged<ProtectedWeakFixedArray> {
        TrustedObject::read_protected_pointer_field::<ProtectedWeakFixedArray>(
            &raw const (*this).base.base,
            Self::PROTECTED_USES_OFFSET as i32,
        )
    }

    /// Stores all WasmTrustedInstanceData that refer to this WasmDispatchTable.
    #[inline]
    pub unsafe fn set_protected_uses(this: *mut Self, value: Tagged<ProtectedWeakFixedArray>, mode: WriteBarrierMode) {
        TrustedObject::write_protected_pointer_field(
            &raw mut (*this).base.base,
            Self::PROTECTED_USES_OFFSET as i32,
            <Tagged<TrustedObject>>::from_tagged::<ProtectedWeakFixedArray>(value),
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(&raw const (*this).base.base),
            TrustedObject::raw_protected_pointer_field(
                &raw const (*this).base.base,
                Self::PROTECTED_USES_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<ProtectedWeakFixedArray>(value),
            mode,
        );
    }

    /// Stores the canonical type of the table.
    #[inline]
    pub unsafe fn table_type(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::from_raw_bit_field(HeapObject::read_field::<u32>(
            &raw const (*this).base.base.base,
            Self::TABLE_TYPE_OFFSET,
        ))
    }

    /// Stores the canonical type of the table.
    #[inline]
    pub unsafe fn set_table_type(this: *mut Self, type_: CanonicalValueType) {
        HeapObject::write_field::<u32>(
            &raw const (*this).base.base.base,
            Self::TABLE_TYPE_OFFSET,
            type_.base.raw_bit_field(),
        );
    }

    #[inline]
    pub unsafe fn length_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        acquire_load_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::LENGTH_OFFSET)
                .wrapping_sub(HEAP_OBJECT_TAG as usize) as *const i32,
        )
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn length_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        acquire_load_i32(
            HeapObject::ptr(&raw const (*this).base.base)
                .wrapping_add(Self::LENGTH_OFFSET)
                .wrapping_sub(HEAP_OBJECT_TAG as usize) as *const i32,
        )
    }
}

impl WasmDispatchTable {
    /// The current length of this dispatch table. This is always <= the capacity.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        HeapObject::read_field::<i32>(&raw const (*this).base.base.base, Self::LENGTH_OFFSET)
    }
}

impl WasmDispatchTableForImports {
    /// The current length of this dispatch table. This is always <= the capacity.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        HeapObject::read_field::<i32>(&raw const (*this).base.base, Self::LENGTH_OFFSET)
    }
}

impl WasmDispatchTable {
    /// The current capacity. Can be bigger than the current length to allow for
    /// more efficient growing.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32 {
        HeapObject::read_field::<i32>(&raw const (*this).base.base.base, Self::CAPACITY_OFFSET)
    }

    /// {implicit_arg} will be a WasmImportData, a WasmTrustedInstanceData, or
    /// Smi::zero() (if the entry was cleared).
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self, index: i32) -> TaggedObject {
        let implicit_arg = TaggedObject::from_tagged_impl(
            TrustedObject::read_protected_pointer_field::<TrustedObject>(
                &raw const (*this).base.base,
                Self::offset_of(index).wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
            )
            .base
            .base,
        );
        implicit_arg
    }
}

impl WasmDispatchTableForImports {
    /// {implicit_arg} will be a WasmImportData, a WasmTrustedInstanceData, or
    /// Smi::zero() (if the entry was cleared).
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self, index: i32) -> TaggedObject {
        let implicit_arg = TaggedObject::from_tagged_impl(
            TrustedObject::read_protected_pointer_field::<TrustedObject>(
                this as *const TrustedObject,
                Self::offset_of(index).wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
            )
            .base
            .base,
        );
        implicit_arg
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn target(this: *const Self, index: i32) -> WasmCodePointer {
        if FlagValues::WASM_JITLESS.to_bool() {
            return INVALID_WASM_CODE_POINTER;
        }
        const { assert!(size_of::<WasmCodePointer>() == size_of::<u32>()) };
        WasmCodePointer::with_value(HeapObject::read_field::<u32>(
            &raw const (*this).base.base.base,
            Self::offset_of(index) as usize + Self::TARGET_BIAS,
        ))
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn target(this: *const Self, index: i32) -> WasmCodePointer {
        if FlagValues::WASM_JITLESS.to_bool() {
            return INVALID_WASM_CODE_POINTER;
        }
        const { assert!(size_of::<WasmCodePointer>() == size_of::<u32>()) };
        WasmCodePointer::with_value(HeapObject::read_field::<u32>(
            &raw const (*this).base.base,
            Self::offset_of(index) as usize + Self::TARGET_BIAS,
        ))
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn sig(this: *const Self, index: i32) -> CanonicalTypeIndex {
        CanonicalTypeIndex {
            base: TypeIndex {
                index: HeapObject::read_field::<u32>(
                    &raw const (*this).base.base.base,
                    (Self::offset_of(index) as usize).wrapping_add(Self::SIG_BIAS),
                ),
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
    pub unsafe fn importing_instance_data(this: *const Self) -> Tagged<WasmTrustedInstanceData> {
        (*this).protected_importing_instance_data.load()
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn set_importing_instance_data(
        this: *mut Self,
        value: Tagged<WasmTrustedInstanceData>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::<WasmTrustedInstanceData, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).protected_importing_instance_data,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn has_importing_instance_data(this: *const Self) -> bool {
        !(*this).protected_importing_instance_data.load().base.is_null()
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn clear_importing_instance_data(this: *mut Self) {
        TaggedMember::<WasmTrustedInstanceData, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).protected_importing_instance_data,
            &raw mut (*this).base.base,
            <Tagged<WasmTrustedInstanceData>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged<NativeContext> { (*this).native_context.load() }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        <TaggedMember<NativeContext>>::store(&raw mut (*this).native_context, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> TaggedUnion<Union<JSReceiver, Undefined>> { (*this).callable.load_2() }

    #[inline]
    pub unsafe fn set_callable(
        this: *mut Self,
        value: TaggedUnion<Union<JSReceiver, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<JSReceiver, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).callable,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_wrapper_budget(this: *mut Self, value: Tagged<Cell>, mode: WriteBarrierMode) {
        <TaggedMember<Cell>>::store(&raw mut (*this).wrapper_budget, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        UnalignedValueMember::<usize, 8>::value(&raw const (*this).sig) as *const CanonicalSig
    }

    #[inline]
    pub unsafe fn set_sig(this: *mut Self, value: *const CanonicalSig) {
        UnalignedValueMember::<usize, 8>::set_value(&raw mut (*this).sig, value as usize);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> u32 { (*this).bit_field }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: u32) { (*this).bit_field = value; }

    #[inline]
    pub unsafe fn suspend(this: *const Self) -> Suspend { <BitField<Suspend, 0, 1>>::decode(Self::bit_field(this)) }

    #[inline]
    pub unsafe fn set_suspend(this: *mut Self, value: Suspend) {
        Self::set_bit_field(this, <BitField<Suspend, 0, 1>>::update_0(Self::bit_field(this), value));
    }
}

impl WasmInternalFunction {
    // WasmInternalFunction

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        isolate: *mut Isolate,
        implicit_arg: TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>,
        function_index: i32,
        call_target: WasmCodePointer,
        sig: *const CanonicalSig,
    ) {
        ExposedTrustedObject::construct(
            this as *mut ExposedTrustedObject,
            AllocationWitness::roots(witness).wasm_internal_function_map(),
        );
        TaggedMember::<Union<WasmTrustedInstanceData, WasmImportData>, TrustedSpaceCompressionScheme>::construct_with_witness::<TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>>(&raw mut (*this).protected_implicit_arg, witness, implicit_arg);
        <TaggedMember<Union<JSFunction, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<JSFunction, Undefined>>,
        >(&raw mut (*this).external, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).function_index, Smi::from_int(function_index));
        (*this).call_target = call_target;
        UnalignedValueMember::<usize, 8>::construct(&raw mut (*this).sig, sig as usize);
        ExposedTrustedObject::init_and_publish(this as *mut ExposedTrustedObject, isolate);
    }

    /// This is the implicit first argument that must be passed along in the
    /// "instance" register when calling the given function. It is either the
    /// target instance data (for wasm functions), or a WasmImportData object (for
    /// non-wasm imports). For imported functions, this value equals the respective
    /// entry in the module's dispatch_table_for_imports.
    /// {implicit_arg} will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self) -> TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>> {
        (*this).protected_implicit_arg.load_2()
    }

    /// Returns the instance data associated with the implicit_arg.
    /// If the implicit_arg is a WasmTrustedInstanceData, it is returned directly.
    /// If it is a WasmImportData, its importing_instance_data is returned.
    #[inline]
    pub unsafe fn instance_data(this: *const Self) -> Tagged<WasmTrustedInstanceData> {
        let arg = <Tagged<TrustedObject>>::from_tagged_union::<Union<WasmTrustedInstanceData, WasmImportData>>(
            Self::implicit_arg(this),
        );
        if is_wasm_trusted_instance_data(arg.base) {
            return trusted_cast::<
                Tagged<TrustedObject>,
                Tagged<WasmTrustedInstanceData>,
                WasmTrustedInstanceData,
                TrustedObject,
            >(arg);
        }
        WasmImportData::importing_instance_data(
            trusted_cast::<Tagged<TrustedObject>, Tagged<WasmImportData>, WasmImportData, TrustedObject>(arg).arrow(),
        )
    }

    #[inline]
    pub unsafe fn external(this: *const Self) -> TaggedUnion<Union<JSFunction, Undefined>> { (*this).external.load_2() }

    #[inline]
    pub unsafe fn set_external(
        this: *mut Self,
        value: TaggedUnion<Union<JSFunction, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<JSFunction, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).external,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// For exported Wasm functions: the function index in the defining module;
    /// {implicit_arg} is the {WasmTrustedInstanceData} of that defining module.
    /// For imported JS functions: the function index in the importing module;
    /// {implicit_arg} is a {WasmImportData} describing that importing module.
    /// For WasmCapiFunctions: -1.
    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 { (*this).function_index.load_smi().value() }

    #[inline]
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        UnalignedValueMember::<usize, 8>::value(&raw const (*this).sig) as *const CanonicalSig
    }

    /// The call target (a permanent `WasmCodePointer` table index).
    #[inline]
    pub unsafe fn call_target(this: *const Self) -> WasmCodePointer { (*this).call_target }
}

impl WasmFuncRef {
    /// WasmFuncRef
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        internal: Tagged<WasmInternalFunction>,
        rtt: Tagged<Map>,
    ) {
        HeapObject::construct_with_witness(this as *mut HeapObject, witness, rtt);
        TrustedPointerMember::<WasmInternalFunction>::construct(&raw mut (*this).trusted_internal, witness, internal);
    }
}

rt::forward!(WasmFuncRef as ConstructWithInternal<Tagged<WasmInternalFunction>, Tagged<Map>>: construct(this: *mut Self, witness: *const AllocationWitness, internal: Tagged<WasmInternalFunction>, rtt: Tagged<Map>) = Self::construct);

impl WasmFuncRef {
    #[inline]
    pub unsafe fn internal(this: *const Self, isolate: IsolateForSandbox) -> Tagged<WasmInternalFunction> {
        TrustedPointerMember::<WasmInternalFunction>::load_2::<3>(&raw const (*this).trusted_internal, isolate)
    }
}

impl WasmFunctionData {
    /// WasmFunctionData
    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged<WasmInternalFunction> { (*this).protected_internal.load() }

    #[inline]
    pub unsafe fn set_internal(this: *mut Self, value: Tagged<WasmInternalFunction>, mode: WriteBarrierMode) {
        TaggedMember::<WasmInternalFunction, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).protected_internal,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn func_ref(this: *const Self) -> Tagged<WasmFuncRef> { (*this).func_ref.load() }

    #[inline]
    pub unsafe fn set_func_ref(this: *mut Self, value: Tagged<WasmFuncRef>, mode: WriteBarrierMode) {
        <TaggedMember<WasmFuncRef>>::store(&raw mut (*this).func_ref, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn js_promise_flags(this: *const Self) -> i32 { (*this).js_promise_flags.load_smi().value() }

    #[inline]
    pub unsafe fn set_js_promise_flags(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            &raw mut (*this).js_promise_flags,
            Smi::from_int(value),
        );
    }
}

impl WasmExportedFunctionData {
    /// WasmExportedFunctionData
    #[inline]
    pub unsafe fn instance_data(this: *const Self) -> Tagged<WasmTrustedInstanceData> {
        (*this).protected_instance_data.load()
    }

    #[inline]
    pub unsafe fn set_instance_data(this: *mut Self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        TaggedMember::<WasmTrustedInstanceData, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).protected_instance_data,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn c_wrapper_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged<Code> {
        CodePointerMember::load_2::<13>(&raw const (*this).c_wrapper_code, isolate)
    }

    #[inline]
    pub unsafe fn set_c_wrapper_code(this: *mut Self, value: Tagged<Code>, mode: WriteBarrierMode) {
        CodePointerMember::store_2::<13>(
            &raw mut (*this).c_wrapper_code,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 { (*this).function_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_function_index(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(&raw mut (*this).function_index, Smi::from_int(value));
    }

    #[inline]
    pub unsafe fn wrapper_budget(this: *const Self) -> Tagged<Cell> { (*this).wrapper_budget.load() }

    #[inline]
    pub unsafe fn set_wrapper_budget(this: *mut Self, value: Tagged<Cell>, mode: WriteBarrierMode) {
        <TaggedMember<Cell>>::store(&raw mut (*this).wrapper_budget, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn packed_args_size(this: *const Self) -> i32 { (*this).packed_args_size.load_smi().value() }

    #[inline]
    pub unsafe fn set_packed_args_size(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            &raw mut (*this).packed_args_size,
            Smi::from_int(value),
        );
    }

    #[inline]
    pub unsafe fn is_promising(this: *const Self) -> bool {
        matches!(
            <BitField<Promise, 1, 1>>::decode(
                WasmFunctionData::js_promise_flags(this as *const WasmFunctionData) as u32
            ),
            Promise::Promise
        )
    }
}

impl WasmCapiFunctionData {
    /// WasmCapiFunctionData
    #[cfg(feature = "wasm_api")]
    #[inline]
    pub unsafe fn embedder_data(this: *const Self) -> Tagged<CppGCManagedBase> { (*this).embedder_data.load() }

    #[inline]
    pub unsafe fn set_embedder_data(this: *mut Self, value: Tagged<CppGCManagedBase>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManagedBase>>::store(
            &raw mut (*this).embedder_data,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl WasmExternalFunction {
    #[inline]
    pub unsafe fn func_ref(this: *const Self) -> Tagged<WasmFuncRef> {
        WasmFunctionData::func_ref(
            SharedFunctionInfo::wasm_function_data(JSFunction::shared(this as *const JSFunction).arrow()).arrow(),
        )
    }
}

impl WasmTypeInfo {
    /// WasmTypeInfo
    #[inline]
    pub unsafe fn canonical_type(this: *const Self) -> u32 { (*this).canonical_type }

    #[inline]
    pub unsafe fn set_canonical_type(this: *mut Self, value: u32) { (*this).canonical_type = value; }

    #[inline]
    pub unsafe fn canonical_element_type(this: *const Self) -> u32 { (*this).canonical_element_type }

    #[inline]
    pub unsafe fn set_canonical_element_type(this: *mut Self, value: u32) { (*this).canonical_element_type = value; }

    #[inline]
    pub unsafe fn supertypes_length(this: *const Self) -> i32 { (*this).supertypes_length.load_smi().value() }

    #[inline]
    pub unsafe fn set_supertypes_length(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).supertypes_length,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn supertypes_with_i(this: *const Self, i: i32) -> TaggedObject {
        (*(Self::supertypes(this) as *const TaggedMember<Object>).offset(i as isize)).load_object()
    }

    #[inline]
    pub unsafe fn set_supertypes(this: *mut Self, i: i32, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(
            (Self::supertypes_mut(this) as *mut TaggedMember<Object>).offset(i as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 { Self::size_for(Self::supertypes_length(this)) }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::from_raw_bit_field(Self::canonical_type(this))
    }

    #[inline]
    pub unsafe fn type_index(this: *const Self) -> CanonicalTypeIndex { Self::type_(this).ref_index() }

    /// Only for WasmArrays.
    #[inline]
    pub unsafe fn element_type(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::from_raw_bit_field(Self::canonical_element_type(this))
    }
}

impl WasmContinuationObject {
    #[inline]
    pub unsafe fn set_stack_obj(this: *mut Self, value: Tagged<WasmStackObject>, mode: WriteBarrierMode) {
        <TaggedMember<WasmStackObject>>::store(&raw mut (*this).stack_obj, this as *mut HeapObject, value, mode);
    }
}

impl WasmTableObject {
    /// WasmTableObject
    #[inline]
    pub unsafe fn entries(this: *const Self) -> Tagged<FixedArray> { (*this).entries.load() }

    #[inline]
    pub unsafe fn set_entries(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).entries, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn current_length(this: *const Self) -> i32 { (*this).current_length.load_smi().value() }

    #[inline]
    pub unsafe fn set_current_length(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).current_length,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn maximum_length(this: *const Self) -> TaggedUnionHeapNumber { (*this).maximum_length.load_3() }

    #[inline]
    pub unsafe fn set_maximum_length(this: *mut Self, value: TaggedUnionHeapNumber, mode: WriteBarrierMode) {
        TaggedMemberHeapNumber::store_heap_object_ptr_2(
            &raw mut (*this).maximum_length,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).raw_type.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).raw_type,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn address_type(this: *const Self) -> AddressType { AddressType::from_raw((*this).address_type) }

    #[inline]
    pub unsafe fn set_address_type(this: *mut Self, value: AddressType) { (*this).address_type = value as u8; }

    #[inline]
    pub unsafe fn trusted_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<WasmTrustedInstanceData> {
        TrustedPointerMember::<WasmTrustedInstanceData>::load::<{ WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            &raw const (*this).trusted_data,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<WasmTrustedInstanceData>::store::<
            Tagged<WasmTrustedInstanceData>,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(&raw mut (*this).trusted_data, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember::<WasmTrustedInstanceData>::is_empty(&raw const (*this).trusted_data)
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember::<WasmTrustedInstanceData>::clear(
            &raw mut (*this).trusted_data,
            &raw mut (*this).base.base.base,
        );
    }

    #[inline]
    pub unsafe fn trusted_dispatch_table(this: *const Self, isolate: IsolateForSandbox) -> Tagged<WasmDispatchTable> {
        TrustedPointerMember::<WasmDispatchTable>::load::<{ WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG }>(
            &raw const (*this).trusted_dispatch_table,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_trusted_dispatch_table(
        this: *mut Self,
        value: Tagged<WasmDispatchTable>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmDispatchTable>::store::<
            Tagged<WasmDispatchTable>,
            { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG },
        >(&raw mut (*this).trusted_dispatch_table, &raw mut (*this).base.base.base, value, mode);
    }
}

impl WasmResumeData {
    /// WasmResumeData
    #[inline]
    pub unsafe fn trusted_suspender(this: *const Self, isolate: IsolateForSandbox) -> Tagged<WasmSuspenderObject> {
        TrustedPointerMember::<WasmSuspenderObject>::load::<{ WASM_SUSPENDER_TRUSTED_POINTER_TAG }>(
            &raw const (*this).trusted_suspender,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_trusted_suspender(this: *mut Self, value: Tagged<WasmSuspenderObject>, mode: WriteBarrierMode) {
        TrustedPointerMember::<WasmSuspenderObject>::store::<
            Tagged<WasmSuspenderObject>,
            { WASM_SUSPENDER_TRUSTED_POINTER_TAG },
        >(&raw mut (*this).trusted_suspender, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn on_resume(this: *const Self) -> i32 { (*this).on_resume.load_smi().value() }

    #[inline]
    pub unsafe fn set_on_resume(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).on_resume,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> Tagged<Self> { (*this).parent.load() }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, value: Tagged<Self>, mode: WriteBarrierMode) {
        TaggedMember::<Self, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).parent,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_parent(this: *const Self) -> bool { !(*this).parent.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_parent(this: *mut Self) {
        TaggedMember::<Self, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).parent,
            &raw mut (*this).base.base.base,
            <Tagged<Self>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn promise(this: *const Self) -> TaggedUnion<Union<JSPromise, Undefined>> { (*this).promise.load_2() }

    #[inline]
    pub unsafe fn set_promise(
        this: *mut Self,
        value: TaggedUnion<Union<JSPromise, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<JSPromise, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).promise,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn resume(this: *const Self) -> TaggedUnion<JSObjectOrUndefined> { (*this).resume.load_2() }

    #[inline]
    pub unsafe fn set_resume(this: *mut Self, value: TaggedUnion<JSObjectOrUndefined>, mode: WriteBarrierMode) {
        <TaggedMember<JSObjectOrUndefined>>::store_heap_object_ptr(
            &raw mut (*this).resume,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_reject(this: *mut Self, value: TaggedUnion<JSObjectOrUndefined>, mode: WriteBarrierMode) {
        <TaggedMember<JSObjectOrUndefined>>::store_heap_object_ptr(
            &raw mut (*this).reject,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl WasmTableObject {
    #[inline]
    pub unsafe fn type_(this: *mut Self, module: *const WasmModule) -> ValueType {
        let type_ = Self::unsafe_type(this);
        sbxcheck!(
            !type_.base.has_index() || (!module.is_null() && WasmModule::has_type(module, type_.ref_index())),
            c"!type.has_index() || (module != nullptr && module->has_type(type.ref_index()))"
        );
        type_
    }

    #[inline]
    pub unsafe fn canonical_type(this: *mut Self, module: *const WasmModule) -> CanonicalValueType {
        let unsafe_ = Self::unsafe_type(this);
        if !unsafe_.base.has_index() {
            return CanonicalValueType { base: unsafe_.base };
        }
        sbxcheck!(
            !module.is_null() && WasmModule::has_type(module, unsafe_.ref_index()),
            c"module != nullptr && module->has_type(unsafe.ref_index())"
        );
        WasmModule::canonical_type(module, unsafe_)
    }

    /// Use this when you don't care whether the type stored on the in-sandbox
    /// object might have been corrupted to contain an invalid type index.
    /// That implies that you can't even canonicalize the type!
    #[inline]
    pub unsafe fn unsafe_type(this: *mut Self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::from_raw_bit_field(Self::raw_type(this) as u32);
        sbxcheck!(type_.base.is_valid() && type_.base.is_ref(), c"type.is_valid() && type.is_ref()");
        type_
    }

    #[inline]
    pub unsafe fn is_in_bounds(this: *mut Self, entry_index: u32) -> bool {
        entry_index < Self::current_length(this) as u32
    }

    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { matches!(Self::address_type(this), AddressType::I64) }

    /// Get the declared maximum as uint64_t or nullopt if no maximum was declared.
    #[inline]
    pub unsafe fn maximum_length_u64(this: *const Self) -> optional<usize> {
        let max = Self::maximum_length(this).base;
        if is_undefined_object(max) {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        if Self::is_table64(this) {
            return optional::from_v(BigInt::as_uint64(
                cast::<TaggedUnionHeapNumber, Tagged<BigInt>, BigInt, Union4<Smi, HeapNumber, BigInt, Undefined>>(
                    Self::maximum_length(this),
                )
                .arrow(),
                std::ptr::null_mut::<bool>(),
            ));
        }
        let value = Object::number_value_object(max);
        optional::<usize>::from_v_f64(value)
    }
}

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn has_maximum_pages(this: *mut Self) -> bool { Self::maximum_pages(this) >= 0 }

    #[inline]
    pub unsafe fn is_memory64(this: *const Self) -> bool { matches!(Self::address_type(this), AddressType::I64) }
}

impl WasmObject {
    /// Returns boxed value of the object's field/element with given type and
    /// offset.
    #[inline]
    pub unsafe fn read_value_at(
        isolate: *mut Isolate,
        obj: DirectHandle<HeapObject>,
        type_: CanonicalValueType,
        offset: u32,
    ) -> DirectHandle<Object> {
        let field_address = HeapObject::get_field_address(obj.arrow().arrow_heap_object().arrow(), offset as i32);
        match type_.base.kind() {
            ValueKind::I8 => {
                let value = *memory::<i8>(field_address);
                DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(value as i32),
                    isolate,
                ))
            }
            ValueKind::I16 => {
                let value = *memory::<i16>(field_address);
                DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(value as i32),
                    isolate,
                ))
            }
            ValueKind::I32 => {
                let value = *memory::<i32>(field_address);
                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    value,
                ))
            }
            ValueKind::I64 => {
                let value = read_unaligned_value::<isize>(field_address);
                DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<Isolate, Factory>(
                    isolate,
                    value,
                    AllocationType::Young,
                ))
            }
            ValueKind::F16 => {
                let value = *memory::<u16>(field_address);
                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    fp16_ieee_to_fp32_value(value) as f64,
                ))
            }
            ValueKind::F32 => {
                let value = *memory::<f32>(field_address);
                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    value as f64,
                ))
            }
            ValueKind::F64 => {
                let value = read_unaligned_value::<f64>(field_address);
                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    value,
                ))
            }
            ValueKind::S128 => {
                // TODO(v8:11804): implement
                unreachable!()
            }
            ValueKind::Ref | ValueKind::RefNull => {
                let slot = CompressedObjectSlot::new(field_address);
                direct_handle_tagged::<TaggedObject, Object>(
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
        Map::set_wasm_byte1(map.arrow(), ((instance_size >> OBJECT_ALIGNMENT_BITS) & 0xff) as u8);
        Map::set_wasm_byte2(map.arrow(), instance_size.wrapping_shr((8 + OBJECT_ALIGNMENT_BITS) as u32) as u8);
    }

    #[inline]
    pub unsafe fn decode_instance_size_from_map(map: Tagged<Map>) -> i32 {
        (Map::wasm_byte2(map.arrow()) as i32).wrapping_shl((8 + OBJECT_ALIGNMENT_BITS) as u32)
            | ((Map::wasm_byte1(map.arrow()) as i32) << OBJECT_ALIGNMENT_BITS)
    }

    #[inline]
    pub unsafe fn gc_safe_size(map: Tagged<Map>) -> i32 { Self::decode_instance_size_from_map(map) }

    /// Returns the address of the field at given offset.
    #[inline]
    pub unsafe fn raw_field_address(this: *mut Self, raw_offset: i32) -> usize {
        let offset = Self::HEADER_SIZE.wrapping_add(raw_offset);
        field_addr!(<Tagged<Self>>::from_ptr(this), offset as usize)
    }

    /// Returns the ObjectSlot for tagged value at given offset.
    /// TODO(jkummerow): Stop shadowing {HeapObject::raw_field} maybe?
    #[inline]
    pub unsafe fn raw_field(this: *mut Self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::raw_field_address(this, raw_offset))
    }

    #[inline]
    pub unsafe fn described_rtt(this: *const Self) -> Tagged<Map> {
        let value = <TaggedField<Map, 8>>::load::<Tagged<Map>, 8>(<Tagged<Self>>::from_ptr(this).base, 0);
        value
    }

    #[inline]
    pub unsafe fn set_described_rtt(this: *mut Self, value: Tagged<Map>, mode: WriteBarrierMode) {
        <TaggedField<Map, 8>>::store::<8>(<Tagged<Self>>::from_ptr(this).base, value);
        WriteBarrier::for_value::<Map>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            HeapObject::raw_maybe_weak_field(
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base).arrow(),
                Self::HEADER_SIZE,
            ),
            value,
            mode,
        );
    }
}

impl WasmCustomMap {
    /// Returns the address of the field at given offset.
    #[inline]
    pub unsafe fn raw_field_address(this: *mut Self, raw_offset: i32) -> usize {
        let offset = Self::HEADER_SIZE.wrapping_add(raw_offset);
        field_addr!(<Tagged<Self>>::from_ptr(this), offset as usize)
    }

    /// Returns the ObjectSlot for tagged value at given offset.
    /// TODO(jkummerow): Stop shadowing {HeapObject::raw_field} maybe?
    #[inline]
    pub unsafe fn raw_field(this: *mut Self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::raw_field_address(this, raw_offset))
    }

    #[inline]
    pub unsafe fn js_wrapper(this: *const Self) -> TaggedUnion<Union<WasmCustomMapWrapper, Null>> {
        (*this).js_wrapper.load_2()
    }

    #[inline]
    pub unsafe fn set_js_wrapper(
        this: *mut Self,
        wrapper: TaggedUnion<Union<WasmCustomMapWrapper, Null>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<WasmCustomMapWrapper, Null>>>::store_heap_object_ptr(
            &raw mut (*this).js_wrapper,
            &raw mut (*this).base.base,
            wrapper,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context_for_wrapper(this: *const Self) -> Tagged<NativeContext> {
        (*this).native_context_for_wrapper.load()
    }

    #[inline]
    pub unsafe fn set_native_context_for_wrapper(
        this: *mut Self,
        context: Tagged<NativeContext>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<NativeContext>>::store(
            &raw mut (*this).native_context_for_wrapper,
            &raw mut (*this).base.base,
            context,
            mode,
        );
    }
}

impl WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn wrapped(this: *const Self) -> Tagged<WasmCustomMap> { (*this).wrapped.load() }

    #[inline]
    pub unsafe fn set_wrapped(this: *mut Self, custom_map: Tagged<WasmCustomMap>, mode: WriteBarrierMode) {
        <TaggedMember<WasmCustomMap>>::store(
            &raw mut (*this).wrapped,
            &raw mut (*this).base.base.base,
            custom_map,
            mode,
        );
    }
}

impl WasmArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length = value; }

    #[inline]
    pub unsafe fn gc_safe_element_type(map: Tagged<Map>) -> CanonicalValueType {
        let raw =
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(Map::constructor_or_back_pointer(map.arrow()));
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = unchecked_cast_heap_object::<Tagged<WasmTypeInfo>>(raw);
        WasmTypeInfo::element_type(type_info.arrow())
    }

    #[inline]
    pub unsafe fn header_size_with_map(map: Tagged<Map>) -> i32 {
        Self::header_size_with_is_shared(SharedFlag::new(HeapLayout::in_writable_shared_space(map.base)))
    }

    #[inline]
    pub unsafe fn header_size(this: *const Self) -> i32 {
        Self::header_size_with_is_shared(SharedFlag::new(HeapLayout::in_writable_shared_space(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
        )))
    }

    #[inline]
    pub unsafe fn size_for(map: Tagged<Map>, length: i32) -> i32 {
        let element_size = Self::decode_element_size_from_map(map);
        Self::header_size_with_map(map)
            .wrapping_add(round_up_x_i32(element_size.wrapping_mul(length), TAGGED_SIZE as isize))
    }

    #[inline]
    pub unsafe fn size_for_i32(element_size: i32, length: i32, is_shared: SharedFlag) -> i32 {
        Self::header_size_with_is_shared(is_shared)
            .wrapping_add(round_up_x_i32(element_size.wrapping_mul(length), TAGGED_SIZE as isize))
    }

    /// Returns the offset/Address of the element at {index}.
    #[inline]
    pub unsafe fn element_offset(this: *mut Self, index: u32) -> u32 {
        let element_size = Self::decode_element_size_from_map(HeapObject::map(&raw const (*this).base.base.base));
        (Self::header_size(this) as u32).wrapping_add(index.wrapping_mul(element_size as u32))
    }

    #[inline]
    pub unsafe fn element_address(this: *mut Self, index: u32) -> usize {
        HeapObject::ptr(&raw const (*this).base.base.base)
            .wrapping_add(Self::element_offset(this, index) as usize)
            .wrapping_sub(HEAP_OBJECT_TAG as usize)
    }

    /// Get the {ObjectSlot} corresponding to the element at {index}. Requires that
    /// this is a reference array.
    #[inline]
    pub unsafe fn element_slot(this: *mut Self, index: u32) -> CompressedObjectSlot {
        HeapObject::raw_field(
            &raw const (*this).base.base.base,
            Self::header_size(this).wrapping_add(TAGGED_SIZE.wrapping_mul(index as i32)),
        )
    }

    /// Returns boxed value of the array's element.
    #[inline]
    pub unsafe fn get_element_isolate(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Object> {
        if index >= Self::length(array.arrow().arrow().arrow()) {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        );
        WasmObject::read_value_at(
            isolate,
            DirectHandle::<HeapObject>::from_direct_handle_wasm_array(array),
            element_type,
            Self::element_offset(array.arrow().arrow().arrow(), index),
        )
    }

    #[inline]
    pub unsafe fn encode_element_size_in_map(element_size: i32, map: Tagged<Map>) {
        Map::set_wasm_byte1(map.arrow(), element_size as u8);
    }

    #[inline]
    pub unsafe fn decode_element_size_from_map(map: Tagged<Map>) -> i32 { Map::wasm_byte1(map.arrow()) as i32 }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn stack(this: *const Self) -> *mut StackMemory {
        UnalignedValueMember::<usize, 8>::value(&raw const (*this).stack) as *mut StackMemory
    }

    #[inline]
    pub unsafe fn set_stack(this: *mut Self, value: *mut StackMemory) {
        UnalignedValueMember::<usize, 8>::set_value(&raw mut (*this).stack, value as usize);
    }
}

impl WasmStackObject {
    #[inline]
    pub unsafe fn init_stack(this: *mut Self, isolate: IsolateForSandbox, initial_value: *const StackMemory) {
        let the_value = initial_value as *const InitStackC2440 as usize;
        HeapObject::init_external_pointer_field::<{ WASM_STACK_MEMORY_TAG }>(
            this as *mut HeapObject,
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
    pub unsafe fn tag(this: *const Self) -> TaggedHeapObject { (*this).tag.load_heap_object() }

    #[inline]
    pub unsafe fn set_tag(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        <TaggedMember<HeapObject>>::store_heap_object(
            &raw mut (*this).tag,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn canonical_type_index(this: *const Self) -> i32 { (*this).canonical_type_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_canonical_type_index(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).canonical_type_index,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged<WasmTrustedInstanceData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<WasmTrustedInstanceData>::store::<
            Tagged<WasmTrustedInstanceData>,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(&raw mut (*this).trusted_data, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember::<WasmTrustedInstanceData>::clear(
            &raw mut (*this).trusted_data,
            &raw mut (*this).base.base.base,
        );
    }
}

impl WasmExceptionTag {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, index: i32) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).wasm_exception_tag_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).index, Smi::from_int(index));
    }
}

rt::forward!(WasmExceptionTag as ConstructWithIndex<i32>: construct(this: *mut Self, witness: *const AllocationWitness, index: i32) = Self::construct);

impl WasmSuspendingObject {
    #[inline]
    pub unsafe fn callable(this: *const Self) -> Tagged<JSReceiver> { (*this).callable.load() }

    #[inline]
    pub unsafe fn set_callable(this: *mut Self, value: Tagged<JSReceiver>, mode: WriteBarrierMode) {
        <TaggedMember<JSReceiver>>::store(&raw mut (*this).callable, &raw mut (*this).base.base.base, value, mode);
    }
}

impl WasmFastApiCallData {
    #[inline]
    pub unsafe fn set_signature(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        <TaggedMember<HeapObject>>::store_heap_object(&raw mut (*this).signature, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn set_callback_data(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).callback_data, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn set_cached_map(this: *mut Self, value: TaggedUnionMapWeak, mode: WriteBarrierMode) {
        <TaggedMember<Union<Null, Weak<Map>>>>::store_heap_object_ptr_3(
            &raw mut (*this).cached_map,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

/// Utilities for handling "uses" lists. We reserve one slot for the
/// used length, then store pairs of (instance, table_index).
pub const RESERVED_SLOT_OFFSET: i32 = 1;

pub unsafe fn set_used_length(uses: Tagged<ProtectedWeakFixedArray>, length: i32) {
    // {set} includes a DCHECK for sufficient capacity.
    TaggedArrayBaseProtectedWeakFixedArray::set(
        uses.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
        0,
        Smi::from_int(length),
    );
}

pub unsafe fn get_used_length(uses: Tagged<ProtectedWeakFixedArray>) -> i32 {
    if *SafeHeapObjectSize::value_move(
        &mut TrustedFixedArrayBase::ulength(uses.arrow() as *const TrustedFixedArrayBase),
    ) == 0
    {
        return 0;
    }
    cast::<TaggedUnionTrustedObject, TaggedSmi, Smi, Union3<Smi, TrustedObject, Weak<TrustedObject>>>(
        TaggedArrayBaseProtectedWeakFixedArray::get(uses.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray, 0),
    )
    .value()
}

pub unsafe fn set_entry(
    uses: Tagged<ProtectedWeakFixedArray>,
    slot_index: i32,
    user: Tagged<WasmTrustedInstanceData>,
    table_index: i32,
) {
    TaggedArrayBaseProtectedWeakFixedArray::set_value(
        uses.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
        slot_index as u32,
        TaggedUnionTrustedObject::from_tagged_weak::<WasmTrustedInstanceData>(make_weak::<WasmTrustedInstanceData>(
            user,
        )),
        DEFAULT_MODE,
    );
    TaggedArrayBaseProtectedWeakFixedArray::set(
        uses.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
        slot_index.wrapping_add(1) as u32,
        Smi::from_int(table_index),
    );
}

/// These are two separate functions because GCMole produces bogus warnings
/// when we return a std::pair<A, B> and call it as `auto [a, b] = ...`.
pub unsafe fn get_instance(uses: Tagged<ProtectedWeakFixedArray>, slot_index: i32) -> Tagged<WasmTrustedInstanceData> {
    trusted_cast::<TaggedHeapObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, HeapObject>(
        TaggedArrayBaseProtectedWeakFixedArray::get(
            uses.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
            slot_index as u32,
        )
        .base
        .get_heap_object_assume_weak_weak(),
    )
}

pub unsafe fn get_table_index(uses: Tagged<ProtectedWeakFixedArray>, slot_index: i32) -> i32 {
    cast::<TaggedUnionTrustedObject, TaggedSmi, Smi, Union3<Smi, TrustedObject, Weak<TrustedObject>>>(
        TaggedArrayBaseProtectedWeakFixedArray::get(
            uses.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
            slot_index.wrapping_add(1) as u32,
        ),
    )
    .value()
}

pub unsafe fn copy_entry(
    dst: Tagged<ProtectedWeakFixedArray>,
    dst_index: i32,
    src: Tagged<ProtectedWeakFixedArray>,
    src_index: i32,
) {
    // There shouldn't be a reason to copy cleared entries.
    TaggedArrayBaseProtectedWeakFixedArray::set_value(
        dst.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
        dst_index as u32,
        TaggedArrayBaseProtectedWeakFixedArray::get(
            src.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
            src_index as u32,
        ),
        DEFAULT_MODE,
    );
    TaggedArrayBaseProtectedWeakFixedArray::set_value(
        dst.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
        dst_index.wrapping_add(1) as u32,
        TaggedArrayBaseProtectedWeakFixedArray::get(
            src.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
            src_index.wrapping_add(1) as u32,
        ),
        DEFAULT_MODE,
    );
}

/// Allocates a Wasm JS wrapper object using `maybe_map` (e.g. a derived map
/// when constructed via `new` in JS), or falls back to `default_constructor`'s
/// initial map for internal allocations.
pub unsafe fn new_wasm_js_object(
    isolate: *mut Isolate,
    maybe_map: MaybeDirectHandle<Map>,
    default_constructor: DirectHandle<JSFunction>,
    allocation: AllocationType,
) -> DirectHandle<JSObject> {
    let mut map = DirectHandle::<Map>::new();
    if !maybe_map.to_handle(&raw mut map) {
        map = direct_handle_tagged::<Tagged<Map>, Map>(
            JSFunction::initial_map(default_constructor.arrow().arrow().arrow()),
            isolate,
        );
    }
    DirectHandle::from_handle(Factory::new_js_object_from_map(
        Isolate::factory(isolate),
        map,
        allocation,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

impl WasmModuleObject {
    pub unsafe fn make(
        isolate: *mut Isolate,
        script: DirectHandle<Script>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let module_object = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(new_wasm_js_object(
            isolate,
            maybe_map,
            DirectHandle::<JSFunction>::from_handle(Isolate::wasm_module_constructor(isolate)),
            AllocationType::Young,
        ));
        Self::set_managed_native_module(
            module_object.arrow().arrow().arrow(),
            cast::<TaggedObject, Tagged<CppGCManaged<NativeModule>>, CppGCManaged<NativeModule>, Object>(
                Script::wasm_managed_native_module(script.arrow().arrow().arrow()),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_script(module_object.arrow().arrow().arrow(), script.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module_object
    }

    /// Extract a portion of the wire bytes as UTF-8 string, optionally
    /// internalized. (Prefer to internalize early if the string will be used for a
    /// property lookup anyway.)
    pub unsafe fn extract_utf8_string_from_module_bytes(
        isolate: *mut Isolate,
        wire_bytes: ConstVector<u8>,
        ref_: WireBytesRef,
        internalize: InternalizeString,
        shared: SharedFlag,
    ) -> DirectHandle<String> {
        let name_vec = wire_bytes.sub_vector(ref_.offset() as usize, ref_.end_offset() as usize);
        // UTF8 validation happens at decode time.
        let factory = Isolate::factory(isolate);
        DirectHandle::from_handle(if !matches!(internalize, InternalizeString::NoInternalize) {
            Factory::internalize_utf8_string(
                factory,
                string_view::with_s(name_vec.begin() as *const i8, name_vec.size()),
            )
        } else {
            Factory::new_string_from_utf8_u8_unicode_config(
                factory,
                name_vec,
                UnicodeConfig::with_source_shared_and_variant(Utf8Variant::LossyUtf8, SharedFlag::new(false), shared),
                AllocationType::Young,
            )
            .to_handle_checked()
        })
    }

    /// Get the module name, if set. Returns an empty handle otherwise.
    pub unsafe fn get_module_name_or_null(
        isolate: *mut Isolate,
        module_object: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = Self::native_module(module_object.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        if !(*module).name.is_set() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(Self::extract_utf8_string_from_module_bytes(
            isolate,
            NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module)),
            (*module).name,
            InternalizeString::NoInternalize,
            SharedFlag::new(false),
        ))
    }

    /// Get the function name of the function identified by the given index.
    /// Returns a null handle if the function is unnamed or the name is not a valid
    /// UTF-8 string.
    pub unsafe fn get_function_name_or_null(
        isolate: *mut Isolate,
        module_object: DirectHandle<Self>,
        func_index: u32,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = Self::native_module(module_object.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let name = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
                &raw mut native_module,
            ))),
            func_index,
        );
        if !name.is_set() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(Self::extract_utf8_string_from_module_bytes(
            isolate,
            NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module)),
            name,
            InternalizeString::NoInternalize,
            SharedFlag::new(false),
        ))
    }

    /// Get the raw bytes of the function name of the function identified by the
    /// given index.
    /// Meant to be used for debugging or frame printing.
    /// Does not allocate, hence gc-safe.
    pub unsafe fn get_raw_function_name(this: *mut Self, func_index: i32) -> ConstVector<u8> {
        if func_index == ANONYMOUS_FUNC_INDEX {
            return ConstVector::with_data(std::ptr::null::<u8>(), 0);
        }
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_mod = Self::native_module(this));
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_mod));
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
            &raw mut native_mod,
        )));
        let name_ref = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            wire_bytes,
            func_index as u32,
        );
        let name = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, name_ref);
        ConstVector::cast::<i8>(name)
    }
}

pub unsafe fn update_dispatch_table_multiple(
    isolate: *mut Isolate,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    start_index: i32,
    count: i32,
    internal: DirectHandle<WasmInternalFunction>,
) {
    let func_index = WasmInternalFunction::function_index(internal.arrow().arrow().arrow());
    if func_index >= 0 {
        let target_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
            WasmInternalFunction::instance_data(internal.arrow().arrow().arrow()),
            isolate,
        );
        let module = WasmTrustedInstanceData::module(target_instance_data.arrow().arrow().arrow());
        let _cmp = cmp_lt_impl_lhs_usize(
            func_index as u32,
            vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*module).functions),
        );
        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(module->functions.size())>>(module->functions.size())");
        let wasm_function = vector::<WasmFunction, allocator<WasmFunction>>::data(&raw const (*module).functions)
            .offset(func_index as isize);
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
        let capi_function = DirectHandle::<WasmCapiFunction>::with_object(
            cast::<
                TaggedUnion<Union<JSFunction, Undefined>>,
                Tagged<WasmCapiFunction>,
                WasmCapiFunction,
                Union<JSFunction, Undefined>,
            >(WasmInternalFunction::external(internal.arrow().arrow().arrow())),
            isolate,
        );
        for i in 0..count {
            WasmTableObject::update_dispatch_table(isolate, dispatch_table, start_index.wrapping_add(i), capi_function);
        }
    }
}

impl WasmTableObject {
    pub unsafe fn make(
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        type_: ValueType,
        canonical_type: CanonicalValueType,
        initial: u32,
        has_maximum: bool,
        maximum: usize,
        initial_value: DirectHandle<Object>,
        address_type: AddressType,
        out_dispatch_table: *mut DirectHandle<WasmDispatchTable>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        check!(type_.base.is_ref(), c"type.is_ref()");
        let entries = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            initial,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..initial {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                entries.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                initial_value.deref_object(),
                DEFAULT_MODE,
            );
        }
        let is_function_table = canonical_type.is_function_type();
        let dispatch_table: DirectHandle<WasmDispatchTable> = if is_function_table {
            Factory::new_wasm_dispatch_table(Isolate::factory(isolate), initial as i32, canonical_type)
        } else {
            DirectHandle::<WasmDispatchTable>::from_handle(Factory::empty_wasm_dispatch_table(Isolate::factory(
                isolate,
            )))
        };
        if is_function_table
            && initial > 0
            && !is_wasm_null(initial_value.deref_object())
            && is_wasm_func_ref(initial_value.deref_object())
        {
            let internal = DirectHandle::<WasmInternalFunction>::with_object(
                WasmFuncRef::internal(
                    cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(initial_value.deref_object())
                        .arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
                isolate,
            );
            // The entries array was filled with *initial_value above, so this loop
            // only has to do the dispatch-table half.
            update_dispatch_table_multiple(isolate, dispatch_table, 0, initial as i32, internal);
        }
        let mut max = DirectHandleSmi::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        if has_maximum {
            if matches!(address_type, AddressType::I32) {
                max = DirectHandleSmi::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    maximum as f64,
                ));
            } else {
                max = DirectHandleSmi::from_handle_bigint(BigInt::from_uint64::<Isolate, Factory>(
                    isolate,
                    maximum,
                    AllocationType::Young,
                ));
            }
        }
        let table_ctor = DirectHandle::<JSFunction>::with_object(
            Context::wasm_table_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let table_obj = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(new_wasm_js_object(
            isolate,
            maybe_map,
            table_ctor,
            AllocationType::Young,
        ));
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                table_obj.arrow().arrow().arrow(),
                trusted_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(table_obj.arrow().arrow().arrow());
        }
        Self::set_entries(table_obj.arrow().arrow().arrow(), entries.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_current_length(table_obj.arrow().arrow().arrow(), initial as i32);
        Self::set_maximum_length(
            table_obj.arrow().arrow().arrow(),
            TaggedUnionHeapNumber::from_tagged_union::<Union4<Smi, Undefined, HeapNumber, BigInt>>(max.deref_2()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_raw_type(table_obj.arrow().arrow().arrow(), type_.base.raw_bit_field() as i32);
        Self::set_address_type(table_obj.arrow().arrow().arrow(), address_type);
        Self::set_padding_for_address_type_0(table_obj.arrow().arrow().arrow(), 0);
        Self::set_padding_for_address_type_1(table_obj.arrow().arrow().arrow(), 0);
        Self::set_trusted_dispatch_table(
            table_obj.arrow().arrow().arrow(),
            dispatch_table.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !out_dispatch_table.is_null() {
            *out_dispatch_table = dispatch_table;
        }
        table_obj
    }

    pub unsafe fn grow(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        mut dispatch_table: DirectHandle<WasmDispatchTable>,
        count: u32,
        init_value: DirectHandle<Object>,
    ) -> i32 {
        let old_size = Self::current_length(table.arrow().arrow().arrow()) as u32;
        if count == 0 {
            // Degenerate case: nothing to do.
            return old_size as i32;
        }
        // Check if growing by {count} is valid.
        const { assert!(V8_MAX_WASM_TABLE_SIZE <= MAX_UINT32 as usize) };
        let mut static_max_size = max_table_size() as usize;
        let max_size = *min::<usize>(
            &raw const static_max_size,
            &optional::<usize>::value_or_move(
                &mut Self::maximum_length_u64(table.arrow().arrow().arrow()),
                &raw mut static_max_size,
            ),
        ) as u32;
        sbxcheck_le!(old_size, max_size, c"old_size <= max_size");
        if count > max_size.wrapping_sub(old_size) {
            return -1;
        }
        let new_size = old_size.wrapping_add(count);
        // Even with 2x over-allocation, there should not be an integer overflow.
        const { assert!(V8_MAX_WASM_TABLE_SIZE <= (MAX_INT / 2) as usize) };
        let old_capacity = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::entries(table.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        if new_size > old_capacity {
            let mut grow = new_size.wrapping_sub(old_capacity);
            // Grow at least by the old capacity, to implement exponential growing.
            grow = grow.max(old_capacity);
            // Never grow larger than the max size.
            grow = grow.min(max_size.wrapping_sub(old_capacity));
            let new_store = Factory::copy_fixed_array_and_grow(
                Isolate::factory(isolate),
                direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(
                    Self::entries(table.arrow().arrow().arrow()),
                    isolate,
                ),
                grow,
                AllocationType::Young,
            );
            Self::set_entries(table.arrow().arrow().arrow(), new_store.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        let has_dispatch_table = !dispatch_table
            .is_identical_to::<WasmDispatchTable>(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate)));
        if has_dispatch_table {
            let _cmp =
                cmp_eq_impl_i32_lhs::<u32>(old_size, WasmDispatchTable::length(dispatch_table.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"old_size == dispatch_table->length()");
            dispatch_table = WasmDispatchTable::grow(isolate, dispatch_table, new_size);
            Self::set_trusted_dispatch_table(
                table.arrow().arrow().arrow(),
                dispatch_table.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Only update the current length after all allocations of sub-objects
        // (in particular: the new dispatch table) are done, so that heap verification
        // can assert that the dispatch table's length matches the table's length.
        Self::set_current_length(table.arrow().arrow().arrow(), new_size as i32);
        for entry in old_size..new_size {
            Self::set(isolate, table, dispatch_table, entry, init_value);
        }
        old_size as i32
    }

    /// Thin wrapper around {JsToWasmObject}.
    pub unsafe fn js_to_wasm_element(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        entry: DirectHandle<Object>,
        error_message: *mut *const i8,
    ) -> MaybeDirectHandle<Object> {
        let module: *const WasmModule = if !Self::has_trusted_data(table.arrow().arrow().arrow()) {
            std::ptr::null::<WasmModule>()
        } else {
            WasmTrustedInstanceData::module(
                Self::trusted_data(table.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)).arrow(),
            )
        };
        js_to_wasm_object_wasm_module(
            isolate,
            module,
            entry,
            Self::type_(table.arrow().arrow().arrow(), module),
            error_message,
        )
    }

    /// {entry} is either {WasmNull} or a {WasmFuncRef}.
    pub unsafe fn set_function_table_entry(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        entry: DirectHandle<Object>,
    ) {
        if is_wasm_null(entry.deref_object()) {
            WasmDispatchTable::clear(
                dispatch_table.arrow().arrow().arrow(),
                entry_index,
                NewOrExistingEntry::ExistingEntry,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                Self::entries(table.arrow().arrow().arrow()).arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                entry_index as u32,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base),
                DEFAULT_MODE,
            );
            return;
        }
        let internal = DirectHandle::<WasmInternalFunction>::with_object(
            WasmFuncRef::internal(
                checked_cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object, (), (), (), (), (), (), false>(
                    entry.deref_object(),
                )
                .arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ),
            isolate,
        );
        update_dispatch_table_multiple(isolate, dispatch_table, entry_index, 1, internal);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            Self::entries(table.arrow().arrow().arrow()).arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index as u32,
            entry.deref_object(),
            DEFAULT_MODE,
        );
    }

    /// Note: This needs to be handlified because it can call {new_wasm_import_data}.
    pub unsafe fn set(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        index: u32,
        entry: DirectHandle<Object>,
    ) {
        // Callers need to perform bounds checks, type check, and error handling.
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let has_dispatch_table = !dispatch_table
            .is_identical_to::<WasmDispatchTable>(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate)));
        if has_dispatch_table {
            Self::set_function_table_entry(isolate, table, dispatch_table, entry_index, entry);
        } else {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                Self::entries(table.arrow().arrow().arrow()).arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                entry_index as u32,
                entry.deref_object(),
                DEFAULT_MODE,
            );
        }
    }

    pub unsafe fn get(isolate: *mut Isolate, table: DirectHandle<Self>, index: u32) -> DirectHandle<Object> {
        let entries = DirectHandle::<FixedArray>::with_object(Self::entries(table.arrow().arrow().arrow()), isolate);
        // Callers need to perform bounds checks and error handling.
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let entry = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                entries.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                entry_index as u32,
            ),
            isolate,
        );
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
        let tuple = cast::<DirectHandle<Object>, DirectHandle<Tuple2>, Tuple2, Object>(entry);
        let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
            WasmInstanceObject::trusted_data(
                checked_cast::<
                    TaggedObject,
                    Tagged<WasmInstanceObject>,
                    WasmInstanceObject,
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    false,
                >(Tuple2::value1(tuple.arrow().arrow().arrow()))
                .arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ),
            isolate,
        );
        let function_index = checked_cast::<TaggedObject, TaggedSmi, Smi, Object, (), (), (), (), (), (), false>(
            Tuple2::value2(tuple.arrow().arrow().arrow()),
        )
        .value();
        // Create a WasmInternalFunction and WasmFuncRef for the function if it does
        // not exist yet, and store it in the table.
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            isolate,
            trusted_instance_data,
            function_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            entries.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index as u32,
            TaggedObject::from_tagged_impl(func_ref.deref().base.base),
            DEFAULT_MODE,
        );
        DirectHandle::<Object>::from_direct_handle_wasm_func_ref(func_ref)
    }

    pub unsafe fn fill(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        start: u32,
        entry: DirectHandle<Object>,
        count: u32,
    ) {
        // Bounds checks must be done by the caller.
        for i in 0..count {
            Self::set(isolate, table, dispatch_table, start.wrapping_add(i), entry);
        }
    }
}

/// This should be checked on all code paths that write into WasmDispatchTables.
pub unsafe fn function_sig_matches_table(sig_id: CanonicalTypeIndex, table_type: CanonicalValueType) -> bool {
    // This code will need updating.
    // When in-sandbox data is corrupted, we can't trust the statically
    // checked types; to prevent sandbox escapes, we have to verify actual
    // types before installing the dispatch table entry. There are three
    // alternative success conditions:
    // (1) Generic "funcref" tables can hold any function entry.
    if !table_type.base.has_index() {
        return table_type.base.generic_kind() == generic_kind::FUNC;
    }
    // (2) Most function types are expected to be final, so they can be compared
    //     cheaply by canonicalized index equality.
    let canonical_index = table_type.ref_index();
    if sig_id.eq(canonical_index) {
        return true;
    }
    // (3) In the remaining cases, perform the full subtype check.
    TypeCanonicalizer::is_canonical_subtype(WasmEngine::type_canonicalizer(get_wasm_engine()), sig_id, table_type)
}

impl WasmTableObject {
    pub unsafe fn update_dispatch_table_wasm_function(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        func: *const WasmFunction,
        target_instance_data: DirectHandle<WasmTrustedInstanceData>,
    ) {
        // The function in the target instance was imported. Use its imports
        // table to look up the ref.
        // For wasm functions, just pass the target instance data.
        let implicit_arg: DirectHandle<TrustedObject> = if (*func).imported {
            direct_handle_tagged::<Tagged<TrustedObject>, TrustedObject>(
                trusted_cast::<TaggedObject, Tagged<TrustedObject>, TrustedObject, Object>(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            target_instance_data.arrow().arrow().arrow(),
                        )
                        .arrow(),
                        (*func).func_index as i32,
                    ),
                ),
                isolate,
            )
        } else {
            DirectHandle::<TrustedObject>::from_direct_handle_wasm_trusted_instance_data(target_instance_data)
        };
        let target_module = WasmTrustedInstanceData::module(target_instance_data.arrow().arrow().arrow());
        let sig_id = WasmModule::canonical_sig_id(target_module, (*func).sig_index);
        sbxcheck!(
            function_sig_matches_table(sig_id, WasmDispatchTable::table_type(dispatch_table.arrow().arrow().arrow())),
            c"FunctionSigMatchesTable(sig_id, dispatch_table->table_type())"
        );
        rt::object!(
            optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>,
            maybe_wrapper = WasmDispatchTableForImports::maybe_get_wrapper_handle(
                WasmTrustedInstanceData::dispatch_table_for_imports(target_instance_data.arrow().arrow().arrow())
                    .arrow(),
                (*func).func_index as i32
            )
        );
        if optional_2::<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>::to_bool(maybe_wrapper) {
            WasmDispatchTable::set_for_wrapper(
                dispatch_table.arrow().arrow().arrow(),
                entry_index,
                checked_cast_tagged::<
                    TrustedObject,
                    Tagged<WasmImportData>,
                    WasmImportData,
                    CastTraitsWasmImportData,
                    (),
                >(implicit_arg.deref()),
                <shared_ptr<WasmWrapperHandle>>::new_copy(*optional_2::<
                    shared_ptr<WasmWrapperHandle>,
                    OptionalMoveBaseWasmWrapperHandle,
                >::deref_mut(maybe_wrapper)),
                sig_id,
                NewOrExistingEntry::ExistingEntry,
            );
        } else {
            WasmDispatchTable::set_for_non_wrapper(
                dispatch_table.arrow().arrow().arrow(),
                entry_index,
                checked_cast_tagged::<
                    TrustedObject,
                    Tagged<WasmTrustedInstanceData>,
                    WasmTrustedInstanceData,
                    CastTraitsWasmTrustedInstanceData,
                    (),
                >(implicit_arg.deref()),
                WasmTrustedInstanceData::get_call_target(
                    target_instance_data.arrow().arrow().arrow(),
                    (*func).func_index,
                ),
                sig_id,
                NewOrExistingEntry::ExistingEntry,
            );
        }
    }

    pub unsafe fn update_dispatch_table(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        capi_function: DirectHandle<WasmCapiFunction>,
    ) {
        let func_data = DirectHandle::<WasmCapiFunctionData>::with_object(
            SharedFunctionInfo::wasm_capi_function_data(
                JSFunction::shared(capi_function.arrow().arrow().arrow() as *const JSFunction).arrow(),
            ),
            isolate,
        );
        let sig = WasmInternalFunction::sig(
            WasmFunctionData::internal(func_data.arrow().arrow().arrow() as *const WasmFunctionData).arrow(),
        );
        let cache = get_wasm_import_wrapper_cache();
        let kind = ImportCallKind::WasmToCapi;
        let param_count =
            Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            wrapper_handle = <WasmWrapperCache<ImportWrapperCacheKey>>::get_compiled(
                cache as *mut WasmWrapperCache<ImportWrapperCacheKey>,
                isolate,
                ImportWrapperCacheKey::new(kind, sig, param_count, Suspend::NoSuspend)
            )
        );
        let implicit_arg = trusted_cast::<
            TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>,
            Tagged<WasmImportData>,
            WasmImportData,
            Union<WasmTrustedInstanceData, WasmImportData>,
        >(WasmInternalFunction::implicit_arg(
            WasmFunctionData::internal(func_data.arrow().arrow().arrow() as *const WasmFunctionData).arrow(),
        ));
        sbxcheck!(
            function_sig_matches_table(
                CanonicalSig::index(sig),
                WasmDispatchTable::table_type(dispatch_table.arrow().arrow().arrow())
            ),
            c"FunctionSigMatchesTable(sig->index(), dispatch_table->table_type())"
        );
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTable::set_for_wrapper(
            dispatch_table.arrow().arrow().arrow(),
            entry_index,
            implicit_arg,
            <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
            CanonicalSig::index(sig),
            NewOrExistingEntry::ExistingEntry,
        );
    }

    pub unsafe fn set_function_table_placeholder(
        isolate: *mut Isolate,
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
        check!(
            WasmTrustedInstanceData::has_instance_object(trusted_instance_data.arrow().arrow().arrow()),
            c"trusted_instance_data->has_instance_object()"
        );
        let tuple = Factory::new_tuple2(
            Isolate::factory(isolate),
            DirectHandle::<Object>::from_direct_handle_wasm_instance_object(direct_handle_tagged::<
                Tagged<WasmInstanceObject>,
                WasmInstanceObject,
            >(
                WasmTrustedInstanceData::instance_object(trusted_instance_data.arrow().arrow().arrow()),
                isolate,
            )),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(func_index),
                isolate,
            )),
            AllocationType::Old,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            Self::entries(table.arrow().arrow().arrow()).arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index as u32,
            TaggedObject::from_tagged_impl(tuple.deref().base.base),
            DEFAULT_MODE,
        );
    }
}

impl WasmSuspendingObject {
    pub unsafe fn make(
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let suspending_ctor = DirectHandle::<JSFunction>::with_object(
            Context::wasm_suspending_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let suspending_obj = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(new_wasm_js_object(
            isolate,
            maybe_map,
            suspending_ctor,
            AllocationType::Young,
        ));
        Self::set_callable(
            suspending_obj.arrow().arrow().arrow(),
            callable.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        suspending_obj
    }
}

pub unsafe fn set_instance_memory(
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    mut backing_store: shared_ptr<BackingStore>,
    memory_index: u32,
) {
    let _backing_store = rt::guard(&raw mut backing_store);
    let module = WasmTrustedInstanceData::module(trusted_instance_data.arrow());
    let memory =
        vector::<WasmMemory, allocator<WasmMemory>>::index(&raw const (*module).memories, memory_index as usize);
    let use_trap_handler = matches!((*memory).bounds_checks, BoundsCheckStrategy::TrapHandler);
    // ArrayBuffers allocated for Wasm do always have a BackingStore.
    rt::check!(
        !eq_x::<BackingStore>(backing_store, std::ptr::null_mut::<rt::c_void>()),
        v8_fatal,
        c"(backing_store) != nullptr"
    );
    check!(BackingStore::is_wasm_memory(backing_store.arrow()), c"backing_store->is_wasm_memory()");
    // Wasm modules compiled to use the trap handler don't have bounds checks,
    // so they must have a memory that has guard regions.
    // Note: This CHECK can fail when in-sandbox corruption modified a
    // WasmMemoryObject. We currently believe that this would at worst
    // corrupt the contents of other Wasm memories or ArrayBuffers, but having
    // this CHECK in release mode is nice as an additional layer of defense.
    rt::check!(
        !use_trap_handler || *HasGuardRegions::to_bool(&BackingStore::has_guard_regions(backing_store.arrow())),
        v8_fatal,
        c"use_trap_handler implies backing_store->has_guard_regions()"
    );
    // For Wasm memories, use the actual BackingStore's start and length.
    // This allows us to use this method even when {buffer} hasn't been
    // updated yet after a {memory.grow} instruction on another thread.
    let byte_length = BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED);
    let base_address = BackingStore::buffer_start(backing_store.arrow()) as *mut u8;
    // We checked this before, but a malicious worker thread with an in-sandbox
    // corruption primitive could have modified it since then.
    let _cmp = cmp_ge_impl(byte_length, (*memory).min_memory_size);
    rt::check!(_cmp, v8_fatal, c"byte_length >= memory.min_memory_size");
    let p = &raw const (*memory).is_shared;
    let a = BackingStore::is_shared(backing_store.arrow());
    let _cmp = cmp_eq_impl_10::<SharedFlagTag, bool>(*p, a);
    rt::check!(_cmp, v8_fatal, c"memory.is_shared == backing_store->is_shared()");
    // For shared memories, store the address of the atomic byte_length so that
    // JIT bounds checks and memory.size can observe dynamic growth atomically.
    let size_or_address: usize = if *SharedFlag::to_bool(&raw const (*memory).is_shared) {
        BackingStore::byte_length_address(backing_store.arrow()) as usize
    } else {
        byte_length
    };
    WasmTrustedInstanceData::set_raw_memory(trusted_instance_data.arrow(), memory_index, base_address, size_or_address);
}

impl WasmMemoryObject {
    pub unsafe fn make(
        isolate: *mut Isolate,
        maybe_buffer: MaybeDirectHandle<JSArrayBuffer>,
        mut backing_store: shared_ptr<BackingStore>,
        maximum: i32,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let _backing_store = rt::guard(&raw mut backing_store);
        const { assert!(SPEC_MAX_MEMORY32_PAGES <= MAX_INT as usize) };
        const { assert!(SPEC_MAX_MEMORY64_PAGES <= MAX_INT as usize) };
        // Note: On serialization, we set up a `WasmMemoryObject` without AB and
        // without backing store; they are created and linked later.
        let byte_size: usize = if backing_store.to_bool() {
            BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED)
        } else if !maybe_buffer.is_empty() {
            JSArrayBuffer::get_byte_length(maybe_buffer.to_handle_checked().arrow().arrow().arrow())
        } else {
            0
        };
        let managed_backing_store =
            DirectHandle::<CppGCManaged<BackingStore>>::from_handle(CppGCManaged::<BackingStore>::create(
                isolate,
                byte_size,
                <shared_ptr<BackingStore>>::new_copy(backing_store),
                AllocationType::Old,
            ));
        let memory_ctor = DirectHandle::<JSFunction>::with_object(
            Context::wasm_memory_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let memory_object = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(new_wasm_js_object(
            isolate,
            maybe_map,
            memory_ctor,
            AllocationType::Old,
        ));
        Self::set_array_buffer(
            memory_object.arrow().arrow().arrow(),
            <TaggedUnion<Union<JSArrayBuffer, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_managed_backing_store(
            memory_object.arrow().arrow().arrow(),
            managed_backing_store.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_maximum_pages(memory_object.arrow().arrow().arrow(), maximum);
        Self::set_address_type(memory_object.arrow().arrow().arrow(), address_type);
        Self::set_padding_for_flags_0(memory_object.arrow().arrow().arrow(), 0);
        Self::set_padding_for_flags_1(memory_object.arrow().arrow().arrow(), 0);
        Self::set_instances(
            memory_object.arrow().arrow().arrow(),
            <Tagged<WeakArrayList>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).empty_weak_array_list(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut buffer = DirectHandle::<JSArrayBuffer>::new();
        if maybe_buffer.to_handle(&raw mut buffer) {
            Self::set_new_buffer(isolate, memory_object, buffer);
        } else if backing_store.to_bool() && *SharedFlag::to_bool(&BackingStore::is_shared(backing_store.arrow())) {
            // Only Wasm memory can be shared (in contrast to asm.js memory).
            GlobalBackingStoreRegistry::add_shared_wasm_memory_object(
                isolate,
                <shared_ptr<BackingStore>>::new_copy(backing_store),
                memory_object,
            );
        }
        memory_object
    }

    pub unsafe fn make_i32(
        isolate: *mut Isolate,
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
            MaybeDirectHandle::<JSArrayBuffer>::new(),
            <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store),
            maximum,
            address_type,
            maybe_map,
        ))
    }

    pub unsafe fn use_in_instance(
        isolate: *mut Isolate,
        memory: DirectHandle<Self>,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        memory_index_in_instance: u32,
    ) {
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = CppGCManagedPtr::<BackingStore>::as_shared_ptr_move(
                &mut rt::scoped(Self::backing_store(memory.arrow().arrow().arrow())).0
            )
        );
        if *SharedFlag::to_bool(
            &raw const (*vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow())).memories,
                memory_index_in_instance as usize,
            ))
            .is_shared,
        ) {
            // Keep the shared BackingStore alive in trusted space so that
            // WasmTrustedInstanceData's raw pointer to BackingStore::byte_length
            // cannot dangle if in-sandbox references are overwritten.
            // Pass 0 as estimated_size because the WasmMemoryObject's
            // CppGCManaged<BackingStore> already accounts for external memory.
            let managed_backing_store =
                TrustedManaged::<BackingStore>::from(isolate, 0, <shared_ptr<BackingStore>>::new_copy(backing_store));
            TaggedArrayBaseProtectedFixedArray::set_value(
                WasmTrustedInstanceData::shared_memory_backing_stores(trusted_instance_data.arrow().arrow().arrow())
                    .arrow() as *mut TaggedArrayBaseProtectedFixedArray,
                memory_index_in_instance,
                TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<TrustedManaged<BackingStore>>(
                    managed_backing_store.deref(),
                ),
                DEFAULT_MODE,
            );
        } else {
            // Shared memories always grow in place, so only non-shared memories need to
            // track their using instances for updating on grow.
            let mut instances =
                DirectHandle::<WeakArrayList>::with_object(Self::instances(memory.arrow().arrow().arrow()), isolate);
            let weak_instance_object = MaybeObjectDirectHandle::weak_tagged(
                TaggedObject::from_tagged_impl(
                    WasmTrustedInstanceData::instance_object(trusted_instance_data.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            instances = WeakArrayList::append(isolate, instances, weak_instance_object, AllocationType::Young);
            Self::set_instances(
                memory.arrow().arrow().arrow(),
                instances.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        set_instance_memory(
            trusted_instance_data.deref(),
            <shared_ptr<BackingStore>>::new_move(&raw mut backing_store),
            memory_index_in_instance,
        );
    }

    /// Assign a new (grown) buffer to this memory, also updating the shortcut
    /// fields of all instances that use this memory.
    pub unsafe fn set_new_buffer(
        isolate: *mut Isolate,
        memory: DirectHandle<Self>,
        new_buffer: DirectHandle<JSArrayBuffer>,
    ) {
        let is_shared = JSArrayBuffer::is_shared(new_buffer.arrow().arrow().arrow());
        let is_resizable = JSArrayBuffer::is_resizable_by_js(new_buffer.arrow().arrow().arrow());
        if *SharedFlag::to_bool(&raw const is_shared) {
            if *ResizableFlag::to_bool(&raw const is_resizable) {
                // GSABs read the byte length from the backing store. Fix this before
                // doing any allocation, as allocations can trigger GC and GC will fail
                // with a DCHECK if a byte length is still set.
                JSArrayBuffer::set_byte_length(new_buffer.arrow().arrow().arrow(), 0);
            }
            // Per spec, freeze the buffer. This cannot fail.
            JSReceiver::set_integrity_level(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(new_buffer),
                FROZEN,
                ShouldThrow::DontThrow,
            )
            .check();
            // Only Wasm memory can be shared, and it always has a backing store.
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = JSArrayBuffer::get_backing_store(new_buffer.arrow().arrow().arrow())
            );
            GlobalBackingStoreRegistry::add_shared_wasm_memory_object(
                isolate,
                <shared_ptr<BackingStore>>::new_copy(backing_store),
                memory,
            );
        }
        if *ResizableFlag::to_bool(&raw const is_resizable) {
            Self::fix_up_resizable_array_buffer(memory.arrow().arrow().arrow(), new_buffer.deref());
        }
        Self::set_array_buffer(
            memory.arrow().arrow().arrow(),
            <TaggedUnion<Union<JSArrayBuffer, Undefined>>>::from_tagged::<JSArrayBuffer>(new_buffer.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Memorize a link from the JSArrayBuffer to its owning WasmMemoryObject
        // instance.
        let symbol =
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        Object::set_property_isolate(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_array_buffer(new_buffer),
            DirectHandle::<Name>::from_direct_handle_symbol(symbol),
            DirectHandle::<Object>::from_direct_handle_wasm_memory_object(memory),
            StoreOrigin::MaybeKeyed,
            nothing_should_throw(),
        )
        .check();
    }

    /// Updates all WebAssembly instances that use this (non-shared) Memory, after
    /// growing the memory. Shared memories do not need to update instances because
    /// their buffer start and byte_length address never change.
    pub unsafe fn update_instances(this: *mut Self, isolate: *mut Isolate) {
        // set_instance_memory has an SBXCHECK for this later.
        let instances = Self::instances(this);
        let instances_len = *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(instances.arrow()));
        for i in 0..instances_len {
            let elem = WeakArrayList::get(instances.arrow(), i);
            if elem.base.is_cleared_weak() {
                continue;
            }
            let instance_object = cast::<TaggedHeapObject, Tagged<WasmInstanceObject>, WasmInstanceObject, HeapObject>(
                elem.base.get_heap_object_assume_weak_weak(),
            );
            let trusted_data =
                WasmInstanceObject::trusted_data(instance_object.arrow(), IsolateForSandbox::new::<Isolate>(isolate));
            // TODO(clemensb): Avoid the iteration by also remembering the memory index
            // if we ever see larger numbers of memories.
            let memory_objects = WasmTrustedInstanceData::memory_objects(trusted_data.arrow());
            let num_memories = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                memory_objects.arrow() as *const FixedArrayBase
            ));
            for mem_idx in 0..num_memories {
                if <TaggedArrayBase<FixedArray, Object>>::get(
                    memory_objects.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    mem_idx,
                )
                .base
                .eq(<Tagged<Self>>::from_ptr(this).base.base)
                {
                    set_instance_memory(
                        trusted_data,
                        CppGCManagedPtr::<BackingStore>::as_shared_ptr_move(
                            &mut rt::scoped(Self::backing_store(this)).0,
                        ),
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
    pub unsafe fn fix_up_resizable_array_buffer(this: *mut Self, new_buffer: Tagged<JSArrayBuffer>) {
        // Unlike JS-created resizable buffers, Wasm memories' backing store maximum
        // may differ from the exposed maximum.
        let max_byte_length = (Self::maximum_pages(this) as usize).wrapping_mul(WASM_PAGE_SIZE);
        JSArrayBuffer::set_max_byte_length(new_buffer.arrow(), max_byte_length);
    }

    /// Makes a new buffer backed by backing_store and update all the links.
    /// The resizability of the new AB is determined by the bit on the backing
    /// store, except if `override_resizable` is given (for shared ABs where the
    /// bit on the backing store is not authoritative).
    pub unsafe fn refresh_buffer(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
        mut backing_store: CppGCManagedPtr<BackingStore>,
        mut override_resizable: optional<ResizableFlag>,
    ) -> DirectHandle<JSArrayBuffer> {
        let _backing_store = rt::guard(&raw mut backing_store);
        let bs_shared = BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store));
        let new_buffer: DirectHandle<JSArrayBuffer>;
        if *SharedFlag::to_bool(&raw const bs_shared) {
            new_buffer = DirectHandle::<JSArrayBuffer>::from_handle(Factory::new_js_shared_array_buffer(
                Isolate::factory(isolate),
                CppGCManagedPtr::<BackingStore>::as_shared_ptr(&raw mut backing_store),
            ));
            if override_resizable.base.base.base.base.base.has_value() {
                JSArrayBuffer::set_is_resizable_by_js(
                    new_buffer.arrow().arrow().arrow(),
                    *optional::<ResizableFlag>::deref_mut(&raw mut override_resizable),
                );
            }
        } else {
            new_buffer = DirectHandle::<JSArrayBuffer>::from_handle(Factory::new_js_array_buffer(
                Isolate::factory(isolate),
                CppGCManagedPtr::<BackingStore>::as_shared_ptr_move(&raw mut backing_store),
                AllocationType::Young,
            ));
        }
        Self::set_new_buffer(isolate, memory_object, new_buffer);
        new_buffer
    }

    pub unsafe fn grow(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
        mut pages: u32,
        mode: GrowMode,
    ) -> i32 {
        rt::scoped!(
            CppGCManagedPtr<BackingStore>,
            backing_store = Self::backing_store(memory_object.arrow().arrow().arrow())
        );
        let mut maybe_old_buffer = DirectHandle::<JSArrayBuffer>::new();
        let has_old_buffer =
            try_cast_union_direct_handle::<Union<JSArrayBuffer, Undefined>, JSArrayBuffer, CastTraitsJSArrayBuffer>(
                direct_handle_tagged::<TaggedUnion<Union<JSArrayBuffer, Undefined>>, Union<JSArrayBuffer, Undefined>>(
                    Self::array_buffer(memory_object.arrow().arrow().arrow()),
                    isolate,
                ),
                &raw mut maybe_old_buffer,
            );
        // Check for maximum memory size.
        // Note: The {wasm::max_mem_pages()} limit is already checked in
        // {BackingStore::copy_wasm_memory}, and is irrelevant for
        // {grow_wasm_memory_in_place} because memory is never allocated with more
        // capacity than that limit.
        let old_size = BackingStore::byte_length(
            CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
            MEMORY_ORDER_SEQ_CST,
        );
        let mut old_pages = old_size / WASM_PAGE_SIZE;
        let mut max_pages = if Self::is_memory64(memory_object.arrow().arrow().arrow()) {
            max_mem64_pages()
        } else {
            max_mem32_pages()
        } as usize;
        if Self::has_maximum_pages(memory_object.arrow().arrow().arrow()) {
            max_pages = max_pages.min(Self::maximum_pages(memory_object.arrow().arrow().arrow()) as usize);
        }
        if if matches!(mode, GrowMode::GrowTo) {
            pages as usize > max_pages
        } else {
            pages as usize > max_pages.wrapping_sub(old_pages)
        } {
            return -1;
        }
        let must_grow_in_place =
            *SharedFlag::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(
                &raw mut backing_store,
            ))) || *HasGuardRegions::to_bool(&BackingStore::has_guard_regions(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
            )) || *ResizableFlag::to_bool(&BackingStore::is_resizable_by_js(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
            )) || pages == 0;
        // Disallow growing unshared memories during API interrupts (such as
        // inspector pauses or debugger stepping). Growing and relocating the memory
        // backing store at this point would invalidate cached memory base pointers in
        // compiled loop code, leading to a Use-after-Free, and even in-place growth
        // of unshared memories would invalidate cached memory sizes in compiled loop
        // code.
        if Isolate::is_executing_api_interrupt(isolate)
            && !*SharedFlag::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(
                &raw mut backing_store,
            )))
            && if matches!(mode, GrowMode::GrowTo) { pages as usize > old_pages } else { pages != 0 }
        {
            return -1;
        }
        let try_grow_in_place = must_grow_in_place || !V8_FLAGS.stress_wasm_memory_moving.to_bool();
        let mut result_inplace: optional<usize> = if try_grow_in_place {
            BackingStore::grow_wasm_memory_in_place(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                isolate,
                pages as usize,
                max_pages,
                mode,
            )
        } else {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        };
        if must_grow_in_place && !result_inplace.base.base.base.base.base.has_value() {
            // There are different limits per platform, thus crash if the correctness
            // fuzzer is running.
            if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
                fatal_no_security_impact(c"could not grow wasm memory".as_ptr(), rt::va!());
            }
            return -1;
        }
        if matches!(mode, GrowMode::GrowTo) {
            old_pages = *optional::<usize>::value_mut(&raw mut result_inplace);
            if old_pages > pages as usize {
                return old_pages as i32;
            }
            pages = pages.wrapping_sub(old_pages as u32);
        }
        // Handle shared memory first.
        if *SharedFlag::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(
            &raw mut backing_store,
        ))) {
            BackingStore::broadcast_shared_wasm_memory_grow(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                isolate,
            );
            if pages > 0 {
                if has_old_buffer
                    && !*ResizableFlag::to_bool(&JSArrayBuffer::is_resizable_by_js(
                        maybe_old_buffer.arrow().arrow().arrow(),
                    ))
                {
                    // Independent of potential concurrent grows in other threads: After we
                    // grew the shared memory, broadcasting should have reset the
                    // ArrayBuffer so we reallocate it on the next access to the `buffer`
                    // property of the Wasm memory.
                    check!(
                        is_undefined(Self::array_buffer(memory_object.arrow().arrow().arrow()).base),
                        c"IsUndefined(memory_object->array_buffer())"
                    );
                }
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                CppGCManaged::<BackingStore>::update_estimated_size(
                    Self::managed_backing_store(memory_object.arrow().arrow().arrow()).arrow(),
                    bit_ceil::<usize>(BackingStore::byte_length(
                        CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                        MEMORY_ORDER_RELAXED,
                    )),
                    isolate,
                );
            }
            // As {old_pages} was read racefully, we return here the synchronized
            // value provided by {grow_wasm_memory_in_place}, to provide the atomic
            // read-modify-write behavior required by the spec.
            // success
            return *optional::<usize>::value_mut(&raw mut result_inplace) as i32;
        }
        let new_pages = old_pages.wrapping_add(pages as usize);
        // Check for overflow (should be excluded via {max_pages} above).
        // Check if the non-shared memory could grow in-place.
        if result_inplace.base.base.base.base.base.has_value() {
            if has_old_buffer
                && *ResizableFlag::to_bool(&JSArrayBuffer::is_resizable_by_js(maybe_old_buffer.arrow().arrow().arrow()))
            {
                JSArrayBuffer::set_byte_length(
                    maybe_old_buffer.arrow().arrow().arrow(),
                    new_pages.wrapping_mul(WASM_PAGE_SIZE),
                );
            } else if has_old_buffer {
                JSArrayBuffer::detach(maybe_old_buffer, true, DirectHandle::<Object>::new()).check();
                Self::set_array_buffer(
                    memory_object.arrow().arrow().arrow(),
                    <TaggedUnion<Union<JSArrayBuffer, Undefined>>>::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            Self::update_instances(memory_object.arrow().arrow().arrow(), isolate);
            if pages > 0 {
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                CppGCManaged::<BackingStore>::update_estimated_size(
                    Self::managed_backing_store(memory_object.arrow().arrow().arrow()).arrow(),
                    bit_ceil::<usize>(BackingStore::byte_length(
                        CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                        MEMORY_ORDER_RELAXED,
                    )),
                    isolate,
                );
            }
            // success
            return *optional::<usize>::value_mut(&raw mut result_inplace) as i32;
        }
        // We should only try growing by copying if we actually grow.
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
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, new_backing_store = BackingStore::copy_wasm_memory(CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store), isolate, new_pages, new_capacity, if Self::is_memory64(memory_object.arrow().arrow().arrow()) { WasmMemoryFlag::WasmMemory64 } else { WasmMemoryFlag::WasmMemory32 }));
        if !new_backing_store.to_bool() {
            // Crash on out-of-memory if the correctness fuzzer is running.
            if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
                fatal_no_security_impact(c"could not grow wasm memory".as_ptr(), rt::va!());
            }
            // Set the non-determinism flag in the WasmEngine.
            WasmEngine::set_had_nondeterminism();
            return -1;
        }
        let new_byte_length = BackingStore::byte_length(new_backing_store.arrow(), MEMORY_ORDER_RELAXED);
        // Report the grown memory size rounded up to the next power of two to avoid
        // triggering too many GCs when growing memory in a loop.
        CppGCManaged::<BackingStore>::set_managed_object::<{ TypeIdForManaged::<BackingStore>::VALUE as u32 }>(
            Self::managed_backing_store(memory_object.arrow().arrow().arrow()).arrow(),
            <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut new_backing_store),
            isolate,
            bit_ceil::<usize>(new_byte_length),
        );
        if has_old_buffer {
            JSArrayBuffer::detach(maybe_old_buffer, true, DirectHandle::<Object>::new()).check();
            Self::set_array_buffer(
                memory_object.arrow().arrow().arrow(),
                <TaggedUnion<Union<JSArrayBuffer, Undefined>>>::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Self::update_instances(memory_object.arrow().arrow().arrow(), isolate);
        // success
        old_pages as i32
    }

    pub unsafe fn get_array_buffer(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
    ) -> DirectHandle<JSArrayBuffer> {
        let buffer: DirectHandle<JSArrayBuffer> =
            if is_undefined(Self::array_buffer(memory_object.arrow().arrow().arrow()).base) {
                Self::refresh_buffer(
                    isolate,
                    memory_object,
                    Self::backing_store(memory_object.arrow().arrow().arrow()),
                    optional::<ResizableFlag>::new(),
                )
            } else {
                DirectHandle::<JSArrayBuffer>::from_handle(handle::<Tagged<JSArrayBuffer>, JSArrayBuffer>(
                    cast::<
                        TaggedUnion<Union<JSArrayBuffer, Undefined>>,
                        Tagged<JSArrayBuffer>,
                        JSArrayBuffer,
                        Union<JSArrayBuffer, Undefined>,
                    >(Self::array_buffer(memory_object.arrow().arrow().arrow())),
                    isolate,
                ))
            };
        buffer
    }

    /// Changes resizability of the attached ArrayBuffer.
    /// Detaches the existing buffer if it is not shared.
    pub unsafe fn change_array_buffer_resizability(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
        new_resizability: ResizableFlag,
    ) -> DirectHandle<JSArrayBuffer> {
        let mut buffer = DirectHandle::<JSArrayBuffer>::new();
        if try_cast_union_direct_handle::<Union<JSArrayBuffer, Undefined>, JSArrayBuffer, CastTraitsJSArrayBuffer>(
            direct_handle_tagged::<TaggedUnion<Union<JSArrayBuffer, Undefined>>, Union<JSArrayBuffer, Undefined>>(
                Self::array_buffer(memory_object.arrow().arrow().arrow()),
                isolate,
            ),
            &raw mut buffer,
        ) && eq::<ResizableFlagTag>(
            JSArrayBuffer::is_resizable_by_js(buffer.arrow().arrow().arrow()),
            new_resizability,
        ) {
            // The existing AB meets the requirement.
            return buffer;
        }
        rt::scoped!(
            CppGCManagedPtr<BackingStore>,
            backing_store = Self::backing_store(memory_object.arrow().arrow().arrow())
        );
        // For shared memory the flag on the backing store is not authoritative.
        // Since the AB is never detached, we just update the AB and use that as the
        // authoritative source of resizability.
        if *SharedFlag::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(
            &raw mut backing_store,
        ))) {
            return Self::refresh_buffer(
                isolate,
                memory_object,
                CppGCManagedPtr::<BackingStore>::new_move(&raw mut backing_store),
                optional::<ResizableFlag>::from_v_ref(new_resizability),
            );
        }
        // Potentially update the bit on the backing store and detach the old buffer.
        if !eq::<ResizableFlagTag>(
            BackingStore::is_resizable_by_js(CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store)),
            new_resizability,
        ) {
            BackingStore::make_wasm_memory_resizable_by_js(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                new_resizability,
            );
            if !buffer.is_null() {
                JSArrayBuffer::detach(buffer, true, DirectHandle::<Object>::new()).check();
            }
        }
        // Finally make a new buffer which uses the potentially updated bit on the
        // backing store.
        Self::refresh_buffer(
            isolate,
            memory_object,
            CppGCManagedPtr::<BackingStore>::new_move(&raw mut backing_store),
            optional::<ResizableFlag>::new(),
        )
    }
}

impl WasmGlobalObject {
    pub unsafe fn make(
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        maybe_buffer: MaybeDirectHandle<Union<ByteArray, FixedArray>>,
        type_: ValueType,
        mut offset: i32,
        is_mutable: bool,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<Self> {
        let global_ctor = DirectHandle::<JSFunction>::with_object(
            Context::wasm_global_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let mut buffer = DirectHandle::<Union<ByteArray, FixedArray>>::new();
        if !maybe_buffer.to_handle(&raw mut buffer) {
            // If no buffer was provided, create one.
            check_eq!(0, offset, c"0 == offset");
            if type_.base.is_ref() {
                offset = MIN_REF_OFFSET_FROM_TAGGED_BUFFER;
                buffer = DirectHandle::<Union<ByteArray, FixedArray>>::from_handle_fixed_array(
                    FactoryBase::<Factory>::new_fixed_array(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Old,
                        AllocationHint::new(),
                    ),
                );
            } else {
                offset = MIN_NUM_OFFSET_FROM_TAGGED_BUFFER;
                let byte_buffer = DirectHandle::<ByteArray>::from_handle(FactoryBase::<Factory>::new_byte_array(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    type_.base.value_kind_size() as u32,
                    AllocationType::Old,
                    AllocationAlignment::TaggedAligned,
                ));
                fill_u8(
                    <PrimitiveArrayBase<ByteArray, u8>>::begin(
                        byte_buffer.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
                    ),
                    <PrimitiveArrayBase<ByteArray, u8>>::end(
                        byte_buffer.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
                    ),
                    &0,
                );
                buffer = DirectHandle::<Union<ByteArray, FixedArray>>::from_direct_handle_byte_array(byte_buffer);
            }
        }
        // `offset` needs to be within the data part of `buffer`.
        let global_obj = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(new_wasm_js_object(
            isolate,
            maybe_map,
            global_ctor,
            AllocationType::Young,
        ));
        // Disallow GC until all fields have acceptable types.
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                global_obj.arrow().arrow().arrow(),
                trusted_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(global_obj.arrow().arrow().arrow());
        }
        Self::set_unsafe_type(global_obj.arrow().arrow().arrow(), type_);
        Self::set_offset(global_obj.arrow().arrow().arrow(), offset);
        Self::set_is_mutable(global_obj.arrow().arrow().arrow(), is_mutable as i32);
        Self::set_buffer(global_obj.arrow().arrow().arrow(), buffer.deref_3(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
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
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
        suspend: Suspend,
        sig: *const CanonicalSig,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let import_data = Factory::new_wasm_import_data(
            Isolate::factory(isolate),
            DirectHandle::<HeapObject>::from_direct_handle_js_receiver(callable),
            suspend,
            MaybeDirectHandle::<WasmTrustedInstanceData>::from_direct_handle((*this).importing_instance_data),
            sig,
        );
        let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(
            (*this).importing_instance_data.arrow().arrow().arrow(),
        );
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTableForImports::set_for_wrapper(
            dispatch_table.arrow(),
            (*this).index,
            import_data.deref(),
            <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
            NewOrExistingEntry::NewEntry,
        );
    }

    /// Initialize this entry as a call to a re-exported JS function, reusing the
    /// existing WasmImportData and import wrapper from the exporting instance.
    pub unsafe fn set_reexported_js_function(
        this: *mut Self,
        import_data: Tagged<WasmImportData>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTableForImports::set_for_wrapper(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data.arrow().arrow().arrow(),
            )
            .arrow(),
            (*this).index,
            import_data,
            <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
            NewOrExistingEntry::NewEntry,
        );
    }

    /// Initialize this entry as a Wasm to Wasm call.
    pub unsafe fn set_wasm_to_wasm(
        this: *mut Self,
        target_instance_data: Tagged<WasmTrustedInstanceData>,
        call_target: WasmCodePointer,
    ) {
        let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(
            (*this).importing_instance_data.arrow().arrow().arrow(),
        );
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTableForImports::set_for_non_wrapper(
            dispatch_table.arrow(),
            (*this).index,
            target_instance_data,
            call_target,
            NewOrExistingEntry::ExistingEntry,
        );
    }

    /// Returns an empty Tagged<Object>() if no callable is available, a JSReceiver
    /// otherwise.
    pub unsafe fn maybe_callable(this: *mut Self) -> TaggedObject {
        let data = Self::implicit_arg(this);
        if !is::<
            TaggedObject,
            CastTraitsImpl<WasmImportData>,
            Object,
            CastTraitsWasmImportData,
            (),
            false,
            (),
            CastTraitsWasmImportData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(data)
        {
            return TaggedObject::new();
        }
        let import_data = trusted_cast::<TaggedObject, Tagged<WasmImportData>, WasmImportData, Object>(data);
        TaggedObject::from_tagged_impl(WasmImportData::callable(import_data.arrow()).base.base)
    }

    pub unsafe fn callable(this: *mut Self) -> Tagged<JSReceiver> {
        cast::<TaggedUnion<Union<JSReceiver, Undefined>>, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Undefined>>(
            WasmImportData::callable(
                trusted_cast::<TaggedObject, Tagged<WasmImportData>, WasmImportData, Object>(Self::implicit_arg(this))
                    .arrow(),
            ),
        )
    }

    pub unsafe fn implicit_arg(this: *mut Self) -> TaggedObject {
        WasmDispatchTableForImports::implicit_arg(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data.arrow().arrow().arrow(),
            )
            .arrow(),
            (*this).index,
        )
    }

    pub unsafe fn target(this: *mut Self) -> WasmCodePointer {
        WasmDispatchTableForImports::target(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data.arrow().arrow().arrow(),
            )
            .arrow(),
            (*this).index,
        )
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
    pub unsafe fn set_raw_memory(this: *mut Self, memory_index: u32, mem_start: *mut u8, size_or_address: usize) {
        let _cmp = cmp_lt_impl_lhs_usize(
            memory_index,
            vector::<WasmMemory, allocator<WasmMemory>>::size(&raw const (*Self::module(this)).memories),
        );
        rt::check!(_cmp, v8_fatal, c"memory_index < module()->memories.size()");
        if !*SharedFlag::to_bool(
            &raw const (*vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*Self::module(this)).memories,
                memory_index as usize,
            ))
            .is_shared,
        ) {
            check_le!(size_or_address, (if WasmMemory::is_memory64(vector::<WasmMemory, allocator<WasmMemory>>::index(&raw const (*Self::module(this)).memories, memory_index as usize)) { max_mem64_bytes() } else { max_mem32_bytes() }), c"size_or_address <= module()->memories[memory_index].is_memory64() ? wasm::max_mem64_bytes() : wasm::max_mem32_bytes()");
        } else {
            let _cmp = cmp_ne_impl_usize(size_or_address, NULL_ADDRESS);
            rt::check!(_cmp, v8_fatal, c"size_or_address != kNullAddress");
            check!(is_aligned(size_or_address, align_of::<usize>()), c"IsAligned(size_or_address, alignof(size_t))");
            // Verify that the shared BackingStore is kept alive in trusted space.
            check_lt_2!(
                memory_index,
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    Self::shared_memory_backing_stores(this).arrow() as *const TrustedFixedArrayBase
                )),
                c"memory_index < shared_memory_backing_stores()->ulength().value()"
            );
            let backing_store_obj = TaggedArrayBaseProtectedFixedArray::get(
                Self::shared_memory_backing_stores(this).arrow() as *const TaggedArrayBaseProtectedFixedArray,
                memory_index,
            )
            .base;
            check_eq_3!(size_or_address, BackingStore::byte_length_address(TrustedManaged::<BackingStore>::raw(trusted_cast::<TaggedObject, Tagged<TrustedManaged<BackingStore>>, TrustedManaged<BackingStore>, Object>(backing_store_obj).arrow(), DisallowGarbageCollection::new())) as usize, c"size_or_address == reinterpret_cast<Address>( TrustedCast<TrustedManaged<BackingStore>>(backing_store_obj) ->raw(DisallowGarbageCollection{}) ->byte_length_address())");
        }
        // All memory bases and sizes (or addresses of atomic sizes for shared
        // memories) are stored in a TrustedFixedAddressArray.
        let bases_and_sizes = Self::memory_bases_and_sizes(this);
        FixedIntegerArrayBase::<usize, TrustedByteArray>::set(
            bases_and_sizes.arrow() as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
            memory_index.wrapping_mul(2),
            mem_start as usize,
        );
        FixedIntegerArrayBase::<usize, TrustedByteArray>::set(
            bases_and_sizes.arrow() as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
            memory_index.wrapping_mul(2).wrapping_add(1),
            size_or_address,
        );
        // Memory 0 has fast-access fields.
        if memory_index == 0 {
            Self::set_memory0_start(this, mem_start);
            Self::set_memory0_size_or_address(this, size_or_address);
        }
    }

    pub unsafe fn make(
        isolate: *mut Isolate,
        module_object: DirectHandle<WasmModuleObject>,
        mut native_module: shared_ptr<NativeModule>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let _native_module = rt::guard(&raw mut native_module);
        // We don't read the NativeModule from the WasmModuleObject here to guard
        // against swapping attacks.
        // Do first allocate all objects that will be stored in instance fields,
        // because otherwise we would have to allocate when the instance is not fully
        // initialized yet, which can lead to heap verification errors.
        let module = NativeModule::module(native_module.arrow());
        let num_imported_functions = (*module).num_imported_functions;
        let dispatch_table_for_imports =
            Factory::new_wasm_dispatch_table_for_imports(Isolate::factory(isolate), num_imported_functions as i32);
        let well_known_imports = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            num_imported_functions,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let func_refs = FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*module).functions) as u32,
            AllocationType::Young,
        );
        let num_imported_mutable_globals = (*module).num_imported_mutable_globals;
        let imported_mutable_globals_buffers = DirectHandle::<FixedArray>::from_handle(FixedArray::make_isolate(
            isolate,
            num_imported_mutable_globals,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let imported_mutable_globals_offsets = DirectHandle::<FixedUInt32Array>::from_handle(FixedUInt32Array::make(
            isolate,
            num_imported_mutable_globals,
            &mut AllocationType::Young,
        ));
        let data_segments = TrustedPodArray::<WireBytesRef>::make(isolate, (*module).num_declared_data_segments);
        const { assert!(V8_MAX_WASM_MEMORIES < (MAX_INT / 2) as usize) };
        let num_memories = vector::<WasmMemory, allocator<WasmMemory>>::size(&raw const (*module).memories) as u32;
        let memory_objects = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            num_memories,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let memory_bases_and_sizes = TrustedFixedAddressArray::make(isolate, 2u32.wrapping_mul(num_memories));
        // TODO(clemensb): Should we have singleton empty dispatch table in the
        // trusted space?
        let empty_dispatch_table = Factory::new_wasm_dispatch_table(
            Isolate::factory(isolate),
            0,
            WASM_FUNC_REF.base.to_canonical_value_type(),
        );
        let empty_protected_fixed_array = DirectHandle::<ProtectedFixedArray>::from_handle(
            Factory::empty_protected_fixed_array(Isolate::factory(isolate)),
        );
        let has_shared_memory = any_of_wasm_memory(
            vector::<WasmMemory, allocator<WasmMemory>>::begin(&raw const (*module).memories),
            vector::<WasmMemory, allocator<WasmMemory>>::end(&raw const (*module).memories),
            |mem: *const WasmMemory| *SharedFlag::value(&raw const (*mem).is_shared),
        );
        let shared_memory_backing_stores: DirectHandle<ProtectedFixedArray> = if has_shared_memory {
            DirectHandle::<ProtectedFixedArray>::from_handle(FactoryBase::<Factory>::new_protected_fixed_array::<
                Isolate,
                Heap,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                num_memories,
            ))
        } else {
            empty_protected_fixed_array
        };
        // Use the same memory estimate as the (untrusted) Managed in
        // WasmModuleObject. This is not security critical, and we at least always
        // read the memory estimation of *some* NativeModule here.
        let estimated_size = CppGCManagedBase::estimated_size(
            WasmModuleObject::managed_native_module(module_object.arrow().arrow().arrow()).arrow()
                as *const CppGCManagedBase,
        );
        let trusted_managed_native_module = TrustedManaged::<NativeModule>::from(
            isolate,
            estimated_size,
            <shared_ptr<NativeModule>>::new_copy(native_module),
        );
        // Now allocate the WasmTrustedInstanceData.
        // During this step, no more allocations should happen because the instance is
        // incomplete yet, so we should not trigger heap verification at this point.
        let trusted_data = Factory::new_wasm_trusted_instance_data(Isolate::factory(isolate));
        // Some constants:
        let empty_backing_store_buffer = sandbox::empty_backing_store_buffer() as *mut u8;
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let empty_fixed_array = <Tagged<FixedArray>>::from_tagged_read_only(ro_roots.empty_fixed_array());
        Self::set_untagged_globals_buffer(
            trusted_data.arrow().arrow().arrow(),
            <Tagged<ByteArray>>::from_tagged_read_only(ro_roots.empty_byte_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_tagged_globals_buffer(
            trusted_data.arrow().arrow().arrow(),
            <Tagged<FixedArray>>::from_tagged_read_only(ro_roots.empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_tables(
            trusted_data.arrow().arrow().arrow(),
            <Tagged<FixedArray>>::from_tagged_read_only(ro_roots.empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_table_for_imports(
            trusted_data.arrow().arrow().arrow(),
            dispatch_table_for_imports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_imported_mutable_globals_buffers(
            trusted_data.arrow().arrow().arrow(),
            imported_mutable_globals_buffers.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_imported_mutable_globals_offsets(
            trusted_data.arrow().arrow().arrow(),
            imported_mutable_globals_offsets.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_table0(
            trusted_data.arrow().arrow().arrow(),
            empty_dispatch_table.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_tables(
            trusted_data.arrow().arrow().arrow(),
            empty_protected_fixed_array.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_data_segments(
            trusted_data.arrow().arrow().arrow(),
            data_segments.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_element_segments(
            trusted_data.arrow().arrow().arrow(),
            empty_fixed_array,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_managed_native_module(
            trusted_data.arrow().arrow().arrow(),
            trusted_managed_native_module.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_native_context(
            trusted_data.arrow().arrow().arrow(),
            Isolate::native_context(isolate).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_jump_table_start(
            trusted_data.arrow().arrow().arrow(),
            NativeModule::jump_table_start(native_module.arrow()),
        );
        Self::set_hook_on_function_call_address(
            trusted_data.arrow().arrow().arrow(),
            Debug::hook_on_function_call_address(Isolate::debug(isolate)),
        );
        Self::set_managed_object_maps(
            trusted_data.arrow().arrow().arrow(),
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_well_known_imports(
            trusted_data.arrow().arrow().arrow(),
            well_known_imports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_func_refs(
            trusted_data.arrow().arrow().arrow(),
            func_refs.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_feedback_vectors(
            trusted_data.arrow().arrow().arrow(),
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_tiering_budget_array(
            trusted_data.arrow().arrow().arrow(),
            NativeModule::tiering_budget_array(native_module.arrow()),
        );
        Self::set_break_on_entry(
            trusted_data.arrow().arrow().arrow(),
            Script::break_on_entry(WasmModuleObject::script(module_object.arrow().arrow().arrow()).arrow()) as u8,
        );
        Self::init_data_segment_arrays(trusted_data.arrow().arrow().arrow(), native_module.get());
        Self::set_memory0_start(trusted_data.arrow().arrow().arrow(), empty_backing_store_buffer);
        Self::set_memory0_size_or_address(trusted_data.arrow().arrow().arrow(), 0);
        Self::set_memory_objects(
            trusted_data.arrow().arrow().arrow(),
            memory_objects.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_memory_bases_and_sizes(
            trusted_data.arrow().arrow().arrow(),
            memory_bases_and_sizes.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_shared_memory_backing_stores(
            trusted_data.arrow().arrow().arrow(),
            shared_memory_backing_stores.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        for i in 0..num_memories {
            FixedIntegerArrayBase::<usize, TrustedByteArray>::set(
                memory_bases_and_sizes.arrow().arrow().arrow() as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
                2u32.wrapping_mul(i),
                empty_backing_store_buffer as usize,
            );
            FixedIntegerArrayBase::<usize, TrustedByteArray>::set(
                memory_bases_and_sizes.arrow().arrow().arrow() as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
                2u32.wrapping_mul(i).wrapping_add(1),
                0,
            );
        }
        // Publish WasmTrustedInstanceData now that all body fields are fully
        // initialized.
        ExposedTrustedObject::publish(trusted_data.arrow().arrow().arrow() as *mut ExposedTrustedObject, isolate);
        // Allocate the WasmInstanceObject (JS wrapper).
        let instance_cons = DirectHandle::<JSFunction>::with_object(
            Context::wasm_instance_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let instance_object =
            cast::<DirectHandle<JSObject>, DirectHandle<WasmInstanceObject>, WasmInstanceObject, JSObject>(
                new_wasm_js_object(isolate, maybe_instance_map, instance_cons, AllocationType::Old),
            );
        WasmInstanceObject::set_trusted_data(
            instance_object.arrow().arrow().arrow(),
            trusted_data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmInstanceObject::set_module_object(
            instance_object.arrow().arrow().arrow(),
            module_object.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_instance_object(
            trusted_data.arrow().arrow().arrow(),
            instance_object.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data
    }

    pub unsafe fn init_data_segment_arrays(this: *mut Self, native_module: *const NativeModule) {
        let module = NativeModule::module(native_module);
        let num_data_segments = (*module).num_declared_data_segments;
        // The number of declared data segments will be zero if there is no DataCount
        // section. These arrays will not be allocated nor initialized in that case,
        // since they cannot be used (since the validator checks that number of
        // declared data segments when validating the memory.init and memory.drop
        // instructions).
        for i in 0..num_data_segments {
            let segment = vector::<WasmDataSegment, allocator<WasmDataSegment>>::index(
                &raw const (*module).data_segments,
                i as usize,
            );
            // Set the active segments to being already dropped, since memory.init on
            // a dropped passive segment and an active segment have the same
            // behavior.
            let length: u32 = if (*segment).active { 0 } else { (*segment).source.length() };
            PodArrayBase::<WireBytesRef, TrustedByteArray>::set(
                Self::data_segments(this).arrow() as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
                i,
                &WireBytesRef::with_offset((*segment).source.offset(), length),
            );
        }
    }

    pub unsafe fn get_call_target(this: *mut Self, func_index: u32) -> WasmCodePointer {
        let native_module = Self::native_module(this);
        sbxcheck_bounds!(func_index, NativeModule::num_functions(native_module), c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(native_module->num_functions())>>(native_module->num_functions())");
        if func_index < NativeModule::num_imported_functions(native_module) {
            return WasmDispatchTableForImports::target(
                Self::dispatch_table_for_imports(this).arrow(),
                func_index as i32,
            );
        }
        if FlagValues::WASM_JITLESS.to_bool() {
            return INVALID_WASM_CODE_POINTER;
        }
        NativeModule::get_code_pointer_handle(native_module, func_index as i32)
    }

    /// Copies table entries. Returns {false} if the ranges are out-of-bounds.
    pub unsafe fn copy_table_entries(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<Self>,
        table_dst_index: u32,
        table_src_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> bool {
        let table_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::tables(trusted_instance_data.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        check_lt_2!(table_dst_index, table_len, c"table_dst_index < table_len");
        check_lt_2!(table_src_index, table_len, c"table_src_index < table_len");
        let table_dst = direct_handle_tagged::<Tagged<WasmTableObject>, WasmTableObject>(
            cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    Self::tables(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    table_dst_index,
                ),
            ),
            isolate,
        );
        let table_src = direct_handle_tagged::<Tagged<WasmTableObject>, WasmTableObject>(
            cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    Self::tables(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    table_src_index,
                ),
            ),
            isolate,
        );
        let max_dst = WasmTableObject::current_length(table_dst.arrow().arrow().arrow()) as u32;
        let max_src = WasmTableObject::current_length(table_src.arrow().arrow().arrow()) as u32;
        let copy_backward = src < dst;
        if !is_in_bounds_u32(dst, count, max_dst) || !is_in_bounds_u32(src, count, max_src) {
            return false;
        }
        // no-op
        if (dst == src && table_dst_index == table_src_index) || count == 0 {
            return true;
        }
        let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
            Self::dispatch_table(trusted_instance_data.arrow().arrow().arrow(), table_dst_index),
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
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<Self>,
        table_index: u32,
        segment_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> optional<MessageTemplate> {
        let table_object = DirectHandle::<WasmTableObject>::with_object(
            cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    Self::tables(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    table_index,
                ),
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
        if opt_error.base.base.base.base.base.has_value() {
            return opt_error;
        }
        let elem_segment = DirectHandle::<FixedArray>::with_object(
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            )),
            isolate,
        );
        if !is_in_bounds_usize(
            dst as usize,
            count as usize,
            WasmTableObject::current_length(table_object.arrow().arrow().arrow()) as usize,
        ) {
            return optional::from_v(MessageTemplate::WasmTrapTableOutOfBounds);
        }
        if !is_in_bounds_usize(
            src as usize,
            count as usize,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                elem_segment.arrow().arrow().arrow() as *const FixedArrayBase
            )) as usize,
        ) {
            return optional::from_v(MessageTemplate::WasmTrapElementSegmentOutOfBounds);
        }
        let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
            Self::dispatch_table(trusted_instance_data.arrow().arrow().arrow(), table_index),
            isolate,
        );
        for i in 0..count as usize {
            WasmTableObject::set(
                isolate,
                table_object,
                dispatch_table,
                (dst as usize + i) as u32,
                direct_handle_tagged::<TaggedObject, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        elem_segment.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        (src as usize + i) as u32,
                    ),
                    isolate,
                ),
            );
        }
        optional::<MessageTemplate>::new_message_template()
    }

    /// Read a WasmFuncRef from the func_refs FixedArray. Returns true on success
    /// and writes the result in the output parameter. Returns false if no func_ref
    /// exists yet for this function. Use get_or_create_func_ref to always create one.
    pub unsafe fn try_get_func_ref(this: *mut Self, index: i32, result: *mut Tagged<WasmFuncRef>) -> bool {
        let val = <TaggedArrayBase<FixedArray, Object>>::get(
            Self::func_refs(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index as u32,
        );
        if HeapObject::is_smi_object(val) {
            return false;
        }
        *result = cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(val);
        true
    }
}

#[inline(always)]
pub unsafe fn create_exported_function(
    isolate: *mut Isolate,
    function_index: i32,
    func_ref: DirectHandle<WasmFuncRef>,
    internal_function: DirectHandle<WasmInternalFunction>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> DirectHandle<WasmExportedFunction> {
    let sig = WasmInternalFunction::sig(internal_function.arrow().arrow().arrow());
    let wrapper_code = WasmExportedFunction::get_wrapper(isolate, sig);
    let arity = Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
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
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<Self>,
        function_index: i32,
        precreate_external: PrecreateExternal,
    ) -> DirectHandle<WasmFuncRef> {
        let _cmp = cmp_lt_impl_lhs_usize(
            function_index as u32,
            vector::<WasmFunction, allocator<WasmFunction>>::size(
                &raw const (*Self::module(trusted_instance_data.arrow().arrow().arrow())).functions,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(function_index)>>(function_index) < static_cast<std::make_unsigned_t<decltype(trusted_instance_data->module()->functions.size())>>(trusted_instance_data->module()->functions.size())");
        let mut existing_func_ref = <Tagged<WasmFuncRef>>::new();
        if Self::try_get_func_ref(
            trusted_instance_data.arrow().arrow().arrow(),
            function_index,
            &raw mut existing_func_ref,
        ) {
            // Note: if {precreate_external}, we could add a check here that the
            // WasmExportedFunction exists as well. It's fine to skip that check on
            // this fast path, as {get_or_create_external} will do what's necessary.
            return direct_handle_tagged::<Tagged<WasmFuncRef>, WasmFuncRef>(existing_func_ref, isolate);
        }
        let module = Self::module(trusted_instance_data.arrow().arrow().arrow());
        let is_import = function_index < (*module).num_imported_functions as i32;
        let sig_id = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*module).functions,
            function_index as usize,
        ))
        .sig_index;
        let implicit_arg: DirectHandle<TrustedObject> = if is_import {
            direct_handle_tagged::<Tagged<TrustedObject>, TrustedObject>(
                trusted_cast::<TaggedObject, Tagged<TrustedObject>, TrustedObject, Object>(
                    WasmDispatchTableForImports::implicit_arg(
                        Self::dispatch_table_for_imports(trusted_instance_data.arrow().arrow().arrow()).arrow(),
                        function_index,
                    ),
                ),
                isolate,
            )
        } else {
            DirectHandle::<TrustedObject>::from_direct_handle_wasm_trusted_instance_data(trusted_instance_data)
        };
        let canonical_sig_id = WasmModule::canonical_sig_id(module, sig_id);
        let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), canonical_sig_id);
        // Imported Wasm functions and re-exported JS functions from another instance
        // should always have a cached func ref. Recreating the `WasmInternalFunction`
        // below does not work for them because `function_index` is an import index in
        // `trusted_instance_data`, which cannot be interpreted in the context of
        // another `WasmTrustedInstanceData`.
        if is_import {
            let mut import_data = <Tagged<WasmImportData>>::new();
            sbxcheck!(try_cast_tagged::<TrustedObject, TaggedHeapObject, Tagged<WasmImportData>, WasmImportData, CastTraitsWasmImportData, ()>(implicit_arg.deref(), &raw mut import_data) && WasmImportData::has_importing_instance_data(import_data.arrow()) && WasmImportData::importing_instance_data(import_data.arrow()).base.base.eq(trusted_instance_data.deref().base.base) && WasmImportData::sig(import_data.arrow()) == sig, c"TryCast<WasmImportData>(*implicit_arg, &import_data) && import_data->has_importing_instance_data() && import_data->importing_instance_data() == *trusted_instance_data && import_data->sig() == sig");
        }
        // TODO(14034): Create funcref RTTs lazily?
        let rtt = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::managed_object_maps(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                sig_id.base.index,
            )),
            isolate,
        );
        // Reuse the call target of the instance. In case of import wrappers, the
        // wrapper will automatically get tiered up together since it will use the
        // same CPT entry.
        let internal_function = Factory::new_wasm_internal_function(
            Isolate::factory(isolate),
            implicit_arg,
            function_index,
            Self::get_call_target(trusted_instance_data.arrow().arrow().arrow(), function_index as u32),
            sig,
        );
        let func_ref = Factory::new_wasm_func_ref(Isolate::factory(isolate), internal_function, rtt);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            Self::func_refs(trusted_instance_data.arrow().arrow().arrow()).arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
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
    pub unsafe fn try_get_external(this: *mut Self, result: *mut Tagged<JSFunction>) -> bool {
        if is_undefined(Self::external(this).base) {
            return false;
        }
        *result = cast::<
            TaggedUnion<Union<JSFunction, Undefined>>,
            Tagged<JSFunction>,
            JSFunction,
            Union<JSFunction, Undefined>,
        >(Self::external(this));
        true
    }

    pub unsafe fn get_or_create_external(internal: DirectHandle<Self>) -> DirectHandle<JSFunction> {
        let isolate = Isolate::Current();
        let mut existing_external = <Tagged<JSFunction>>::new();
        if Self::try_get_external(internal.arrow().arrow().arrow(), &raw mut existing_external) {
            return direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(existing_external, isolate);
        }
        // {this} can either be:
        // - a declared function, i.e. {implicit_arg()} is a WasmTrustedInstanceData,
        // - or an imported callable, i.e. {implicit_arg()} is a WasmImportData which
        //   refers to the importing instance.
        // It cannot be a C API function as for those, the external function is set at
        // creation.
        let instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
            Self::instance_data(internal.arrow().arrow().arrow()),
            isolate,
        );
        let function_index = Self::function_index(internal.arrow().arrow().arrow());
        let func_ref = DirectHandle::<WasmFuncRef>::with_object(
            cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::func_refs(instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                function_index as u32,
            )),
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
    pub unsafe fn get_wrapper(isolate: *mut Isolate, sig: *const CanonicalSig) -> DirectHandle<Code> {
        let entry = WasmExportWrapperCache::get(isolate, CanonicalSig::index(sig));
        if !entry.base.is_null() {
            return direct_handle_tagged::<Tagged<Code>, Code>(entry, isolate);
        }
        if can_use_generic_js_to_wasm_wrapper(sig) {
            if V8_FLAGS.stress_wasm_stack_switching.to_bool() {
                return DirectHandle::from_handle(Builtins::code_handle(
                    Isolate::builtins(isolate),
                    builtin::WasmStressSwitch,
                ));
            }
            return DirectHandle::from_handle(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::JSToWasmWrapper,
            ));
        }
        // Otherwise compile a wrapper.
        let compiled = JSToWasmWrapperCompilationUnit::compile_js_to_wasm_wrapper(isolate, sig);
        // This should have added an entry in the per-isolate cache.
        compiled
    }
}

impl WasmTrustedInstanceData {
    /// Get a raw pointer to the location where the given global is stored.
    pub unsafe fn get_global_storage(
        this: *mut Self,
        global: *const WasmGlobal,
        p2: *const DisallowGarbageCollection,
    ) -> usize {
        if (*global).mutability && (*global).imported {
            let buffer =
                cast::<TaggedObject, TaggedUnion<Union<ByteArray, FixedArray>>, Union<ByteArray, FixedArray>, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        Self::imported_mutable_globals_buffers(this).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        (*global).mutable_imported_global_index,
                    ),
                );
            let offset = FixedUInt32Array::get(
                Self::imported_mutable_globals_offsets(this).arrow(),
                (*global).mutable_imported_global_index,
            );
            return buffer.base.base.ptr().wrapping_add(offset as usize);
        }
        let buffer: usize = if (*global).type_.base.is_ref() {
            Self::tagged_globals_buffer(this).base.address()
        } else {
            Self::untagged_globals_buffer(this).base.address()
        };
        let offset: i32 = if (*global).type_.base.is_ref() {
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*(*global).index_in_buffer() as i32)
        } else {
            <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32)
        };
        buffer.wrapping_add(offset as usize)
    }

    /// Get the value of a global.
    pub unsafe fn get_global_value(this: *mut Self, isolate: *mut Isolate, global: *const WasmGlobal) -> WasmValue {
        let no_gc = DisallowGarbageCollection::new();
        let storage = Self::get_global_storage(this, global, &raw const no_gc);
        if (*global).type_.base.is_ref() {
            let value = DirectHandle::<Object>::with_object_object(CompressedObjectSlot::new(storage).load(), isolate);
            return {
                rt::local!(
                    v = WasmValue::construct_with_ref(
                        value,
                        WasmModule::canonical_type(Self::module(this), (*global).type_)
                    )
                );
                *v
            };
        }
        match (*global).type_.base.kind() {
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
                rt::local!(v = WasmValue::construct_from_simd128(read_unaligned_value_2::<Simd128>(storage)));
                *v
            }
            _ => unreachable!(),
        }
    }
}

impl WasmStruct {
    pub unsafe fn gc_safe_type(map: Tagged<Map>) -> *const CanonicalStructType {
        let raw =
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(Map::constructor_or_back_pointer(map.arrow()));
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = unchecked_cast_heap_object::<Tagged<WasmTypeInfo>>(raw);
        TypeCanonicalizer::lookup_struct(get_type_canonicalizer(), WasmTypeInfo::type_index(type_info.arrow()))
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
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        index: ModuleTypeIndex,
        map: DirectHandle<Map>,
        first_field: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        let module = WasmTrustedInstanceData::module(trusted_data.arrow().arrow().arrow());
        let type_ = WasmModule::type_(module, index);
        // TODO(jkummerow): Figure out support for shared objects.
        if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
            unimplemented!();
        }
        let described_index = WasmModule::canonical_type_id(module, (*type_).describes);
        let rtt_parent = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::managed_object_maps(trusted_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                (*type_).describes.base.index,
            )),
            isolate,
        );
        let context = DirectHandle::<NativeContext>::with_object(
            cast::<Tagged<NativeContext>, Tagged<NativeContext>, NativeContext, NativeContext>(
                WasmTrustedInstanceData::native_context(trusted_data.arrow().arrow().arrow()),
            ),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let num_supertypes = (*WasmModule::type_(module, (*type_).describes)).subtyping_depth as i32 + 1;
        let rtt = create_struct_map(isolate, described_index, rtt_parent, num_supertypes, context);
        Map::set_immediate_supertype_map(
            rtt.arrow().arrow().arrow(),
            rtt_parent.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if V8_FLAGS.wasm_js_interop.to_bool()
            && !HeapObject::is_smi_object(first_field.deref_object())
            && is_js_receiver_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                first_field.deref_object(),
            ))
        {
            let prototype = DirectHandle::<JSPrototype>::from_direct_handle_js_receiver(direct_handle_tagged::<
                Tagged<JSReceiver>,
                JSReceiver,
            >(
                cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(first_field.deref_object()),
                isolate,
            ));
            Map::set_prototype_isolate(isolate, rtt, prototype, true);
        }
        let descriptor = DirectHandle::<Self>::from_handle(Factory::new_wasm_struct_uninitialized(
            Isolate::factory(isolate),
            *(*type_).struct_type(),
            map,
            AllocationType::Old,
        ));
        // The struct's body is uninitialized. As soon as we return, callers will
        // take care of that. Until then, no allocations are allowed.
        Self::set_described_rtt(
            descriptor.arrow().arrow().arrow(),
            rtt.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_custom_descriptor(
            rtt.arrow().arrow().arrow(),
            descriptor.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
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
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        index: ModuleTypeIndex,
        map: DirectHandle<Map>,
        first_field: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        let module = WasmTrustedInstanceData::module(trusted_data.arrow().arrow().arrow());
        let type_ = WasmModule::type_(module, index);
        // TODO(jkummerow): Figure out support for shared objects.
        if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
            unimplemented!();
        }
        let described_index = WasmModule::canonical_type_id(module, (*type_).describes);
        let rtt_parent = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::managed_object_maps(trusted_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                (*type_).describes.base.index,
            )),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let described_type = WasmModule::type_(module, (*type_).describes);
        let num_supertypes = (*described_type).subtyping_depth as i32 + 1;
        let mut prototype = DirectHandle::<JSPrototype>::new();
        if V8_FLAGS.wasm_js_interop.to_bool()
            && !HeapObject::is_smi_object(first_field.deref_object())
            && is_js_receiver_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                first_field.deref_object(),
            ))
        {
            prototype = DirectHandle::<JSPrototype>::from_direct_handle_js_receiver(direct_handle_tagged::<
                Tagged<JSReceiver>,
                JSReceiver,
            >(
                cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(first_field.deref_object()),
                isolate,
            ));
            // Optimize {prototype} as prototype, so that {Map::set_prototype} below
            // won't allocate while trying to do that implicitly.
            if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref_3().base) {
                JSObject::optimize_as_prototype(
                    cast::<DirectHandle<JSPrototype>, DirectHandle<JSObject>, JSObject, JSPrototype>(prototype),
                    true,
                );
            }
        }
        let described_size: i32 = if TypeDefinition::is_descriptor(described_type) {
            Self::size(*(*described_type).struct_type())
        } else {
            WasmStruct::size(*(*described_type).struct_type())
        };
        let described_instance_type: InstanceType = if TypeDefinition::is_descriptor(described_type) {
            instance_types::WASM_CUSTOM_MAP_TYPE
        } else {
            instance_types::WASM_STRUCT_TYPE
        };
        let descriptor = DirectHandle::<Self>::from_handle(Factory::new_wasm_custom_map_uninitialized(
            Isolate::factory(isolate),
            *(*type_).struct_type(),
            described_index,
            described_size,
            described_instance_type,
            rtt_parent,
            num_supertypes,
            map,
        ));
        // TODO(manoskouk): If the above check is violated (i.e. we have shared custom
        // descriptors), remove it and add a publish guard:
        // SharedObjectConditionalSafePublishGuard publish_guard(*descriptor,
        //                                                       type.is_shared);
        if !prototype.is_null() {
            Map::set_prototype_isolate(
                isolate,
                DirectHandle::<Map>::from_direct_handle_wasm_custom_map(descriptor),
                prototype,
                true,
            );
        }
        descriptor
    }
}

pub unsafe fn get_field_value_impl(obj: *mut HeapObject, index: u32, header_size: i32) -> WasmValue {
    let type_ = TypeCanonicalizer::lookup_struct(
        get_type_canonicalizer(),
        WasmTypeInfo::type_index(Map::wasm_type_info(HeapObject::map(obj).arrow()).arrow()),
    );
    let field_type = CanonicalStructType::field(type_, index);
    let field_offset =
        header_size.wrapping_add(StructTypeBase::field_offset(type_ as *const StructTypeBase, index) as i32);
    let field_address = HeapObject::get_field_address(obj, field_offset);
    match field_type.base.kind() {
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
            rt::local!(v = WasmValue::construct_from_simd128(read_unaligned_value_2::<Simd128>(field_address)));
            *v
        }
        ValueKind::F16 => {
            rt::local!(
                v = WasmValue::construct_from_f32(fp16_ieee_to_fp32_value(read_unaligned_value::<u16>(field_address)))
            );
            *v
        }
        ValueKind::Ref | ValueKind::RefNull => {
            let ref_ = DirectHandle::<Object>::with_object_object(
                <TaggedField<Object>>::load_2::<TaggedObject>(TaggedHeapObject::from_heap_object(obj), field_offset),
                Isolate::Current(),
            );
            {
                rt::local!(v = WasmValue::construct_with_ref(ref_, field_type));
                *v
            }
        }
        ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
    }
}

// Atomic accesses to fields in descriptors require 8-byte alignment.
const _: () = assert!(WasmCustomMap::HEADER_SIZE % 8 == 0);

impl WasmStruct {
    pub unsafe fn get_field_value(this: *mut Self, index: u32) -> WasmValue {
        get_field_value_impl(&raw mut (*this).base.base.base, index, Self::HEADER_SIZE)
    }
}

rt::forward!(WasmStruct as GetFieldValue: get_field_value(this: *mut Self, index: u32) -> WasmValue = Self::get_field_value);

impl WasmCustomMap {
    pub unsafe fn get_field_value(this: *mut Self, index: u32) -> WasmValue {
        get_field_value_impl(&raw mut (*this).base.base, index, Self::HEADER_SIZE)
    }
}

rt::forward!(WasmCustomMap as GetFieldValue: get_field_value(this: *mut Self, index: u32) -> WasmValue = Self::get_field_value);

impl WasmCustomMap {
    /// Populates the {js_wrapper} slot with a suitable wrapper object.
    pub unsafe fn create_js_wrapper(
        isolate: *mut Isolate,
        wasm_custom_map: DirectHandle<Self>,
    ) -> DirectHandle<WasmCustomMapWrapper> {
        let shared =
            WasmTypeInfo::type_(Map::wasm_type_info(wasm_custom_map.arrow().arrow().arrow() as *const Map).arrow())
                .base
                .is_shared();
        // Create a fresh map because WasmCustomMaps are conceptually tied to
        // prototypes and shouldn't share their maps.
        let map_allocation: AllocationType =
            if *SharedFlag::to_bool(&raw const shared) { AllocationType::SharedMap } else { AllocationType::Map };
        let obj_allocation: AllocationType =
            if *SharedFlag::to_bool(&raw const shared) { AllocationType::SharedOld } else { AllocationType::Old };
        let meta_map = DirectHandle::<Map>::with_object(
            Context::meta_map(
                Self::native_context_for_wrapper(wasm_custom_map.arrow().arrow().arrow()).arrow() as *const Context
            ),
            isolate,
        );
        let num_properties: i32 = 0;
        let instance_size = WasmCustomMapWrapper::HEADER_SIZE;
        let map = Factory::new_map_with_meta_map(
            Isolate::factory(isolate),
            meta_map,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            num_properties,
            map_allocation,
        );
        let wrapper = DirectHandle::<WasmCustomMapWrapper>::from_handle(cast::<
            Handle<JSObject>,
            Handle<WasmCustomMapWrapper>,
            WasmCustomMapWrapper,
            JSObject,
        >(Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            map,
            obj_allocation,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
        )));
        WasmCustomMapWrapper::set_wrapped(
            wrapper.arrow().arrow().arrow(),
            wasm_custom_map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let maybe_prototype =
            Map::prototype(HeapObject::map(wasm_custom_map.arrow().arrow().arrow() as *const HeapObject).arrow());
        if !is_null(maybe_prototype.base) {
            Map::set_prototype(
                HeapObject::map(wrapper.arrow().arrow().arrow() as *const HeapObject).arrow(),
                maybe_prototype,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Map::set_is_extensible(HeapObject::map(wrapper.arrow().arrow().arrow() as *const HeapObject).arrow(), false);
        Self::set_js_wrapper(
            wasm_custom_map.arrow().arrow().arrow(),
            <TaggedUnion<Union<WasmCustomMapWrapper, Null>>>::from_tagged::<WasmCustomMapWrapper>(wrapper.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        wrapper
    }
}

impl WasmArray {
    pub unsafe fn get_element(this: *mut Self, index: u32) -> WasmValue {
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(HeapObject::map(&raw const (*this).base.base.base).arrow()).arrow(),
        );
        let element_offset = Self::element_offset(this, index) as i32;
        let element_address = HeapObject::field_address(&raw const (*this).base.base.base, element_offset as usize);
        match element_type.base.kind() {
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
                rt::local!(v = WasmValue::construct_from_simd128(read_unaligned_value_2::<Simd128>(element_address)));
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
                let ref_ = DirectHandle::<Object>::with_object_object(
                    <TaggedField<Object>>::load_2::<TaggedObject>(
                        TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                        element_offset,
                    ),
                    Isolate::Current(),
                );
                {
                    rt::local!(v = WasmValue::construct_with_ref(ref_, element_type));
                    *v
                }
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
        }
    }

    pub unsafe fn set_tagged_element(this: *mut Self, index: u32, value: DirectHandle<Object>, mode: WriteBarrierMode) {
        <TaggedField<Object>>::store_i32::<TaggedObject>(
            <Tagged<Self>>::from_ptr(this).base,
            Self::element_offset(this, index) as i32,
            value.deref_object(),
        );
        WriteBarrier::for_value_object(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            HeapObject::raw_maybe_weak_field(
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base).arrow(),
                Self::element_offset(this, index) as i32,
            ),
            value.deref_object(),
            mode,
        );
    }
}

impl WasmTagObject {
    pub unsafe fn make(
        isolate: *mut Isolate,
        sig: *const FunctionSig,
        type_index: CanonicalTypeIndex,
        tag: DirectHandle<HeapObject>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let tag_cons = DirectHandle::<JSFunction>::with_object(
            Context::wasm_tag_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let tag_object = new_wasm_js_object(isolate, maybe_map, tag_cons, AllocationType::Old);
        let tag_wrapper = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(tag_object);
        Self::set_canonical_type_index(tag_wrapper.arrow().arrow().arrow(), type_index.base.index as i32);
        Self::set_tag(
            tag_wrapper.arrow().arrow().arrow(),
            tag.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                tag_wrapper.arrow().arrow().arrow(),
                trusted_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(tag_wrapper.arrow().arrow().arrow());
        }
        tag_wrapper
    }

    /// Checks whether the given {sig} has the same parameter types as the
    /// serialized signature stored within this tag object.
    pub unsafe fn matches_signature(this: *mut Self, expected_index: CanonicalTypeIndex) -> bool {
        CanonicalTypeIndex { base: TypeIndex { index: Self::canonical_type_index(this) as u32 } }.eq(expected_index)
    }
}

impl WasmCapiFunction {
    /// TODO(clemensb): Remove this accessor.
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        WasmInternalFunction::sig(
            WasmFunctionData::internal(
                SharedFunctionInfo::wasm_capi_function_data(JSFunction::shared(this as *const JSFunction).arrow())
                    .arrow() as *const WasmFunctionData,
            )
            .arrow(),
        )
    }
}

impl WasmDispatchTableData {
    pub unsafe fn maybe_get_wrapper_handle(
        ret: *mut optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>,
        this: *const Self,
        index: i32,
    ) {
        let it = UnorderedMapWasmWrapperHandleSharedPtr::find(&raw const (*this).wrappers, &raw const index);
        if eq_hash_const_iterator::<i32, shared_ptr<WasmWrapperHandle>>(
            it,
            UnorderedMapWasmWrapperHandleSharedPtr::end(&raw const (*this).wrappers),
        ) {
            *ret =
                optional_2::<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = optional_2::<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>::from_v_2(
            (*it.arrow()).second,
        );
    }

    pub unsafe fn add(this: *mut Self, mut index: i32, mut wrapper_handle: shared_ptr<WasmWrapperHandle>) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        UnorderedMapWasmWrapperHandleSharedPtr::emplace::<
            *mut i32,
            *mut shared_ptr<WasmWrapperHandle>,
            *mut i32,
            shared_ptr<WasmWrapperHandle>,
            *mut i32,
            *mut shared_ptr<WasmWrapperHandle>,
        >(&raw mut (*this).wrappers, &raw mut index, &raw mut wrapper_handle);
    }

    pub unsafe fn remove(this: *mut Self, index: i32) {
        UnorderedMapWasmWrapperHandleSharedPtr::erase_k(&raw mut (*this).wrappers, &raw const index);
    }
}

pub unsafe fn set_for_non_wrapper_wasm_dispatch_table(
    dispatch_table: Tagged<WasmDispatchTable>,
    index: i32,
    implicit_arg: Tagged<WasmTrustedInstanceData>,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, WasmDispatchTable::length(dispatch_table.arrow()) as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::offset_of(index);
    if !FlagValues::WASM_JITLESS.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            WasmDispatchTableData::remove(WasmDispatchTable::offheap_data(dispatch_table.arrow()), index);
        }
        HeapObject::write_field::<u32>(
            dispatch_table.arrow() as *const HeapObject,
            offset as usize + WasmDispatchTable::TARGET_BIAS,
            call_target.value(),
        );
    }
    TrustedObject::write_protected_pointer_field(
        dispatch_table.arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<Tagged<WasmTrustedInstanceData>, Tagged<TrustedObject>, TrustedObject, WasmTrustedInstanceData>(
            implicit_arg,
        ),
    );
    WriteBarrier::for_value::<WasmTrustedInstanceData>(
        dispatch_table.base,
        HeapObject::raw_maybe_weak_field(
            dispatch_table.arrow() as *const HeapObject,
            offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        ),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    HeapObject::write_field::<u32>(
        dispatch_table.arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::SIG_BIAS),
        sig_id.base.index,
    );
}

pub unsafe fn set_for_non_wrapper_wasm_dispatch_table_for_imports(
    dispatch_table: Tagged<WasmDispatchTableForImports>,
    index: i32,
    implicit_arg: Tagged<WasmTrustedInstanceData>,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, WasmDispatchTableForImports::length(dispatch_table.arrow()) as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::offset_of(index);
    if !FlagValues::WASM_JITLESS.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            WasmDispatchTableData::remove(WasmDispatchTableForImports::offheap_data(dispatch_table.arrow()), index);
        }
        HeapObject::write_field::<u32>(
            dispatch_table.arrow() as *const HeapObject,
            offset as usize + WasmDispatchTableForImports::TARGET_BIAS,
            call_target.value(),
        );
    }
    TrustedObject::write_protected_pointer_field(
        dispatch_table.arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<Tagged<WasmTrustedInstanceData>, Tagged<TrustedObject>, TrustedObject, WasmTrustedInstanceData>(
            implicit_arg,
        ),
    );
    WriteBarrier::for_value::<WasmTrustedInstanceData>(
        dispatch_table.base,
        HeapObject::raw_maybe_weak_field(
            dispatch_table.arrow() as *const HeapObject,
            offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
        ),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
}

impl WasmDispatchTable {
    /// Set an entry for indirect calls that don't go to a WasmToJS wrapper.
    /// Wrappers are special since we own the CPT entries for the wrappers.
    /// {implicit_arg} has to be a WasmTrustedInstanceData.
    pub unsafe fn set_for_non_wrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged<WasmTrustedInstanceData>,
        call_target: WasmCodePointer,
        sig_id: CanonicalTypeIndex,
        new_or_existing: NewOrExistingEntry,
    ) {
        set_for_non_wrapper_wasm_dispatch_table(
            <Tagged<Self>>::from_ptr(this),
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
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged<WasmTrustedInstanceData>,
        call_target: WasmCodePointer,
        new_or_existing: NewOrExistingEntry,
    ) {
        set_for_non_wrapper_wasm_dispatch_table_for_imports(
            <Tagged<Self>>::from_ptr(this),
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
    let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
    sbxcheck!(
        FlagValues::WASM_JITLESS.to_bool()
            || !WasmWrapperHandle::has_code(wrapper_handle.arrow())
            || !WasmCode::is_dying(WasmWrapperHandle::code(wrapper_handle.arrow())),
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    sbxcheck_bounds!(index as u32, WasmDispatchTable::length(dispatch_table.arrow()) as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::offset_of(index);
    TrustedObject::write_protected_pointer_field(
        dispatch_table.arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<Tagged<WasmImportData>, Tagged<TrustedObject>, TrustedObject, WasmImportData>(implicit_arg),
    );
    WriteBarrier::for_value::<WasmImportData>(
        dispatch_table.base,
        HeapObject::raw_maybe_weak_field(
            dispatch_table.arrow() as *const HeapObject,
            offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        ),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if !FlagValues::WASM_JITLESS.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            WasmDispatchTableData::remove(WasmDispatchTable::offheap_data(dispatch_table.arrow()), index);
        }
        HeapObject::write_field::<u32>(
            dispatch_table.arrow() as *const HeapObject,
            offset as usize + WasmDispatchTable::TARGET_BIAS,
            WasmWrapperHandle::code_pointer(wrapper_handle.arrow()).value(),
        );
        WasmDispatchTableData::add(
            WasmDispatchTable::offheap_data(dispatch_table.arrow()),
            index,
            <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
        );
    }
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    HeapObject::write_field::<u32>(
        dispatch_table.arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::SIG_BIAS),
        sig_id.base.index,
    );
}

pub unsafe fn set_for_wrapper_wasm_dispatch_table_for_imports(
    dispatch_table: Tagged<WasmDispatchTableForImports>,
    index: i32,
    implicit_arg: Tagged<WasmImportData>,
    mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    sig_id: CanonicalTypeIndex,
    new_or_existing: NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
    sbxcheck!(
        FlagValues::WASM_JITLESS.to_bool()
            || !WasmWrapperHandle::has_code(wrapper_handle.arrow())
            || !WasmCode::is_dying(WasmWrapperHandle::code(wrapper_handle.arrow())),
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    sbxcheck_bounds!(index as u32, WasmDispatchTableForImports::length(dispatch_table.arrow()) as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::offset_of(index);
    TrustedObject::write_protected_pointer_field(
        dispatch_table.arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
        trusted_cast::<Tagged<WasmImportData>, Tagged<TrustedObject>, TrustedObject, WasmImportData>(implicit_arg),
    );
    WriteBarrier::for_value::<WasmImportData>(
        dispatch_table.base,
        HeapObject::raw_maybe_weak_field(
            dispatch_table.arrow() as *const HeapObject,
            offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
        ),
        implicit_arg,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if !FlagValues::WASM_JITLESS.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            WasmDispatchTableData::remove(WasmDispatchTableForImports::offheap_data(dispatch_table.arrow()), index);
        }
        HeapObject::write_field::<u32>(
            dispatch_table.arrow() as *const HeapObject,
            offset as usize + WasmDispatchTableForImports::TARGET_BIAS,
            WasmWrapperHandle::code_pointer(wrapper_handle.arrow()).value(),
        );
        WasmDispatchTableData::add(
            WasmDispatchTableForImports::offheap_data(dispatch_table.arrow()),
            index,
            <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
        );
    }
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
}

impl WasmDispatchTable {
    /// Set an entry for indirect calls to a WasmToJS wrapper.
    pub unsafe fn set_for_wrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged<WasmImportData>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
        sig_id: CanonicalTypeIndex,
        new_or_existing: NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        set_for_wrapper_wasm_dispatch_table(
            <Tagged<Self>>::from_ptr(this),
            index,
            implicit_arg,
            <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    /// Set an entry for indirect calls to a WasmToJS wrapper.
    pub unsafe fn set_for_wrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged<WasmImportData>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
        new_or_existing: NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        set_for_wrapper_wasm_dispatch_table_for_imports(
            <Tagged<Self>>::from_ptr(this),
            index,
            implicit_arg,
            <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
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
    sbxcheck_bounds!(index as u32, WasmDispatchTable::length(dispatch_table.arrow()) as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::offset_of(index);
    // When clearing an existing entry, we must update the refcount of any
    // wrappers. When clear-initializing new entries, we must not read
    // uninitialized memory.
    if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
        WasmDispatchTableData::remove(WasmDispatchTable::offheap_data(dispatch_table.arrow()), index);
    }
    TrustedObject::clear_protected_pointer_field(
        dispatch_table.arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
    );
    HeapObject::write_field::<u32>(
        dispatch_table.arrow() as *const HeapObject,
        offset as usize + WasmDispatchTable::TARGET_BIAS,
        INVALID_WASM_CODE_POINTER.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
    HeapObject::write_field::<i32>(
        dispatch_table.arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::SIG_BIAS),
        -1,
    );
}

pub unsafe fn dispatch_table_clear_wasm_dispatch_table_for_imports(
    dispatch_table: Tagged<WasmDispatchTableForImports>,
    index: i32,
    new_or_existing: NewOrExistingEntry,
) {
    sbxcheck_bounds!(index as u32, WasmDispatchTableForImports::length(dispatch_table.arrow()) as u32, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::offset_of(index);
    // When clearing an existing entry, we must update the refcount of any
    // wrappers. When clear-initializing new entries, we must not read
    // uninitialized memory.
    if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
        WasmDispatchTableData::remove(WasmDispatchTableForImports::offheap_data(dispatch_table.arrow()), index);
    }
    TrustedObject::clear_protected_pointer_field(
        dispatch_table.arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
    );
    HeapObject::write_field::<u32>(
        dispatch_table.arrow() as *const HeapObject,
        offset as usize + WasmDispatchTableForImports::TARGET_BIAS,
        INVALID_WASM_CODE_POINTER.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no SIG_BIAS).
}

impl WasmDispatchTable {
    pub unsafe fn clear(this: *mut Self, index: i32, new_or_existing: NewOrExistingEntry) {
        if matches!(new_or_existing, NewOrExistingEntry::ExistingEntry) {
            sbxcheck!(Self::table_type(this).base.is_nullable(), c"table_type().is_nullable()");
        }
        dispatch_table_clear_wasm_dispatch_table(<Tagged<Self>>::from_ptr(this), index, new_or_existing);
    }
}

impl WasmDispatchTableForImports {
    pub unsafe fn clear(this: *mut Self, index: i32, new_or_existing: NewOrExistingEntry) {
        dispatch_table_clear_wasm_dispatch_table_for_imports(<Tagged<Self>>::from_ptr(this), index, new_or_existing);
    }

    pub unsafe fn maybe_get_wrapper_handle(
        ret: *mut optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>,
        this: *mut Self,
        index: i32,
    ) {
        WasmDispatchTableData::maybe_get_wrapper_handle(ret, Self::offheap_data(this), index);
    }
}

impl WasmDispatchTable {
    pub unsafe fn add_use(
        isolate: *mut Isolate,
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
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<Self>,
    ) -> Tagged<ProtectedWeakFixedArray> {
        let mut uses = Self::protected_uses(dispatch_table.arrow().arrow().arrow());
        let capacity = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            uses.arrow() as *const TrustedFixedArrayBase
        ));
        if capacity == 0 {
            let initial_length: u32 = 3; // 1 slot + 1 pair.
            let new_uses = DirectHandle::<ProtectedWeakFixedArray>::from_handle(
                FactoryBase::<Factory>::new_protected_weak_fixed_array::<Isolate, Heap>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    initial_length,
                ),
            );
            set_used_length(new_uses.deref(), RESERVED_SLOT_OFFSET);
            Self::set_protected_uses(
                dispatch_table.arrow().arrow().arrow(),
                new_uses.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return new_uses.deref();
        }
        let int_used_length = get_used_length(uses);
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
                if TaggedArrayBaseProtectedWeakFixedArray::get(
                    uses.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i,
                )
                .base
                .is_cleared_weak()
                {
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
        let uses_handle = DirectHandle::<ProtectedWeakFixedArray>::with_object(uses, isolate);
        uses = <Tagged<ProtectedWeakFixedArray>>::new();
        let old_entries = capacity >> 1; // Two slots per entry.
        let new_entries = (old_entries + 1).max(old_entries + (old_entries >> 1));
        let new_capacity = new_entries.wrapping_mul(2).wrapping_add(RESERVED_SLOT_OFFSET as u32);
        let new_uses = DirectHandle::<ProtectedWeakFixedArray>::from_handle(
            FactoryBase::<Factory>::new_protected_weak_fixed_array::<Isolate, Heap>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_capacity,
            ),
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
                if TaggedArrayBaseProtectedWeakFixedArray::get(
                    uses.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i,
                )
                .base
                .is_cleared_weak()
                {
                    break 'next;
                }
                copy_entry(new_uses.deref(), write_cursor as i32, uses, i as i32);
                write_cursor = write_cursor.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        set_used_length(new_uses.deref(), write_cursor as i32);
        Self::set_protected_uses(
            dispatch_table.arrow().arrow().arrow(),
            new_uses.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        new_uses.deref()
    }

    pub unsafe fn grow(isolate: *mut Isolate, old_table: DirectHandle<Self>, new_length: u32) -> DirectHandle<Self> {
        let old_length = Self::length(old_table.arrow().arrow().arrow()) as u32;
        // This method should only be called if we actually grow. For sandbox
        // purposes we also want to ensure tables can never shrink below their
        // static minimum size.
        let _cmp = cmp_lt_impl_lhs_u32_u32(old_length, new_length);
        rt::check!(_cmp, v8_fatal, c"old_length < new_length");
        // We should never try to grow the empty dispatch table; it has a too generic
        // type.
        sbxcheck!(
            !old_table.is_identical_to::<Self>(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate))),
            c"!old_table.is_identical_to( isolate->factory()->empty_wasm_dispatch_table())"
        );
        let old_capacity = Self::capacity(old_table.arrow().arrow().arrow()) as u32;
        // Catch possible corruption. {new_length} is computed from untrusted data.
        sbxcheck_le!(new_length, max_table_size(), c"new_length <= wasm::max_table_size()");
        // {old_length} and {old_capacity} are read from trusted space, so we trust
        // them. The DCHECKs give fuzzers a chance to catch potential bugs.
        if new_length < old_capacity {
            release_store_i32(
                HeapObject::ptr(old_table.arrow().arrow().arrow() as *const HeapObject)
                    .wrapping_add(Self::LENGTH_OFFSET)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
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
        check_le_3!(min_grow, max_grow, c"min_grow <= max_grow");
        // Grow by old capacity, and at least by 8. Clamp to min_grow and max_grow.
        let exponential_grow = old_capacity.max(8);
        let grow = *clamp::<u32>(&raw const exponential_grow, &raw const min_grow, &raw const max_grow);
        let new_capacity = old_capacity.wrapping_add(grow);
        let new_table = Factory::new_wasm_dispatch_table(
            Isolate::factory(isolate),
            new_capacity as i32,
            Self::table_type(old_table.arrow().arrow().arrow()),
        );
        // Writing non-atomically is fine here because this is a freshly allocated
        // object.
        HeapObject::write_field::<i32>(
            new_table.arrow().arrow().arrow() as *const HeapObject,
            Self::LENGTH_OFFSET,
            new_length as i32,
        );
        for i in 0..old_length {
            let call_target = Self::target(old_table.arrow().arrow().arrow(), i as i32);
            let implicit_arg = Self::implicit_arg(old_table.arrow().arrow().arrow(), i as i32);
            if implicit_arg.base.eq(Smi::zero().base) {
                dispatch_table_clear_wasm_dispatch_table(new_table.deref(), i as i32, NewOrExistingEntry::NewEntry);
                continue;
            }
            let offset = Self::offset_of(i as i32);
            if !FlagValues::WASM_JITLESS.to_bool() {
                HeapObject::write_field::<u32>(
                    new_table.arrow().arrow().arrow() as *const HeapObject,
                    offset as usize + Self::TARGET_BIAS,
                    call_target.value(),
                );
            }
            TrustedObject::write_protected_pointer_field(
                new_table.arrow().arrow().arrow() as *mut TrustedObject,
                offset.wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
                trusted_cast::<TaggedObject, Tagged<TrustedObject>, TrustedObject, Object>(implicit_arg),
            );
            WriteBarrier::for_value_object(
                new_table.deref().base,
                HeapObject::raw_maybe_weak_field(
                    new_table.deref().arrow() as *const HeapObject,
                    offset.wrapping_add(Self::IMPLICIT_ARG_BIAS as i32),
                ),
                implicit_arg,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            HeapObject::write_field::<u32>(
                new_table.arrow().arrow().arrow() as *const HeapObject,
                (offset as usize).wrapping_add(Self::SIG_BIAS),
                Self::sig(old_table.arrow().arrow().arrow(), i as i32).base.index,
            );
        }
        if Self::has_protected_offheap_data(old_table.arrow().arrow().arrow()) {
            UnorderedMapWasmWrapperHandleSharedPtr::assign_move(
                &raw mut (*Self::offheap_data(new_table.arrow().arrow().arrow())).wrappers,
                &raw mut (*Self::offheap_data(old_table.arrow().arrow().arrow())).wrappers,
            );
        }
        // Update users.
        let uses = Self::protected_uses(old_table.arrow().arrow().arrow());
        Self::set_protected_uses(new_table.arrow().arrow().arrow(), uses, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let used_length = get_used_length(uses);
        let mut i = RESERVED_SLOT_OFFSET;
        while i < used_length {
            'next: {
                if TaggedArrayBaseProtectedWeakFixedArray::get(
                    uses.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i as u32,
                )
                .base
                .is_cleared_weak()
                {
                    break 'next;
                }
                let instance = get_instance(uses, i);
                let table_index = get_table_index(uses, i);
                TaggedArrayBaseProtectedFixedArray::set_value(
                    WasmTrustedInstanceData::dispatch_tables(instance.arrow()).arrow()
                        as *mut TaggedArrayBaseProtectedFixedArray,
                    table_index as u32,
                    TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<Self>(new_table.deref()),
                    DEFAULT_MODE,
                );
                if table_index == 0 {
                    WasmTrustedInstanceData::set_dispatch_table0(
                        instance.arrow(),
                        new_table.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        // Make the old table inaccessible to avoid dangling uses via in-sandbox
        // corruption.
        ExposedTrustedObject::unpublish(
            old_table.arrow().arrow().arrow() as *mut ExposedTrustedObject,
            IsolateForSandbox::new::<Isolate>(isolate),
        );
        // As an additional layer of defense against stale pointers from other
        // trusted objects, we also clear the old table.
        Self::set_protected_uses(
            old_table.arrow().arrow().arrow(),
            Factory::empty_protected_weak_fixed_array(Isolate::factory(isolate)).deref(),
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
    pub unsafe fn matches_signature(this: *const Self, other_canonical_sig_index: CanonicalTypeIndex) -> bool {
        let sig = WasmInternalFunction::sig(
            WasmFunctionData::internal(
                SharedFunctionInfo::wasm_capi_function_data(JSFunction::shared(this as *const JSFunction).arrow())
                    .arrow() as *const WasmFunctionData,
            )
            .arrow(),
        );
        // TODO(14034): Check for subtyping instead if C API functions can define
        // signature supertype.
        CanonicalSig::index(sig).eq(other_canonical_sig_index)
    }
}

impl WasmExceptionPackage {
    pub unsafe fn make(
        isolate: *mut Isolate,
        exception_tag: DirectHandle<WasmExceptionTag>,
        size: i32,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let values = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        Self::make_fixed_array(isolate, exception_tag, values, maybe_map)
    }

    pub unsafe fn make_fixed_array(
        isolate: *mut Isolate,
        exception_tag: DirectHandle<WasmExceptionTag>,
        values: DirectHandle<FixedArray>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let exception_cons = DirectHandle::<JSFunction>::with_object(
            Context::wasm_exception_constructor(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let exception = new_wasm_js_object(isolate, maybe_map, exception_cons, AllocationType::Young);
        JSObject::in_object_property_put_at_index(
            exception.arrow().arrow().arrow(),
            Self::TAG_INDEX as i32,
            TaggedObject::from_tagged_impl(exception_tag.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSObject::in_object_property_put_at_index(
            exception.arrow().arrow().arrow(),
            Self::VALUES_INDEX as i32,
            TaggedObject::from_tagged_impl(values.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(exception)
    }

    /// The below getters return {undefined} in case the given exception package
    /// does not carry the requested values (i.e. is of a different type).
    pub unsafe fn get_exception_tag(
        isolate: *mut Isolate,
        exception_package: DirectHandle<Self>,
    ) -> DirectHandle<Object> {
        let mut tag = DirectHandle::<Object>::new();
        if JSReceiver::get_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_wasm_exception_package(exception_package),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_exception_tag_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to_handle_direct_handle(&raw mut tag)
        {
            return tag;
        }
        DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn get_exception_values(
        isolate: *mut Isolate,
        exception_package: DirectHandle<Self>,
    ) -> DirectHandle<Object> {
        let mut values = DirectHandle::<Object>::new();
        if JSReceiver::get_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_wasm_exception_package(exception_package),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_exception_values_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to_handle_direct_handle(&raw mut values)
        {
            return values;
        }
        DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }
}

pub unsafe fn encode_i32_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: *mut u32,
    value: u32,
) {
    <TaggedArrayBase<FixedArray, Object>>::set(
        encoded_values.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        {
            let v = *encoded_index;
            *encoded_index = v.wrapping_add(1);
            v
        },
        Smi::from_int((value >> 16) as i32),
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        encoded_values.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        {
            let v = *encoded_index;
            *encoded_index = v.wrapping_add(1);
            v
        },
        Smi::from_int((value & 0xffff) as i32),
    );
}

pub unsafe fn encode_i64_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: *mut u32,
    value: usize,
) {
    encode_i32_exception_value(encoded_values, encoded_index, (value >> 32) as u32);
    encode_i32_exception_value(encoded_values, encoded_index, value as u32);
}

pub unsafe fn decode_i32_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: *mut u32,
    value: *mut u32,
) {
    let msb = cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
        encoded_values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
        {
            let v = *encoded_index;
            *encoded_index = v.wrapping_add(1);
            v
        },
    ))
    .value() as u32;
    let lsb = cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
        encoded_values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
        {
            let v = *encoded_index;
            *encoded_index = v.wrapping_add(1);
            v
        },
    ))
    .value() as u32;
    *value = (msb << 16) | (lsb & 0xffff);
}

pub unsafe fn decode_i64_exception_value(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: *mut u32,
    value: *mut usize,
) {
    let mut lsb: u32 = 0;
    let mut msb: u32 = 0;
    decode_i32_exception_value(encoded_values, encoded_index, &raw mut msb);
    decode_i32_exception_value(encoded_values, encoded_index, &raw mut lsb);
    *value = ((msb as usize) << 32) | lsb as usize;
}

pub unsafe fn use_generic_wasm_to_js_wrapper(kind: ImportCallKind, sig: *const CanonicalSig, suspend: Suspend) -> bool {
    if !matches!(kind, ImportCallKind::JSFunction) {
        return false;
    }
    if !matches!(suspend, Suspend::NoSuspend) {
        return false;
    }
    V8_FLAGS.wasm_generic_wrapper.to_bool()
}

impl WasmExceptionPackage {
    /// Determines the size of the array holding all encoded exception values.
    pub unsafe fn get_encoded_size_wasm_module(module: *const WasmModule, tag: *const WasmTag) -> u32 {
        let index = WasmModule::canonical_sig_id(module, (*tag).sig_index);
        let csig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), index);
        Self::get_encoded_size(csig)
    }

    pub unsafe fn get_encoded_size(sig: *const CanonicalSig) -> u32 {
        let mut encoded_size: u32 = 0;
        for i in 0..Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) {
            match Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i).base.kind()
            {
                ValueKind::I32 | ValueKind::F32 => {
                    encoded_size = encoded_size.wrapping_add(2);
                }
                ValueKind::I64 | ValueKind::F64 => {
                    encoded_size = encoded_size.wrapping_add(4);
                }
                ValueKind::S128 => {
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
        let js_function = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(object);
        let isolate = get_current_isolate_for_sandbox();
        let code = JSFunction::code(js_function.arrow(), isolate);
        // V8_ENABLE_DRUMBRAKE
        if !matches!(Code::kind(code.arrow()), CodeKind::JS_TO_WASM_FUNCTION)
            && Code::builtin_id(code.arrow()) != builtin::JSToWasmWrapper
            && Code::builtin_id(code.arrow()) != builtin::WasmStressSwitch
        {
            return false;
        }
        let mut function_data = <Tagged<WasmExportedFunctionData>>::new();
        let has_function_data = try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<WasmExportedFunctionData>,
            WasmExportedFunctionData,
            CastTraitsWasmExportedFunctionData,
            (),
        >(
            SharedFunctionInfo::get_trusted_data(JSFunction::shared(js_function.arrow()).arrow(), isolate),
            &raw mut function_data,
        );
        sbxcheck!(has_function_data, c"has_function_data");
        !WasmExportedFunctionData::is_promising(function_data.arrow())
    }
}

impl WasmCapiFunction {
    pub unsafe fn is_wasm_capi_function(object: TaggedObject) -> bool {
        if !is_js_function(object) {
            return false;
        }
        let js_function = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(object);
        // TODO(jkummerow): Enable this when there is a JavaScript wrapper
        // able to call this function.
        // if (js_function->code()->kind() != CodeKind::WASM_TO_CAPI_FUNCTION) {
        //   return false;
        // }
        // DCHECK(js_function->shared()->has_wasm_capi_function_data(
        //        get_current_isolate_for_sandbox()));
        // return true;
        SharedFunctionInfo::has_wasm_capi_function_data(
            JSFunction::shared(js_function.arrow()).arrow(),
            get_current_isolate_for_sandbox(),
        )
    }

    pub unsafe fn make(
        isolate: *mut Isolate,
        mut call_target: usize,
        embedder_data: DirectHandle<CppGCManagedBase>,
        sig: *const CanonicalSig,
    ) -> DirectHandle<Self> {
        // TODO(jkummerow): Install a JavaScript wrapper. For now, calling
        // these functions directly is unsupported; they can only be called
        // from Wasm code.

        // To support simulator builds, we potentially have to redirect the
        // call target (which is an address pointing into the C++ binary).
        call_target = ExternalReference::address(&ExternalReference::create_usize(
            call_target,
            ExternalReferenceType::BUILTIN_CALL,
        ));
        let rtt = DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::wasm_func_ref_map::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let fun_data =
            Factory::new_wasm_capi_function_data(Isolate::factory(isolate), call_target, embedder_data, rtt, sig);
        let shared = Factory::new_shared_function_info_for_wasm_capi_function(Isolate::factory(isolate), fun_data);
        let result: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared,
                    DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate))
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_code(
                t,
                DirectHandle::<Code>::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal)),
            )))
        };
        WasmInternalFunction::set_external(
            WasmFunctionData::internal(fun_data.arrow().arrow().arrow() as *const WasmFunctionData).arrow(),
            <TaggedUnion<Union<JSFunction, Undefined>>>::from_tagged::<JSFunction>(result.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cast::<DirectHandle<JSFunction>, DirectHandle<Self>, Self, JSFunction>(result)
    }
}

pub unsafe fn create_js_function_for_wasm_wrapper(
    isolate: *mut Isolate,
    instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_ref: DirectHandle<WasmFuncRef>,
    internal_function: DirectHandle<WasmInternalFunction>,
    arity: i32,
    wrapper: DirectHandle<Code>,
    func_index: i32,
    promise: Promise,
) -> DirectHandle<JSFunction> {
    let factory = Isolate::factory(isolate);
    let function_data = Factory::new_wasm_exported_function_data(
        factory,
        instance_data,
        func_ref,
        internal_function,
        V8_FLAGS.wasm_wrapper_tiering_budget.to_i32(),
        promise,
    );
    let name = DirectHandle::<String>::from_handle(Factory::size_to_string(factory, func_index as usize, true));
    let shared =
        Factory::new_shared_function_info_for_wasm_exported_function(factory, name, function_data, arity, ADAPT);
    let function_map = DirectHandle::<Map>::from_handle(Isolate::wasm_exported_function_map(isolate));
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let js_function: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                shared,
                DirectHandle::<Context>::from_direct_handle_native_context(context)
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_code(
            JSFunctionBuilder::set_map(t, function_map),
            wrapper,
        )))
    };
    // According to the spec, exported and promising functions should not have a
    // [[Construct]] method.
    if WasmTrustedInstanceData::has_instance_object(instance_data.arrow().arrow().arrow()) {
        SharedFunctionInfo::set_script(
            shared.arrow().arrow().arrow(),
            WasmModuleObject::script(
                WasmTrustedInstanceData::module_object(instance_data.arrow().arrow().arrow()).arrow(),
            )
            .base,
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    } else {
        SharedFunctionInfo::set_script(
            shared.arrow().arrow().arrow(),
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base,
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    js_function
}

impl WasmExportedFunction {
    pub unsafe fn make(
        isolate: *mut Isolate,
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
        WasmInternalFunction::set_external(
            internal_function.arrow().arrow().arrow(),
            <TaggedUnion<Union<JSFunction, Undefined>>>::from_tagged::<JSFunction>(js_function.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cast::<DirectHandle<JSFunction>, DirectHandle<Self>, Self, JSFunction>(js_function)
    }
}

/// Creates a JS wrapper function for `WebAssembly.promising(wasm_fn)`. Unlike
/// `WasmExportedFunction`, the returned function is a plain JS function rather
/// than a WebAssembly Exported Function.
pub unsafe fn new_promising_wasm_function(
    isolate: *mut Isolate,
    data: DirectHandle<WasmExportedFunctionData>,
) -> DirectHandle<JSFunction> {
    let instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        WasmExportedFunctionData::instance_data(data.arrow().arrow().arrow()),
        isolate,
    );
    let func_ref = DirectHandle::<WasmFuncRef>::with_object(
        WasmFunctionData::func_ref(data.arrow().arrow().arrow() as *const WasmFunctionData),
        isolate,
    );
    let internal_function = DirectHandle::<WasmInternalFunction>::with_object(
        WasmFunctionData::internal(data.arrow().arrow().arrow() as *const WasmFunctionData),
        isolate,
    );
    let sig = WasmInternalFunction::sig(internal_function.arrow().arrow().arrow());
    let wrapper: DirectHandle<Code> = if is_js_compatible_signature(sig) {
        DirectHandle::<Code>::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::WasmPromising))
    } else {
        WasmExportedFunction::get_wrapper(isolate, sig)
    };
    create_js_function_for_wasm_wrapper(
        isolate,
        instance_data,
        func_ref,
        internal_function,
        Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32,
        wrapper,
        WasmExportedFunctionData::function_index(data.arrow().arrow().arrow()),
        Promise::Promise,
    )
}

impl WasmExportedFunction {
    /// Return a null-terminated string with the debug name in the form
    /// 'js-to-wasm:<sig>'.
    pub unsafe fn get_debug_name(sig: *const CanonicalSig) -> UniquePtrArray_2<[i8; 0], *mut i8> {
        // prefix + parameters + delimiter + returns + zero byte
        let len: usize = 11usize
            .wrapping_add(Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>).size())
            .wrapping_add(2);
        let mut buffer = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::make(&raw mut buffer, len);
        let _buffer = rt::guard(&raw mut buffer);
        rt::memcpy_inline(
            <UniqueArray<i8>>::begin(&raw const buffer) as *mut rt::c_void,
            GET_DEBUG_NAME_PREFIX.p() as *const rt::c_void,
            11usize,
        );
        print_signature(
            Vector::<i8>::from_span(<UniqueArray<i8>>::subspan(&raw const buffer, 11, DYNAMIC_EXTENT)),
            sig,
            b':' as i8,
        );
        <UniqueArray<i8>>::release_data(&raw mut buffer)
    }
}

pub static GET_DEBUG_NAME_PREFIX: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"js-to-wasm:"));

pub unsafe fn create_struct_map(
    isolate: *mut Isolate,
    struct_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
    opt_native_context: DirectHandle<NativeContext>,
) -> DirectHandle<Map> {
    let type_ = TypeCanonicalizer::lookup_struct(get_type_canonicalizer(), struct_index);
    let shared = TypeCanonicalizer::is_shared(get_type_canonicalizer(), struct_index);
    let inobject_properties: i32 = 0;
    // We have to use the variable size sentinel because the instance size
    // stored directly in a Map is capped at 255 pointer sizes.
    let map_instance_size = VARIABLE_SIZE_SENTINEL;
    let real_instance_size: i32;
    let instance_type: InstanceType;
    if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) && V8_FLAGS.wasm_merged_descriptors.to_bool() {
        instance_type = instance_types::WASM_CUSTOM_MAP_TYPE;
        real_instance_size = WasmCustomMap::size_canonical_struct_type(type_);
    } else {
        instance_type = instance_types::WASM_STRUCT_TYPE;
        real_instance_size = WasmStruct::size_canonical_struct_type(type_);
    }
    // TODO(jkummerow): If NO_ELEMENTS were supported, we could use that here.
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = WASM_BOTTOM.base.to_canonical_value_type();
    // If we had a CanonicalHeapType, we could use that here.
    let heaptype = CanonicalValueType::ref_(struct_index, shared, RefTypeKind::Struct);
    let type_info = Factory::new_wasm_type_info(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        opt_rtt_parent,
        num_supertypes,
        shared,
    );
    // TODO(manoskouk): Combine `shared` with contextful maps.
    let map: DirectHandle<Map> = if *SharedFlag::to_bool(&raw const shared) {
        Factory::new_map_with_meta_map(
            Isolate::factory(isolate),
            DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::meta_map::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::SharedMap,
        )
    } else if opt_native_context.is_null() {
        DirectHandle::<Map>::from_handle(Factory::new_contextless_map(
            Isolate::factory(isolate),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::Map,
        ))
    } else {
        Factory::new_contextful_map_native_context(
            Isolate::factory(isolate),
            opt_native_context,
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::Map,
        )
    };
    let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.deref().base, shared));
    Map::set_wasm_type_info(map.arrow().arrow().arrow(), type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    Map::set_is_extensible(map.arrow().arrow().arrow(), false);
    WasmStruct::encode_instance_size_in_map(real_instance_size, map.deref());
    map
}

pub unsafe fn create_array_map(
    isolate: *mut Isolate,
    array_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
) -> DirectHandle<Map> {
    let type_ = TypeCanonicalizer::lookup_array(get_type_canonicalizer(), array_index);
    let element_type = (*type_).element_type();
    let shared = TypeCanonicalizer::is_shared(get_type_canonicalizer(), array_index);
    let inobject_properties: i32 = 0;
    let map_instance_size = VARIABLE_SIZE_SENTINEL;
    let instance_type = instance_types::WASM_ARRAY_TYPE;
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let heaptype = CanonicalValueType::ref_(array_index, shared, RefTypeKind::Array);
    let type_info = Factory::new_wasm_type_info(
        Isolate::factory(isolate),
        heaptype,
        element_type,
        opt_rtt_parent,
        num_supertypes,
        shared,
    );
    let map: DirectHandle<Map> = if *SharedFlag::to_bool(&raw const shared) {
        Factory::new_map_with_meta_map(
            Isolate::factory(isolate),
            DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::meta_map::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::SharedMap,
        )
    } else {
        DirectHandle::<Map>::from_handle(Factory::new_contextless_map(
            Isolate::factory(isolate),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            AllocationType::Map,
        ))
    };
    let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.deref().base, shared));
    Map::set_wasm_type_info(map.arrow().arrow().arrow(), type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    Map::set_instance_descriptors_i32(
        map.arrow().arrow().arrow(),
        FactoryBase::<Factory>::empty_descriptor_array::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )
        .deref(),
        0,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    Map::set_is_extensible(map.arrow().arrow().arrow(), false);
    WasmArray::encode_element_size_in_map(element_type.base.value_kind_size() as i32, map.deref());
    map
}

pub unsafe fn create_func_ref_map(
    isolate: *mut Isolate,
    type_: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
) -> DirectHandle<Map> {
    let inobject_properties: i32 = 0;
    let instance_type = instance_types::WASM_FUNC_REF_TYPE;
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = WASM_BOTTOM.base.to_canonical_value_type();
    let heaptype = CanonicalValueType::ref_(type_, SharedFlag::new(false), RefTypeKind::Function);
    let type_info = Factory::new_wasm_type_info(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        opt_rtt_parent,
        num_supertypes,
        SharedFlag::new(false),
    );
    let instance_size = WasmFuncRef::SIZE;
    let map = DirectHandle::<Map>::from_handle(Factory::new_contextless_map(
        Isolate::factory(isolate),
        instance_type,
        instance_size,
        elements_kind,
        inobject_properties,
        AllocationType::Map,
    ));
    Map::set_wasm_type_info(map.arrow().arrow().arrow(), type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    map
}

pub unsafe fn create_cont_ref_map(isolate: *mut Isolate, type_: CanonicalTypeIndex) -> DirectHandle<Map> {
    let inobject_properties: i32 = 0;
    let instance_type = instance_types::WASM_CONTINUATION_OBJECT_TYPE;
    let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = WASM_BOTTOM.base.to_canonical_value_type();
    let heaptype = CanonicalValueType::ref_(type_, SharedFlag::new(false), RefTypeKind::Cont);
    let type_info = Factory::new_wasm_type_info(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        DirectHandle::<Map>::new(),
        0,
        SharedFlag::new(false),
    );
    let instance_size = WasmContinuationObject::SIZE;
    let map = DirectHandle::<Map>::from_handle(Factory::new_contextless_map(
        Isolate::factory(isolate),
        instance_type,
        instance_size,
        elements_kind,
        inobject_properties,
        AllocationType::Map,
    ));
    Map::set_wasm_type_info(map.arrow().arrow().arrow(), type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    map
}

impl WasmExternalFunction {
    pub unsafe fn is_wasm_external_function(object: TaggedObject) -> bool {
        WasmExportedFunction::is_wasm_exported_function(object) || WasmCapiFunction::is_wasm_capi_function(object)
    }
}

impl WasmExceptionTag {
    pub unsafe fn make(isolate: *mut Isolate, mut index: i32) -> DirectHandle<Self> {
        FactoryBase::<Factory>::make_3::<i32, Self, { AllocationType::Old as u8 }>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            &raw mut index,
        )
    }
}

/// Tries to canonicalize a HeapNumber to an i31ref Smi. If it fails, tries to
/// share the input if necessary; otherwise returns the original HeapNumber.
pub unsafe fn canonicalize_heap_number(
    number: DirectHandle<Object>,
    isolate: *mut Isolate,
    is_shared: SharedFlag,
) -> DirectHandle<Object> {
    let heap_number = cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(number);
    let double_value = HeapNumber::value(heap_number.arrow().arrow().arrow());
    if double_value >= INT31_MIN_VALUE as f64
        && double_value <= INT31_MAX_VALUE as f64
        && !is_minus_zero(double_value)
        && double_value == fast_i2_d(fast_d2_i(double_value))
    {
        return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(fast_d2_i(double_value)),
            isolate,
        ));
    }
    if *SharedFlag::to_bool(&raw const is_shared) && !HeapLayout::in_any_shared_space(heap_number.deref().base) {
        return DirectHandle::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_shared_old(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            double_value,
        ));
    }
    number
}

/// Tries to canonicalize a Smi into an i31 Smi. Returns a HeapNumber if it
/// fails.
pub unsafe fn canonicalize_smi(
    smi: DirectHandle<Object>,
    isolate: *mut Isolate,
    is_shared: SharedFlag,
) -> DirectHandle<Object> {
    smi
}

#[inline]
pub unsafe fn check_expected_sharedness(
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> bool {
    if V8_FLAGS.wasm_shared.to_bool() && value.deref_object().base.is_heap_object_strong() {
        let heap_obj = value.deref_object().base.cast();
        if *SharedFlag::to_bool(&expected.base.is_shared()) && !HeapLayout::in_any_shared_space(heap_obj) {
            *error_message = c"unshared object is not allowed for shared heap types".as_ptr();
            return false;
        } else if !*SharedFlag::to_bool(&expected.base.is_shared()) && HeapLayout::in_writable_shared_space(heap_obj) {
            *error_message = c"shared object is not allowed for unshared heap types".as_ptr();
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn convert_to_shared_if_expected(
    isolate: *mut Isolate,
    value: *mut DirectHandle<Object>,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> bool {
    if V8_FLAGS.wasm_shared.to_bool()
        && *SharedFlag::to_bool(&expected.base.is_shared())
        && (*value).deref_object().base.is_heap_object_strong()
    {
        let heap_obj = (*value).deref_object().base.cast();
        if !HeapLayout::in_any_shared_space(heap_obj) {
            if !Object::share_object(isolate, *value, ShouldThrow::DontThrow).to_handle(value) {
                *error_message = c"unshared object is not allowed for shared heap types".as_ptr();
                return false;
            }
        }
    }
    true
}

#[inline]
pub unsafe fn unwrap_custom_map(isolate: *mut Isolate, value: DirectHandle<Object>) -> DirectHandle<WasmCustomMap> {
    let obj = cast::<DirectHandle<Object>, DirectHandle<WasmCustomMapWrapper>, WasmCustomMapWrapper, Object>(value);
    direct_handle_tagged::<Tagged<WasmCustomMap>, WasmCustomMap>(
        WasmCustomMapWrapper::wrapped(obj.arrow().arrow().arrow()),
        isolate,
    )
}

/// Takes a {value} in the JS representation and typechecks it according to
/// {expected}. If the typecheck succeeds, returns the wasm representation of the
/// object; otherwise, returns the empty handle.
pub unsafe fn js_to_wasm_object(
    isolate: *mut Isolate,
    mut value: DirectHandle<Object>,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> MaybeDirectHandle<Object> {
    if expected.base.is_nullable() && is_null_object(value.deref_object()) {
        if expected.base.is_abstract_ref() {
            match expected.base.generic_kind() {
                generic_kind::STRING_VIEW_WTF8 => {
                    *error_message = c"stringview_wtf8 has no JS representation".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::STRING_VIEW_WTF16 => {
                    *error_message = c"stringview_wtf16 has no JS representation".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::STRING_VIEW_ITER => {
                    *error_message = c"stringview_iter has no JS representation".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::EXN => {
                    *error_message = c"invalid type (ref null exn)".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::NO_EXN => {
                    *error_message = c"invalid type (ref null noexn)".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::NO_CONT => {
                    *error_message = c"invalid type (ref null nocont)".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::CONT => {
                    *error_message = c"invalid type (ref null cont)".as_ptr();
                    return MaybeDirectHandle::new();
                }
                generic_kind::WAITQUEUE => {
                    *error_message = c"waitqueue has no JS representation".as_ptr();
                    return MaybeDirectHandle::new();
                }
                _ => {}
            }
        }
        return MaybeDirectHandle::from_direct_handle(if expected.base.use_wasm_null() {
            DirectHandle::<Object>::from_handle_wasm_null(FactoryBase::<Factory>::wasm_null(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        } else {
            value
        });
    }
    if expected.base.has_index() {
        let canonical_index = expected.ref_index();
        let type_canonicalizer = WasmEngine::type_canonicalizer(get_wasm_engine());
        if WasmExportedFunction::is_wasm_exported_function(value.deref_object()) {
            let function =
                cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(value.deref_object());
            let real_type_index = CanonicalSig::index(WasmInternalFunction::sig(
                WasmFunctionData::internal(
                    SharedFunctionInfo::wasm_exported_function_data(
                        JSFunction::shared(function.arrow() as *const JSFunction).arrow(),
                    )
                    .arrow() as *const WasmFunctionData,
                )
                .arrow(),
            ));
            if !TypeCanonicalizer::is_canonical_subtype(type_canonicalizer, real_type_index, expected) {
                *error_message = c"assigned exported function has to be a subtype of the expected type".as_ptr();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged::<
                Tagged<WasmFuncRef>,
                WasmFuncRef,
            >(
                WasmExternalFunction::func_ref(
                    cast::<TaggedObject, Tagged<WasmExternalFunction>, WasmExternalFunction, Object>(
                        value.deref_object(),
                    )
                    .arrow(),
                ),
                isolate,
            ));
        } else if WasmCapiFunction::is_wasm_capi_function(value.deref_object()) {
            if !WasmCapiFunction::matches_signature(
                cast::<TaggedObject, Tagged<WasmCapiFunction>, WasmCapiFunction, Object>(value.deref_object()).arrow(),
                canonical_index,
            ) {
                *error_message = c"assigned C API function has to be a subtype of the expected type".as_ptr();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged::<
                Tagged<WasmFuncRef>,
                WasmFuncRef,
            >(
                WasmExternalFunction::func_ref(
                    cast::<TaggedObject, Tagged<WasmExternalFunction>, WasmExternalFunction, Object>(
                        value.deref_object(),
                    )
                    .arrow(),
                ),
                isolate,
            ));
        } else if is_wasm_struct(value.deref_object()) || is_wasm_array(value.deref_object()) {
            let wasm_obj = cast::<DirectHandle<Object>, DirectHandle<WasmObject>, WasmObject, Object>(value);
            let type_info =
                Map::wasm_type_info(HeapObject::map(wasm_obj.arrow().arrow().arrow() as *const HeapObject).arrow());
            let actual_type = WasmTypeInfo::type_index(type_info.arrow());
            if !TypeCanonicalizer::is_canonical_subtype(type_canonicalizer, actual_type, expected) {
                *error_message = c"object is not a subtype of expected type".as_ptr();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::from_direct_handle(value);
        } else if is_wasm_custom_map_wrapper(value.deref_object()) {
            let wasm_obj = unwrap_custom_map(isolate, value);
            let type_info =
                Map::wasm_type_info(HeapObject::map(wasm_obj.arrow().arrow().arrow() as *const HeapObject).arrow());
            let actual_type = WasmTypeInfo::type_index(type_info.arrow());
            if !TypeCanonicalizer::is_canonical_subtype(type_canonicalizer, actual_type, expected) {
                *error_message = c"object is not a subtype of expected type".as_ptr();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(wasm_obj);
        } else {
            *error_message = c"JS object does not match expected wasm type".as_ptr();
            return MaybeDirectHandle::new();
        }
    }
    match expected.base.generic_kind() {
        generic_kind::FUNC => {
            if !WasmExternalFunction::is_wasm_external_function(value.deref_object()) {
                *error_message = c"function-typed object must be null (if nullable) or a Wasm function object".as_ptr();
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged::<
                Tagged<WasmFuncRef>,
                WasmFuncRef,
            >(
                WasmExternalFunction::func_ref(
                    cast::<TaggedObject, Tagged<WasmExternalFunction>, WasmExternalFunction, Object>(
                        value.deref_object(),
                    )
                    .arrow(),
                ),
                isolate,
            ));
        }
        generic_kind::EXTERN => {
            if !convert_to_shared_if_expected(isolate, &raw mut value, expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if !is_null_object(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(value);
            }
            *error_message = c"null is not allowed for (ref extern)".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::ANY => {
            if is_smi_object(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(canonicalize_smi(
                    value,
                    isolate,
                    expected.base.is_shared(),
                ));
            }
            if is_heap_number(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(canonicalize_heap_number(
                    value,
                    isolate,
                    expected.base.is_shared(),
                ));
            }
            if !convert_to_shared_if_expected(isolate, &raw mut value, expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if is_wasm_custom_map_wrapper(value.deref_object()) {
                return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(unwrap_custom_map(
                    isolate, value,
                ));
            }
            if !is_null_object(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(value);
            }
            *error_message = c"null is not allowed for (ref any)".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::EXN => {
            *error_message = c"invalid type (ref exn)".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::CONT => {
            *error_message = c"invalid type (ref cont)".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRUCT => {
            if !check_expected_sharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if is_wasm_struct(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(value);
            }
            if is_wasm_custom_map_wrapper(value.deref_object()) {
                return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(unwrap_custom_map(
                    isolate, value,
                ));
            }
            *error_message = c"structref object must be null (if nullable) or a wasm struct".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::ARRAY => {
            if !check_expected_sharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle::new();
            }
            if is_wasm_array(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(value);
            }
            *error_message = c"arrayref object must be null (if nullable) or a wasm array".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::EQ => {
            if is_smi_object(value.deref_object()) {
                let truncated = canonicalize_smi(value, isolate, expected.base.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle(truncated);
                }
            } else if is_heap_number(value.deref_object()) {
                let truncated = canonicalize_heap_number(value, isolate, expected.base.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle(truncated);
                }
            } else if is_wasm_struct(value.deref_object()) || is_wasm_array(value.deref_object()) {
                if !check_expected_sharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::from_direct_handle(value);
            } else if is_wasm_custom_map_wrapper(value.deref_object()) {
                if !check_expected_sharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::<Object>::from_direct_handle_wasm_custom_map(unwrap_custom_map(
                    isolate, value,
                ));
            }
            *error_message = c"eqref object must be null (if nullable), or a wasm struct/array, or a Number that fits in i31ref range".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::I31 => {
            if is_smi_object(value.deref_object()) {
                let truncated = canonicalize_smi(value, isolate, expected.base.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle(truncated);
                }
            } else if is_heap_number(value.deref_object()) {
                let truncated = canonicalize_heap_number(value, isolate, expected.base.is_shared());
                if is_smi_object(truncated.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle(truncated);
                }
            }
            *error_message = c"i31ref object must be null (if nullable) or a Number that fits in i31ref range".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING => {
            if is_string(value.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(value);
            }
            *error_message = c"wrong type (expected a string)".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING_VIEW_WTF8 => {
            *error_message = c"stringview_wtf8 has no JS representation".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING_VIEW_WTF16 => {
            *error_message = c"stringview_wtf16 has no JS representation".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::STRING_VIEW_ITER => {
            *error_message = c"stringview_iter has no JS representation".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::WAITQUEUE => {
            *error_message = c"waitqueue has no JS representation".as_ptr();
            return MaybeDirectHandle::new();
        }
        generic_kind::NO_FUNC
        | generic_kind::NO_EXTERN
        | generic_kind::NO_EXN
        | generic_kind::NO_CONT
        | generic_kind::NO_WAITQUEUE
        | generic_kind::NONE => {
            *error_message = c"only null allowed for null types".as_ptr();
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
    isolate: *mut Isolate,
    module: *const WasmModule,
    value: DirectHandle<Object>,
    unsafe_expected_type: ValueType,
    error_message: *mut *const i8,
) -> MaybeDirectHandle<Object> {
    let canonical: CanonicalValueType = if unsafe_expected_type.base.has_index() {
        sbxcheck!(
            !module.is_null() && WasmModule::has_type(module, unsafe_expected_type.ref_index()),
            c"module != nullptr && module->has_type(unsafe_expected_type.ref_index())"
        );
        WasmModule::canonical_type(module, unsafe_expected_type)
    } else {
        // Some code paths did check this before, but to be on the safe side we
        // check again here.
        sbxcheck!(unsafe_expected_type.base.is_valid(), c"unsafe_expected_type.is_valid()");
        CanonicalValueType { base: unsafe_expected_type.base }
    };
    js_to_wasm_object(isolate, value, canonical, error_message)
}

/// Takes a {value} in the Wasm representation and transforms it to the
/// respective JS representation. The caller is responsible for not providing an
/// object which cannot be transformed to JS.
pub unsafe fn wasm_to_js_object(
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    unshare_strings: UnshareStringsMode,
) -> DirectHandle<Object> {
    if is_wasm_null(value.deref_object()) {
        return DirectHandle::<Object>::from_direct_handle_null_read_only(direct_handle_tagged::<
            TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>,
            ReadOnly<Null>,
        >(
            ReadOnlyRoots::from_isolate(isolate).null_value(),
            isolate,
        ));
    }
    if is_wasm_func_ref(value.deref_object()) {
        let internal = DirectHandle::<WasmInternalFunction>::with_object(
            WasmFuncRef::internal(
                cast::<DirectHandle<Object>, DirectHandle<WasmFuncRef>, WasmFuncRef, Object>(value)
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ),
            isolate,
        );
        let mut external = <Tagged<JSFunction>>::new();
        if WasmInternalFunction::try_get_external(internal.arrow().arrow().arrow(), &raw mut external) {
            return DirectHandle::from_direct_handle_js_function(
                direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(external, isolate),
            );
        }
        // Slow path:
        return DirectHandle::from_direct_handle_js_function(WasmInternalFunction::get_or_create_external(internal));
    }
    if is_string(value.deref_object()) {
        if !matches!(unshare_strings, UnshareStringsMode::KeepSharedStrings) {
            let string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(value);
            if HeapLayout::in_writable_shared_space(string.deref().base) {
                return DirectHandle::from_direct_handle(String::unshare(isolate, string));
            }
        }
    } else if is_wasm_custom_map(value.deref_object()) {
        let map = cast::<DirectHandle<Object>, DirectHandle<WasmCustomMap>, WasmCustomMap, Object>(value);
        let maybe_wrapper =
            TaggedObject::from_tagged_impl(WasmCustomMap::js_wrapper(map.arrow().arrow().arrow()).base.base);
        if !is_null_object(maybe_wrapper) {
            return direct_handle_tagged::<TaggedObject, Object>(maybe_wrapper, isolate);
        }
        return DirectHandle::<Object>::from_direct_handle_wasm_custom_map_wrapper(WasmCustomMap::create_js_wrapper(
            isolate, map,
        ));
    }
    value
}
