// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module.cc, src/wasm/wasm-module.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::experimental::redline::fast::scope;
use crate::include::v8_primitive::String;
use crate::lib::unordered_map;
use crate::lib::algorithm::max_element;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseBool, AtomicU32, atomic};
use crate::lib::functional::{hash, less};
use crate::lib::hash_table::{HashNodeFunctionTypeFeedback, __hash_const_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{
    MapCompilationPriority, MapNameMap, MapU32PairVectorCallTargetVector, MapU32PairVectorU8, MapWireBytesRef,
    __map_const_iterator, __map_iterator, eq, eq_tree_const_iterator, map, ne,
};
use crate::lib::memory::{UniquePtrU32MapNameMap, UniquePtrU32MapWireBytesRef, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorU32ValueTypeCompilationPriority, TreeIteratorNameMap, TreeIteratorWireBytesRef,
    TreeNodeCompilationPriority, TreeNodeU32PairVectorU8, TreeNodeWireBytesRef, __tree_node,
};
use crate::lib::unordered_map::{
    UnorderedMapBranchHintMap, UnorderedMapFunctionTypeFeedback, UnorderedMapU32U32, UnorderedMapU32Vector,
    __hash_map_const_iterator, eq_hash_const_iterator,
};
use crate::lib::unordered_set::UnorderedSetU32;
use crate::lib::utility::{PairU32ConstNameMap, make_pair, make_pair_ref, pair};
use crate::lib::vector::{
    VectorCanonicalTypeIndex, VectorCustomSectionOffset, VectorNameMap, VectorTypeDefinition, VectorU32Allocator,
    VectorU32PairAllocatorCallTargetVector, VectorU32PairAllocatorU32, VectorU32PairAllocatorU8,
    VectorU8VectorAllocator, VectorWasmDataSegment, VectorWasmElemSegment, VectorWasmExport, VectorWasmFunction,
    VectorWasmGlobal, VectorWasmImport, VectorWasmMemory, VectorWasmStringRefLiteral, VectorWasmTable, VectorWasmTag,
    VectorWasmType, VectorWireBytesRef, vector,
};
use crate::opaque::{InitializedFlagTag, SharedFlagTag, ValueTypeNameMap};
use crate::src::api::api::Utils;
use crate::src::base::address_region;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::logging::{check_le, unreachable};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::compiler;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{AllocationHint, AllocationType, INVALID_WASM_SIGNATURE_HASH, NewJSObjectType};
use crate::src::compiler::backend::code_generator;
use crate::src::copies::lib::algorithm::equal_str;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::string;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt_4;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::utils::print_f;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::wasm::module_decoder::{decode_custom_sections, decode_function_names};
use crate::src::wasm::std_object_sizes::{
    content_size, content_size_call_site_feedback, content_size_map, content_size_map_2, content_size_unordered_set,
};
use crate::src::wasm::struct_types::{ArrayType, ContType, StructType};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, NO_TYPE,
    RefTypeKind, TypeIndex, ValueType, ValueTypeBase, WASM_BOTTOM, WASM_VOID,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
    ImportExportKindCode, WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};
use crate::src::wasm::wasm_features::{CompileTimeImport, CompileTimeImports};
use crate::src::wasm::wasm_limits::{V8_MAX_RTT_SUBTYPING_DEPTH, V8_MAX_WASM_FUNCTION_SIZE};
use crate::src::wasm::wasm_objects::{FeedbackConstants, InternalizeString, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList, is_compile_time_import};

impl AddressType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn address_type(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddressType {
    I32,
    I64,
}

#[inline]
pub unsafe fn address_type_to_str(address_type: AddressType) -> *const i8 {
    (if matches!(address_type, AddressType::I32) { rt::literal(b"i32\0") } else { rt::literal(b"i64\0") }) as *const i8
}

#[inline]
pub unsafe fn print_address_type(os: *mut basic_ostream, address_type: AddressType) -> *mut basic_ostream {
    print_str(os, address_type_to_str(address_type))
}

impl PrintOpcode<AddressType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, address_type: AddressType) -> Self { print_address_type(os, address_type) }
}

/// Reference to a byte range in the wire bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireBytesRef {
    pub offset: u32,
    pub length: u32,
}

impl WireBytesRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset: 0, length: 0 } }

    #[inline]
    pub unsafe fn with_offset(offset: u32, length: u32) -> Self { Self { offset, length } }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset }

    #[inline]
    pub unsafe fn length(self) -> u32 { self.length }

    #[inline]
    pub unsafe fn end_offset(self) -> u32 { self.offset.wrapping_add(self.length) }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length == 0 }

    #[inline]
    pub unsafe fn is_set(self) -> bool { self.offset != 0 }
}

impl scope::New for WireBytesRef {
    #[inline(always)]
    unsafe fn new() -> Self { WireBytesRef::new() }
}

/// Static representation of a wasm function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunction {
    /// signature of the function.
    pub sig: *const Signature<ValueType>,
    /// index into the function table.
    pub func_index: u32,
    /// index into the signature table.
    pub sig_index: ModuleTypeIndex,
    /// TODO(clemensb): Should we add canonical_sig_id and canonical_sig?
    /// code of this function.
    pub code: WireBytesRef,
    pub imported: bool,
    pub exported: bool,
    pub declared: bool,
    /// TODO(jkummerow): Should we merge {sig_index} and {exact} into a
    /// {ValueType} field?
    /// Only meaningful for imported functions.
    pub exact: bool,
}

impl WasmFunction {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sig: std::ptr::null::<Signature<ValueType>>(),
            func_index: 0,
            sig_index: ModuleTypeIndex { base: TypeIndex { index: 0 } },
            code: WireBytesRef::new(),
            imported: false,
            exported: false,
            declared: false,
            exact: false,
        }
    }
}

impl scope::New for WasmFunction {
    #[inline(always)]
    unsafe fn new() -> Self { WasmFunction::new() }
}

/// Static representation of a wasm global variable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobal {
    /// type of the global.
    pub type_: ValueType,
    /// {true} if mutable.
    pub mutability: bool,
    /// the initialization expression of the global.
    pub init: ConstantExpression,
    /// Used for mutable imported globals. Stores the index into the instance's
    /// `imported_mutable_globals_buffers` and `imported_mutable_globals_offsets`
    /// arrays.
    pub mutable_imported_global_index: u32,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub imported: bool,
    pub exported: bool,
    pub initializer_ends_with_struct_new: bool,
}

impl WasmGlobal {
    /// Used for non-imported or non-mutable globals: Index into the instance's
    /// `tagged_globals_buffer` or `untagged_globals_buffer`.
    #[inline(always)]
    pub unsafe fn index_in_buffer(&self) -> *mut u32 { &raw const self.mutable_imported_global_index as *mut u32 }
}

/// Static representation of a wasm tag type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTag {
    /// type signature of the tag.
    pub sig: *const Signature<ValueType>,
    pub sig_index: ModuleTypeIndex,
}

impl WasmTag {
    #[inline]
    pub unsafe fn new(sig: *const Signature<ValueType>, sig_index: ModuleTypeIndex) -> Self { Self { sig, sig_index } }

    #[inline]
    pub unsafe fn to_function_sig(self) -> *const Signature<ValueType> { self.sig }
}

impl address_region::New<*const Signature<ValueType>, ModuleTypeIndex> for WasmTag {
    #[inline(always)]
    unsafe fn new(sig: *const Signature<ValueType>, sig_index: ModuleTypeIndex) -> Self { WasmTag::new(sig, sig_index) }
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BoundsCheckStrategy {
    /// Emit trapping instructions, use the trap handler for OOB detection.
    TrapHandler,
    /// Emit explicit bounds checks.
    ExplicitBoundsChecks,
    /// Emit no bounds checks at all (for testing only).
    NoBoundsChecks,
}

/// Static representation of a wasm memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemory {
    /// Index into the memory table.
    pub index: u32,
    /// Initial size of the memory in 64k pages.
    pub initial_pages: u32,
    /// Maximum declared size of the memory in 64k pages. The actual memory size at
    /// runtime is capped at {V8_MAX_WASM_MEMORY32_PAGES} / {V8_MAX_WASM_MEMORY64_PAGES}.
    pub maximum_pages: usize,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
    pub has_maximum_pages: bool,
    pub address_type: AddressType,
    pub imported: bool,
    pub exported: bool,
    /// Computed information, cached here for faster compilation.
    /// Updated via {update_computed_information}.
    /// Smallest size this memory can have at runtime, in bytes.
    pub min_memory_size: usize,
    /// Largest size this memory can have at runtime (via declared maximum and
    /// engine limits), in bytes.
    pub max_memory_size: usize,
    pub bounds_checks: BoundsCheckStrategy,
}

impl WasmMemory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            index: 0,
            initial_pages: 0,
            maximum_pages: 0,
            is_shared: StrongAlias::<SharedFlagTag, bool>::from_move(false),
            has_maximum_pages: false,
            address_type: AddressType::I32,
            imported: false,
            exported: false,
            min_memory_size: 0,
            max_memory_size: 0,
            bounds_checks: BoundsCheckStrategy::ExplicitBoundsChecks,
        }
    }
}

impl scope::New for WasmMemory {
    #[inline(always)]
    unsafe fn new() -> Self { WasmMemory::new() }
}

impl WasmMemory {
    #[inline]
    pub unsafe fn is_memory64(this: *const Self) -> bool { matches!((*this).address_type, AddressType::I64) }

    #[inline]
    pub unsafe fn can_grow(this: *const Self) -> bool { (*this).initial_pages as usize != (*this).maximum_pages }

    #[inline]
    pub unsafe fn can_move(this: *const Self) -> bool {
        // Memories that can't grow have no reason to move.
        // Trap handler enabled memories never move.
        // Shared memories can only be grown in-place.
        Self::can_grow(this)
            && !matches!((*this).bounds_checks, BoundsCheckStrategy::TrapHandler)
            && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*this).is_shared)
    }
}

/// Static representation of a wasm literal stringref.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringRefLiteral {
    /// start offset in the module bytes.
    pub source: WireBytesRef,
}

impl WasmStringRefLiteral {
    #[inline]
    pub unsafe fn new(source: WireBytesRef) -> Self { Self { source } }
}

impl modules_fuzztest::New<WireBytesRef, false, (), (), (), false> for WasmStringRefLiteral {
    #[inline(always)]
    unsafe fn new(source: WireBytesRef) -> Self { WasmStringRefLiteral::new(source) }
}

/// Static representation of a wasm data segment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDataSegment {
    /// true if copied automatically during instantiation.
    pub active: bool,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    /// memory index (if active).
    pub memory_index: u32,
    /// destination memory address (if active).
    pub dest_addr: ConstantExpression,
    /// start offset in the module bytes.
    pub source: WireBytesRef,
}

impl WasmDataSegment {
    #[inline]
    pub unsafe fn new(
        is_active: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        memory_index: u32,
        dest_addr: ConstantExpression,
        source: WireBytesRef,
    ) -> Self {
        Self { active: is_active, shared: is_shared, memory_index, dest_addr, source }
    }

    #[inline]
    pub unsafe fn passive_for_testing() -> Self {
        Self::new(
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            0,
            ConstantExpression::new(),
            WireBytesRef::new(),
        )
    }
}

impl compiler::New<bool, StrongAlias<SharedFlagTag, bool>, u32, ConstantExpression, WireBytesRef> for WasmDataSegment {
    #[inline(always)]
    unsafe fn new(
        is_active: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        memory_index: u32,
        dest_addr: ConstantExpression,
        source: WireBytesRef,
    ) -> Self {
        WasmDataSegment::new(is_active, is_shared, memory_index, dest_addr, source)
    }
}

/// Static representation of wasm element segment (table initializer).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmElemSegment {
    pub status: WasmElemSegmentStatus,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub type_: ValueType,
    pub table_index: u32,
    pub offset: ConstantExpression,
    pub element_type: ElementType,
    pub element_count: u32,
    pub elements_wire_bytes_offset: u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmElemSegmentStatus {
    /// copied automatically during instantiation.
    StatusActive,
    /// copied explicitly after instantiation.
    StatusPassive,
    /// purely declarative and never copied.
    StatusDeclarative,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElementType {
    FunctionIndexElements,
    ExpressionElements,
}

impl WasmElemSegment {
    /// Construct an active segment.
    #[inline]
    pub unsafe fn with_shared(
        shared: StrongAlias<SharedFlagTag, bool>,
        type_: ValueType,
        table_index: u32,
        offset: ConstantExpression,
        element_type: ElementType,
        element_count: u32,
        elements_wire_bytes_offset: u32,
    ) -> Self {
        Self {
            status: WasmElemSegmentStatus::StatusActive,
            shared,
            type_,
            table_index,
            offset,
            element_type,
            element_count,
            elements_wire_bytes_offset,
        }
    }

    /// Construct a passive or declarative segment, which has no table index or
    /// offset.
    #[inline]
    pub unsafe fn with_status(
        status: WasmElemSegmentStatus,
        shared: StrongAlias<SharedFlagTag, bool>,
        type_: ValueType,
        element_type: ElementType,
        element_count: u32,
        elements_wire_bytes_offset: u32,
    ) -> Self {
        Self {
            status,
            shared,
            type_,
            table_index: 0,
            offset: ConstantExpression::new(),
            element_type,
            element_count,
            elements_wire_bytes_offset,
        }
    }

    /// Default constructor. Constucts an invalid segment.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            status: WasmElemSegmentStatus::StatusActive,
            shared: StrongAlias::<SharedFlagTag, bool>::from_move(false),
            type_: WASM_BOTTOM.base.to_value_type(),
            table_index: 0,
            offset: ConstantExpression::new(),
            element_type: ElementType::FunctionIndexElements,
            element_count: 0,
            elements_wire_bytes_offset: 0,
        }
    }
}

/// Static representation of a wasm import.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImport {
    /// module name.
    pub module_name: WireBytesRef,
    /// import name.
    pub field_name: WireBytesRef,
    /// kind of the import.
    pub kind: ImportExportKindCode,
    /// index into the respective space.
    pub index: u32,
}

/// Static representation of a wasm export.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExport {
    /// exported name.
    pub name: WireBytesRef,
    /// kind of the export.
    pub kind: ImportExportKindCode,
    /// index into the respective space.
    pub index: u32,
}

/// Uses a map as backing storage when sparsely, or a vector when densely
/// populated. Requires {Value} to implement `bool is_set()` to identify
/// uninitialized objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptiveMap<Value> {
    pub mode: AdaptiveMapMode,
    pub vector: vector<Value, allocator<Value>>,
    pub map: unique_ptr<
        map<u32, Value, less<u32>, allocator<pair<u32, Value>>>,
        default_delete<map<u32, Value, less<u32>, allocator<pair<u32, Value>>>>,
    >,
}

impl AdaptiveMap<AdaptiveMap<WireBytesRef>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrU32MapNameMap::destroy_2::<__tree_node<ValueTypeNameMap, PairU32ConstNameMap>>(&raw mut (*this).map);
        VectorNameMap::destroy_2(&raw mut (*this).vector);
    }

    #[inline]
    pub unsafe fn put_name_map(this: *mut Self, key: u32, value: *mut AdaptiveMap<WireBytesRef>) {
        {
            rt::temp!(t, PairU32ConstNameMap);
            MapNameMap::insert((*this).map.arrow(), {
                make_pair_ref::<u32, AdaptiveMap<WireBytesRef>, *mut AdaptiveMap<WireBytesRef>>(t.p(), key, value);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn get(this: *const Self, key: u32) -> *const AdaptiveMap<WireBytesRef> {
        if matches!((*this).mode, AdaptiveMapMode::Dense) {
            if key as usize >= VectorNameMap::size(&raw const (*this).vector) {
                return std::ptr::null::<AdaptiveMap<WireBytesRef>>();
            }
            if !AdaptiveMap::<WireBytesRef>::is_set(VectorNameMap::index_const(&raw const (*this).vector, key as usize))
            {
                return std::ptr::null::<AdaptiveMap<WireBytesRef>>();
            }
            VectorNameMap::index_const(&raw const (*this).vector, key as usize)
        } else {
            let it = MapNameMap::find((*this).map.arrow(), &raw const key);
            if eq::<u32, AdaptiveMap<WireBytesRef>, __tree_node<ValueTypeNameMap, PairU32ConstNameMap>>(
                it,
                MapNameMap::end((*this).map.arrow()),
            ) {
                return std::ptr::null::<AdaptiveMap<WireBytesRef>>();
            }
            &raw const (*__map_iterator::<TreeIteratorNameMap>::arrow(&raw const it)).second
        }
    }

    pub unsafe fn finish_initialization(this: *mut Self) {
        let mut count: u32 = 0;
        let mut max: u32 = 0;
        let range = (*this).map.deref();
        let mut begin = MapNameMap::begin(range);
        let end = MapNameMap::end(range);
        while ne::<u32, AdaptiveMap<WireBytesRef>, __tree_node<ValueTypeNameMap, PairU32ConstNameMap>>(begin, end) {
            let entry = __map_iterator::<TreeIteratorNameMap>::deref(&raw const begin) as *const PairU32ConstNameMap;
            count = count.wrapping_add(1);
            max = max.max((*entry).first);
            __map_iterator::<TreeIteratorNameMap>::inc(&raw mut begin);
        }
        if count >= max.wrapping_add(1) / LOAD_FACTOR {
            (*this).mode = AdaptiveMapMode::Dense;
            VectorNameMap::resize_name_map(&raw mut (*this).vector, max.wrapping_add(1) as usize);
            let range_2 = (*this).map.deref();
            let mut begin_2 = MapNameMap::begin(range_2);
            let end_2 = MapNameMap::end(range_2);
            while ne::<u32, AdaptiveMap<WireBytesRef>, __tree_node<ValueTypeNameMap, PairU32ConstNameMap>>(
                begin_2, end_2,
            ) {
                let entry = __map_iterator::<TreeIteratorNameMap>::deref(&raw const begin_2);
                AdaptiveMap::<WireBytesRef>::assign_move(
                    VectorNameMap::index(&raw mut (*this).vector, (*entry).first as usize),
                    &raw mut (*entry).second,
                );
                __map_iterator::<TreeIteratorNameMap>::inc(&raw mut begin_2);
            }
            UniquePtrU32MapNameMap::reset::<__tree_node<ValueTypeNameMap, PairU32ConstNameMap>>(
                &raw mut (*this).map,
                std::ptr::null_mut::<MapNameMap>(),
            );
        } else {
            (*this).mode = AdaptiveMapMode::Sparse;
        }
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result = content_size::<AdaptiveMap<WireBytesRef>>(&raw const (*this).vector);
        for inner_map in rt::each(
            VectorNameMap::begin_const(&raw const (*this).vector).__i,
            VectorNameMap::end_const(&raw const (*this).vector).__i,
        ) {
            result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(inner_map));
        }
        if (*this).map.to_bool() {
            result = result.wrapping_add(content_size_map::<u32, AdaptiveMap<WireBytesRef>>((*this).map.deref()));
            let range = (*this).map.deref();
            let mut begin = MapNameMap::begin(range);
            let end = MapNameMap::end(range);
            while ne::<u32, AdaptiveMap<WireBytesRef>, __tree_node<ValueTypeNameMap, PairU32ConstNameMap>>(begin, end) {
                let parts =
                    __map_iterator::<TreeIteratorNameMap>::deref(&raw const begin) as *const PairU32ConstNameMap;
                let inner_map = &raw const (*parts).second;
                result =
                    result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(inner_map));
                __map_iterator::<TreeIteratorNameMap>::inc(&raw mut begin);
            }
        }
        result
    }
}

impl AdaptiveMap<WireBytesRef> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrU32MapWireBytesRef::destroy_2::<TreeNodeWireBytesRef>(&raw mut (*this).map);
        VectorWireBytesRef::destroy(&raw mut (*this).vector);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).mode = AdaptiveMapMode::Initializing;
        (*this).vector = VectorWireBytesRef::new();
        (*this).map = UniquePtrU32MapWireBytesRef::new();
        Self::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).mode = (*other).mode;
        VectorWireBytesRef::swap(&raw mut (*this).vector, &raw mut (*other).vector);
        UniquePtrU32MapWireBytesRef::swap(&raw mut (*this).map, &raw mut (*other).map);
        this
    }

    #[inline]
    pub unsafe fn put(this: *mut Self, key: u32, value: WireBytesRef) {
        MapWireBytesRef::insert_pair::<TreeNodeWireBytesRef, ()>(
            (*this).map.arrow(),
            &mut make_pair::<u32, WireBytesRef>(key, value),
        );
    }

    #[inline]
    pub unsafe fn get(this: *const Self, key: u32) -> *const WireBytesRef {
        if matches!((*this).mode, AdaptiveMapMode::Dense) {
            if key as usize >= VectorWireBytesRef::size(&raw const (*this).vector) {
                return std::ptr::null::<WireBytesRef>();
            }
            if !(*VectorWireBytesRef::index_const(&raw const (*this).vector, key as usize)).is_set() {
                return std::ptr::null::<WireBytesRef>();
            }
            VectorWireBytesRef::index_const(&raw const (*this).vector, key as usize)
        } else {
            let it = MapWireBytesRef::find_2((*this).map.arrow(), &raw const key);
            if eq::<u32, WireBytesRef, TreeNodeWireBytesRef>(it, MapWireBytesRef::end_3((*this).map.arrow())) {
                return std::ptr::null::<WireBytesRef>();
            }
            &raw const (*__map_iterator::<TreeIteratorWireBytesRef>::arrow(&raw const it)).second
        }
    }

    #[inline]
    pub unsafe fn has(this: *const Self, key: u32) -> bool {
        if matches!((*this).mode, AdaptiveMapMode::Dense) {
            (key as usize) < VectorWireBytesRef::size(&raw const (*this).vector)
                && (*VectorWireBytesRef::index_const(&raw const (*this).vector, key as usize)).is_set()
        } else {
            ne::<u32, WireBytesRef, TreeNodeWireBytesRef>(
                MapWireBytesRef::find_2((*this).map.arrow(), &raw const key),
                MapWireBytesRef::end_3((*this).map.arrow()),
            )
        }
    }

    pub unsafe fn finish_initialization(this: *mut Self) {
        let mut count: u32 = 0;
        let mut max: u32 = 0;
        let range = (*this).map.deref();
        let mut begin = MapWireBytesRef::begin_3(range);
        let end = MapWireBytesRef::end_3(range);
        while ne::<u32, WireBytesRef, TreeNodeWireBytesRef>(begin, end) {
            let entry =
                __map_iterator::<TreeIteratorWireBytesRef>::deref(&raw const begin) as *const pair<u32, WireBytesRef>;
            count = count.wrapping_add(1);
            max = max.max((*entry).first);
            __map_iterator::<TreeIteratorWireBytesRef>::inc(&raw mut begin);
        }
        if count >= max.wrapping_add(1) / LOAD_FACTOR {
            (*this).mode = AdaptiveMapMode::Dense;
            VectorWireBytesRef::resize(&raw mut (*this).vector, max.wrapping_add(1) as usize);
            let range_2 = (*this).map.deref();
            let mut begin_2 = MapWireBytesRef::begin_3(range_2);
            let end_2 = MapWireBytesRef::end_3(range_2);
            while ne::<u32, WireBytesRef, TreeNodeWireBytesRef>(begin_2, end_2) {
                let entry = __map_iterator::<TreeIteratorWireBytesRef>::deref(&raw const begin_2);
                *VectorWireBytesRef::index(&raw mut (*this).vector, (*entry).first as usize) = (*entry).second;
                __map_iterator::<TreeIteratorWireBytesRef>::inc(&raw mut begin_2);
            }
            UniquePtrU32MapWireBytesRef::reset::<TreeNodeWireBytesRef>(
                &raw mut (*this).map,
                std::ptr::null_mut::<MapWireBytesRef>(),
            );
        } else {
            (*this).mode = AdaptiveMapMode::Sparse;
        }
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result = content_size::<WireBytesRef>(&raw const (*this).vector);
        if (*this).map.to_bool() {
            result = result.wrapping_add(content_size_map::<u32, WireBytesRef>((*this).map.deref()));
        }
        result
    }
}

impl Destroy<(), (), (), 0, 0, 0> for AdaptiveMap<WireBytesRef> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AdaptiveMap::<WireBytesRef>::destroy(this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveMapMode {
    Dense,
    Sparse,
    Initializing,
}

/// The technical limitation here is that index+1 must not overflow. Since
/// we have significantly lower maximums on anything that can be named,
/// we can have a tighter limit here to reject useless entries early.
pub const MAX_KEY: u32 = 10_000_000;

impl<Value: Copy> AdaptiveMap<Value> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mode: AdaptiveMapMode::Initializing,
            vector: vector::<Value, allocator<Value>>::new(),
            map: unique_ptr::<
                map<u32, Value, less<u32>, allocator<pair<u32, Value>>>,
                default_delete<map<u32, Value, less<u32>, allocator<pair<u32, Value>>>>,
            >::with_p({
                let p = rt::operator_new(size_of::<map<u32, Value, less<u32>, allocator<pair<u32, Value>>>>())
                    as *mut map<u32, Value, less<u32>, allocator<pair<u32, Value>>>;
                map::<u32, Value, less<u32>, allocator<pair<u32, Value>>>::construct(p);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { !matches!((*this).mode, AdaptiveMapMode::Initializing) }
}

pub const LOAD_FACTOR: u32 = 4;

impl rt::Destroy for AdaptiveMap<WireBytesRef> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptiveMap<WireBytesRef>) { AdaptiveMap::<WireBytesRef>::destroy(this) }
}

impl<Value: Copy> scope::New for AdaptiveMap<Value> {
    #[inline(always)]
    unsafe fn new() -> Self { AdaptiveMap::<Value>::new() }
}

impl ConstructCopy<*mut AdaptiveMap<WireBytesRef>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for AdaptiveMap<WireBytesRef>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        AdaptiveMap::<WireBytesRef>::construct_move(this, other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazilyGeneratedNames {
    /// Lazy loading must guard against concurrent modifications from multiple
    /// {WasmModuleObject}s.
    pub mutex: Mutex,
    pub has_functions: bool,
    pub function_names: AdaptiveMap<WireBytesRef>,
}

impl LazilyGeneratedNames {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).has_functions = false;
        (*this).function_names = AdaptiveMap::<WireBytesRef>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AdaptiveMap::<WireBytesRef>::destroy(&raw mut (*this).function_names);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDefinition {
    pub function_sig: *const Signature<ValueType>,
    pub supertype: ModuleTypeIndex,
    pub descriptor: ModuleTypeIndex,
    pub describes: ModuleTypeIndex,
    pub kind: TypeDefinitionKind,
    pub is_final: bool,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
    pub subtyping_depth: u8,
}

impl TypeDefinition {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> *mut *const StructType {
        &raw const self.function_sig as *mut *const StructType
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> *mut *const ArrayType { &raw const self.function_sig as *mut *const ArrayType }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> *mut *const ContType { &raw const self.function_sig as *mut *const ContType }
}

pub type TypeDefinitionKind = i8;
impl TypeDefinition {
    pub const FUNCTION: TypeDefinitionKind = RefTypeKind::Function as i8;
    pub const STRUCT: TypeDefinitionKind = RefTypeKind::Struct as i8;
    pub const ARRAY: TypeDefinitionKind = RefTypeKind::Array as i8;
    pub const CONT: TypeDefinitionKind = RefTypeKind::Cont as i8;

    #[inline]
    pub unsafe fn with_sig(
        sig: *const Signature<ValueType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self {
            function_sig: sig,
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::FUNCTION,
            is_final,
            is_shared,
            subtyping_depth: 0,
        }
    }

    #[inline]
    pub unsafe fn with_type(
        type_: *const StructType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<Signature<ValueType>>(),
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::STRUCT,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.struct_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type_array_type(
        type_: *const ArrayType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<Signature<ValueType>>(),
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::ARRAY,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.array_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type_cont_type(
        type_: *const ContType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<Signature<ValueType>>(),
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::CONT,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.cont_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            function_sig: std::ptr::null::<Signature<ValueType>>(),
            supertype: NO_SUPER_TYPE,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::FUNCTION,
            is_final: false,
            is_shared: StrongAlias::<SharedFlagTag, bool>::from_move(false),
            subtyping_depth: 0,
        }
    }

    #[inline]
    pub unsafe fn has_descriptor(this: *const Self) -> bool { (*this).descriptor.base.valid() }

    #[inline]
    pub unsafe fn is_descriptor(this: *const Self) -> bool { (*this).describes.base.valid() }
}

impl code_generator::New<*const Signature<ValueType>, ModuleTypeIndex, bool, StrongAlias<SharedFlagTag, bool>>
    for TypeDefinition
{
    #[inline(always)]
    unsafe fn new(
        sig: *const Signature<ValueType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        TypeDefinition::with_sig(sig, supertype, is_final, is_shared)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(
        type_: *const T,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> TypeDefinition;
}

impl New<StructType> for TypeDefinition {
    #[inline(always)]
    unsafe fn new(
        type_: *const StructType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        TypeDefinition::with_type(type_, supertype, is_final, is_shared)
    }
}

impl New<ArrayType> for TypeDefinition {
    #[inline(always)]
    unsafe fn new(
        type_: *const ArrayType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        TypeDefinition::with_type_array_type(type_, supertype, is_final, is_shared)
    }
}

impl scope::New for TypeDefinition {
    #[inline(always)]
    unsafe fn new() -> Self { TypeDefinition::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugSymbols {
    pub type_: WasmDebugSymbolsType,
    pub external_url: WireBytesRef,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmDebugSymbolsType {
    SourceMap,
    EmbeddedDWARF,
    ExternalDWARF,
    None_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteFeedback {
    pub index_or_count: i32,
    pub has_non_inlineable_targets: bool,
    pub is_megamorphic: bool,
    pub frequency_or_ool: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicCase {
    pub function_index: i32,
    pub absolute_call_frequency: i32,
}

impl CallSiteFeedback {
    #[inline]
    pub unsafe fn create_megamorphic(ret: *mut Self) {
        *ret = Self::new();
        let _feedback = rt::guard(ret);
        (*ret).is_megamorphic = true;
        core::mem::forget(_feedback);
    }

    /// Regular constructor: uninitialized/unknown, monomorphic, or
    /// polymorphic.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { index_or_count: -1, has_non_inlineable_targets: false, is_megamorphic: false, frequency_or_ool: 0 }
    }

    #[inline]
    pub unsafe fn with_function_index(function_index: i32, call_count: i32) -> Self {
        Self {
            index_or_count: function_index,
            has_non_inlineable_targets: false,
            is_megamorphic: false,
            frequency_or_ool: call_count as isize,
        }
    }

    #[inline]
    pub unsafe fn with_polymorphic_cases(polymorphic_cases: *mut PolymorphicCase, num_cases: i32) -> Self {
        Self {
            index_or_count: num_cases.wrapping_neg(),
            has_non_inlineable_targets: false,
            is_megamorphic: false,
            frequency_or_ool: polymorphic_cases as usize as isize,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).index_or_count = (*other).index_or_count;
        if Self::is_polymorphic(other) {
            let num_cases = Self::num_cases(other);
            let polymorphic =
                rt::operator_new(rt::array_size::<PolymorphicCase>(num_cases as usize, 0)) as *mut PolymorphicCase;
            for i in 0..num_cases {
                (*polymorphic.offset(i as isize)).function_index = Self::function_index(other, i);
                (*polymorphic.offset(i as isize)).absolute_call_frequency = Self::call_count(other, i);
            }
            (*this).frequency_or_ool = polymorphic as usize as isize;
        } else {
            (*this).frequency_or_ool = (*other).frequency_or_ool;
        }
        (*this).has_non_inlineable_targets = (*other).has_non_inlineable_targets;
        (*this).is_megamorphic = (*other).is_megamorphic;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            (*this).index_or_count = (*other).index_or_count;
            (*this).frequency_or_ool = (*other).frequency_or_ool;
            (*other).frequency_or_ool = 0;
        }
        (*this).has_non_inlineable_targets = (*other).has_non_inlineable_targets;
        (*this).is_megamorphic = (*other).is_megamorphic;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_polymorphic(this) {
            let p = Self::polymorphic_storage(this) as *mut PolymorphicCase;
            if !p.is_null() {
                rt::operator_delete(p as *mut rt::c_void);
            }
        }
    }

    #[inline]
    pub unsafe fn num_cases(this: *const Self) -> i32 {
        if Self::is_monomorphic(this) {
            return 1;
        }
        if Self::is_invalid(this) || Self::is_megamorphic(this) {
            return 0;
        }
        (*this).index_or_count.wrapping_neg()
    }

    #[inline]
    pub unsafe fn function_index(this: *const Self, i: i32) -> i32 {
        if Self::is_monomorphic(this) {
            return (*this).index_or_count;
        }
        (*Self::polymorphic_storage(this).offset(i as isize)).function_index
    }

    /// The call count of the function at this particular call site.
    #[inline]
    pub unsafe fn call_count(this: *const Self, i: i32) -> i32 {
        if Self::is_monomorphic(this) {
            return (*this).frequency_or_ool as i32;
        }
        (*Self::polymorphic_storage(this).offset(i as isize)).absolute_call_frequency
    }

    #[inline]
    pub unsafe fn has_non_inlineable_targets(this: *const Self) -> bool { (*this).has_non_inlineable_targets }

    #[inline]
    pub unsafe fn set_has_non_inlineable_targets(this: *mut Self, has_non_inlineable_targets: bool) {
        (*this).has_non_inlineable_targets = has_non_inlineable_targets;
    }

    #[inline]
    pub unsafe fn is_megamorphic(this: *const Self) -> bool { (*this).is_megamorphic }

    #[inline]
    pub unsafe fn is_monomorphic(this: *const Self) -> bool { (*this).index_or_count >= 0 }

    #[inline]
    pub unsafe fn is_polymorphic(this: *const Self) -> bool { (*this).index_or_count <= -2 }

    #[inline]
    pub unsafe fn is_invalid(this: *const Self) -> bool { (*this).index_or_count == -1 && !(*this).is_megamorphic }

    #[inline]
    pub unsafe fn polymorphic_storage(this: *const Self) -> *const PolymorphicCase {
        (*this).frequency_or_ool as usize as *mut PolymorphicCase
    }
}

impl rt::Destroy for CallSiteFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallSiteFeedback) { CallSiteFeedback::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeFeedback {
    /// {feedback_vector} is computed from {call_targets} and the instance-specific
    /// feedback vector by {TransitiveTypeFeedbackProcessor}.
    pub feedback_vector: UniqueArray<CallSiteFeedback>,
    /// {call_targets} has one entry per "call", "call_indirect", and "call_ref" in
    /// the function.
    /// For "call", it holds the index of the called function, for "call_indirect"
    /// and "call_ref" the value will be a sentinel {kCallIndirect} / {kCallRef}.
    pub call_targets: UniqueArray<u32>,
    /// The number of times this function was invoked.
    pub num_invocations: i32,
    /// {tierup_priority} is updated and used when triggering tier-up.
    /// TODO(clemensb): This does not belong here; find a better place.
    pub tierup_priority: i32,
    pub bits: u32,
}

impl FunctionTypeFeedback {
    /// The size of the stack frame in liftoff in bytes.
    #[inline(always)]
    pub unsafe fn liftoff_frame_size(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 31) as u32 }

    #[inline(always)]
    pub unsafe fn set_liftoff_frame_size(&mut self, value: u32) {
        rt::bits_set(&raw mut self.bits, 0, 31, value as u32)
    }

    /// Flag whether the cached {feedback_vector} has to be reprocessed as the data
    /// is outdated (signaled by a deopt).
    /// This is set by the deoptimizer, so that the next tierup trigger performs
    /// the reprocessing. The deoptimizer can't update the cached data, as the new
    /// feedback (which caused the deopt) hasn't been processed yet and processing
    /// it can trigger allocations. After returning to liftoff, the feedback is
    /// updated (which is guaranteed to happen before the next tierup trigger).
    #[inline(always)]
    pub unsafe fn needs_reprocessing_after_deopt(&self) -> bool { rt::bits_get(&raw const self.bits, 31, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_reprocessing_after_deopt(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 31, 1, value as u32)
    }
}

impl FunctionTypeFeedback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            feedback_vector: <UniqueArray<CallSiteFeedback>>::new(),
            call_targets: <UniqueArray<u32>>::new(),
            num_invocations: 0,
            tierup_priority: 0,
            bits: 0,
        };
        this.set_liftoff_frame_size(Self::UNINITIALIZED_LIFTOFF_FRAME_SIZE);
        this
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <UniqueArray<CallSiteFeedback>>::construct_from_call_site_feedback(
            &raw mut (*this).feedback_vector,
            &raw mut (*p1).feedback_vector,
        );
        <UniqueArray<u32>>::construct(&raw mut (*this).call_targets, &raw mut (*p1).call_targets);
        (*this).num_invocations = (*p1).num_invocations;
        (*this).tierup_priority = (*p1).tierup_priority;
        (*this).bits = 0;
        (*this).set_liftoff_frame_size((*p1).liftoff_frame_size());
        (*this).set_needs_reprocessing_after_deopt((*p1).needs_reprocessing_after_deopt());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <UniqueArray<u32>>::destroy(&raw mut (*this).call_targets);
        <UniqueArray<CallSiteFeedback>>::destroy_2(&raw mut (*this).feedback_vector);
    }
}

impl scope::New for FunctionTypeFeedback {
    #[inline(always)]
    unsafe fn new() -> Self { FunctionTypeFeedback::new() }
}

impl ConstructCopy<*mut FunctionTypeFeedback, 0, (), (), (), (), (), (), (), (), (), (), 0> for FunctionTypeFeedback {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { FunctionTypeFeedback::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for FunctionTypeFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FunctionTypeFeedback::destroy(this) }
}

impl FunctionTypeFeedback {
    pub const UNINITIALIZED_LIFTOFF_FRAME_SIZE: u32 = 1;

    pub const CALL_REF: u32 = 0xFFFFFFFF;

    pub const CALL_INDIRECT: u32 = Self::CALL_REF - 1;
}

impl rt::Destroy for FunctionTypeFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionTypeFeedback) { FunctionTypeFeedback::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeFeedbackStorage {
    pub feedback_for_function: UnorderedMapFunctionTypeFeedback,
    pub deopt_count_for_function: UnorderedMapU32U32,
    /// Accesses to {feedback_for_function} and {deopt_count_for_function} are
    /// guarded by this mutex. Multiple reads are allowed (shared lock), but only
    /// exclusive writes. Currently known users of the mutex are:
    /// - LiftoffCompiler: writes {call_targets}.
    /// - TransitiveTypeFeedbackProcessor: reads {call_targets},
    ///   writes {feedback_vector}, reads {feedback_vector.size()}.
    /// - trigger_tier_up: increments {tierup_priority}.
    /// - WasmGraphBuilder: reads {feedback_vector}.
    /// - Feedback vector allocation: reads {call_targets.size()}.
    /// - PGO ProfileGenerator: reads everything.
    /// - PGO deserializer: writes everything, currently not locked, relies on
    ///   being called before multi-threading enters the picture.
    /// - Deoptimizer: sets needs_reprocessing_after_deopt.
    pub mutex: Mutex,
    pub well_known_imports: WellKnownImportsList,
}

impl TypeFeedbackStorage {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).feedback_for_function = UnorderedMapFunctionTypeFeedback::new();
        (*this).deopt_count_for_function = UnorderedMapU32U32::new();
        Mutex::construct(&raw mut (*this).mutex);
        (*this).well_known_imports = WellKnownImportsList::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WellKnownImportsList::destroy(&raw mut (*this).well_known_imports);
        Mutex::destroy(&raw mut (*this).mutex);
        UnorderedMapU32U32::destroy(&raw mut (*this).deopt_count_for_function);
        UnorderedMapFunctionTypeFeedback::destroy_2(&raw mut (*this).feedback_for_function);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTable {
    pub type_: ValueType,
    pub initial_size: u32,
    /// The declared maximum size; at runtime the actual size is limited to a
    /// 32-bit value (V8_MAX_WASM_TABLE_SIZE).
    pub maximum_size: usize,
    pub has_maximum_size: bool,
    pub address_type: AddressType,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub imported: bool,
    pub exported: bool,
    pub initial_value: ConstantExpression,
}

impl WasmTable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: WASM_VOID.base.to_value_type(),
            initial_size: 0,
            maximum_size: 0,
            has_maximum_size: false,
            address_type: AddressType::I32,
            shared: StrongAlias::<SharedFlagTag, bool>::from_move(false),
            imported: false,
            exported: false,
            initial_value: ConstantExpression::new(),
        }
    }
}

impl scope::New for WasmTable {
    #[inline(always)]
    unsafe fn new() -> Self { WasmTable::new() }
}

impl WasmTable {
    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { matches!((*this).address_type, AddressType::I64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationPriority {
    pub compilation_priority: u32,
    pub optimization_priority: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallTarget {
    pub function_index: u32,
    pub call_frequency_percent: u32,
}

impl CallTarget {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.function_index == other.function_index && self.call_frequency_percent == other.call_frequency_percent
    }
}

/// WasmModuleSignatureStorage provides a minimal allocator interface.
/// Allocations never move, i.e. pointers stay stable.
/// This is similar to a Zone, but tuned for long-time storage (less memory
/// overhead).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSignatureStorage {
    pub storage: VectorU8VectorAllocator,
}

impl WasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU8VectorAllocator::destroy_2(&raw mut (*this).storage); }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmModuleSignatureStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmModuleSignatureStorage::destroy(this) }
}

impl WasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage: VectorU8VectorAllocator::new() } }

    /// Move assignment / construction is needed for tests which internally
    /// construct a WasmModule and then pass out e.g. a signature pointer plus the
    /// storage.
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { storage: VectorU8VectorAllocator::new_move(&raw mut (*p1).storage) }
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize, align: usize) -> *mut u8 {
        if VectorU8VectorAllocator::empty(&raw const (*this).storage) {
            return Self::expand_and_allocate(this, length, align);
        }
        let last = VectorU8VectorAllocator::back(&raw mut (*this).storage);
        let last_size = VectorWasmType::size(last);
        let ptr = VectorWasmType::data(last).add(last_size);
        let padding = (ptr as usize as isize).wrapping_neg() as usize & align.wrapping_sub(1);
        if VectorWasmType::capacity(last).wrapping_sub(last_size) < length.wrapping_add(padding) {
            return Self::expand_and_allocate(this, length, align);
        }
        Self::allocate_unchecked(this, length, align)
    }

    #[inline(always)]
    pub unsafe fn allocate_unchecked(this: *mut Self, length: usize, align: usize) -> *mut u8 {
        let last = VectorU8VectorAllocator::back(&raw mut (*this).storage);
        let last_size = VectorWasmType::size(last);
        let ptr = VectorWasmType::data(last).add(last_size);
        let padding = (ptr as usize as isize).wrapping_neg() as usize & align.wrapping_sub(1);
        VectorWasmType::resize_usize_4(last, last_size.wrapping_add(length).wrapping_add(padding));
        ptr.add(padding)
    }

    #[inline]
    pub unsafe fn allocate_array_bool(this: *mut Self, count: usize) -> *mut bool {
        check_le!(count, usize::MAX / size_of::<bool>(), c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::allocate(this, count * size_of::<bool>(), align_of::<bool>()) as *mut bool
    }

    #[inline]
    pub unsafe fn allocate_array<T: Copy>(this: *mut Self, count: usize) -> *mut T {
        check_le!(count, usize::MAX / size_of::<T>(), c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::allocate(this, count.wrapping_mul(size_of::<T>()), align_of::<T>()) as *mut T
    }

    #[inline]
    pub unsafe fn make(this: *mut Self, args: *mut ModuleTypeIndex) -> *mut ContType {
        let memory = Self::allocate_array::<ContType>(this, 1);
        rt::new_at(memory, ContType::new(*args))
    }

    #[inline]
    pub unsafe fn make_value_type(
        this: *mut Self,
        args: *mut ValueType,
        args_2: *mut bool,
        args_3: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayType {
        let memory = Self::allocate_array::<ArrayType>(this, 1);
        rt::new_at(memory, ArrayType::new(*args, *args_2, *args_3))
    }

    #[inline]
    pub unsafe fn make_u32_ref(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut u32,
        args_3: *mut *mut ValueType,
        args_4: *mut *mut bool,
        args_5: *mut bool,
        args_6: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> *mut StructType {
        let memory = Self::allocate_array::<StructType>(this, 1);
        rt::new_at(memory, StructType::new(*args, *args_2, *args_3, *args_4, *args_5, *args_6))
    }

    #[inline]
    pub unsafe fn total_reserved_size(this: *const Self) -> usize {
        let mut size: usize = 0;
        for vec in rt::each(
            VectorU8VectorAllocator::begin_const(&raw const (*this).storage).__i,
            VectorU8VectorAllocator::end_const(&raw const (*this).storage).__i,
        ) {
            size = size.wrapping_add(size_of::<VectorWasmType>().wrapping_add(VectorWasmType::capacity(vec)));
        }
        size
    }

    #[inline(never)]
    pub unsafe fn expand_and_allocate(this: *mut Self, length: usize, align: usize) -> *mut u8 {
        Self::allocate_more_storage(this, length.wrapping_add(align).wrapping_sub(1));
        Self::allocate_unchecked(this, length, align)
    }

    #[inline(never)]
    pub unsafe fn allocate_more_storage(this: *mut Self, min_length: usize) {
        let new_length = min_length.max(if VectorU8VectorAllocator::empty(&raw const (*this).storage) {
            4 * (size_of::<Signature<ValueType>>() + 4)
        } else {
            VectorWasmType::capacity(VectorU8VectorAllocator::back(&raw mut (*this).storage))
        });
        rt::scoped!(VectorWasmType, new_storage = VectorWasmType::new());
        VectorWasmType::reserve_3(&raw mut new_storage, new_length);
        VectorU8VectorAllocator::push_back_move(&raw mut (*this).storage, &raw mut new_storage);
    }
}

impl modules_fuzztest::New<*mut WasmModuleSignatureStorage, false, (), (), (), false> for WasmModuleSignatureStorage {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { WasmModuleSignatureStorage::new_move(p1) }
}

/// Static representation of a module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModule {
    /// ================ Fields ===================================================
    /// The signature storage is also used to store the signatures of C++ functions
    /// called with the V8 fast API. These signatures are added during
    /// instantiation, so the `signature_storage` may be changed even when the
    /// `WasmModule` is already `const`.
    /// Accesses *after decoding* are synchronized via `signature_storage_mutex`.
    pub signature_storage: WasmModuleSignatureStorage,
    pub signature_storage_mutex: Mutex,
    /// start function, >= 0 if any
    pub start_function_index: i32,
    /// Size of the buffer required for all globals that are not imported and
    /// mutable.
    pub untagged_globals_buffer_size: u32,
    pub tagged_globals_buffer_size: u32,
    pub num_imported_globals: u32,
    pub num_imported_mutable_globals: u32,
    pub num_imported_functions: u32,
    pub num_imported_tables: u32,
    pub num_imported_tags: u32,
    /// excluding imported
    pub num_declared_functions: u32,
    /// This field is updated when decoding the functions. At this point in time
    /// with streaming compilation there can already be background threads running
    /// turbofan compilations which will read this to decide on inlining budgets.
    /// This can only happen with eager compilation as code execution only starts
    /// after the module has been fully decoded and therefore it does not affect
    /// production configurations.
    pub num_small_functions: AtomicU32,
    pub num_exported_functions: u32,
    /// From the DataCount section.
    pub num_declared_data_segments: u32,
    /// Position and size of the code section (payload only, i.e. without section
    /// ID and length).
    pub code: WireBytesRef,
    pub name: WireBytesRef,
    /// Position and size of the name section (payload only, i.e. without section
    /// ID and length).
    pub name_section: WireBytesRef,
    /// Set by the singleton TypeNamesProvider to avoid duplicate work.
    pub canonical_typenames_decoded: atomic<bool, AtomicBaseBool>,
    /// Set to true if this module has wasm-gc types in its type section.
    pub is_wasm_gc: bool,
    /// Set to true if this module has any shared elements other than memories.
    pub has_shared_part: bool,
    /// by type index
    pub types: VectorTypeDefinition,
    /// Maps each type index to its global (cross-module) canonical index as per
    /// isorecursive type canonicalization.
    pub isorecursive_canonical_type_ids: VectorCanonicalTypeIndex,
    pub functions: VectorWasmFunction,
    pub globals: VectorWasmGlobal,
    pub data_segments: VectorWasmDataSegment,
    pub tables: VectorWasmTable,
    pub memories: VectorWasmMemory,
    pub import_table: VectorWasmImport,
    pub export_table: VectorWasmExport,
    pub tags: VectorWasmTag,
    pub stringref_literals: VectorWasmStringRefLiteral,
    pub elem_segments: VectorWasmElemSegment,
    pub branch_hints: UnorderedMapBranchHintMap,
    pub compilation_priorities: MapCompilationPriority,
    pub instruction_frequencies: MapU32PairVectorU8,
    pub call_targets: MapU32PairVectorCallTargetVector,
    /// Protects the two fields below. Always lock this mutex before
    /// `type_feedback.mutex` to avoid deadlocks.
    pub compilation_hints_mutex: Mutex,
    /// When --wasm-generate-compilation-hints, we do not trigger tierup, so we
    /// need to know which functions would have been tiered up to mark them for
    /// optimization in the generated compilation hints.
    pub marked_for_tierup: UnorderedSetU32,
    /// When --wasm-generate-compilation-hints, we need to map feedback slots to
    /// offsets in the wire bytes to generate compilation hints. The key in the map
    /// is the function index. The index into the vector is the feedback slot
    /// index.
    pub feedback_slots_to_wire_byte_offsets: UnorderedMapU32Vector,
    /// Pairs of module offsets and mark id.
    pub inst_traces: VectorU32PairAllocatorU32,
    /// TODO(jkummerow): Rename.
    pub type_feedback: TypeFeedbackStorage,
    pub lazily_generated_names: LazilyGeneratedNames,
    pub debug_symbols: array<WasmDebugSymbols, 3>,
    pub build_id: WireBytesRef,
}

impl WasmModule {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazilyGeneratedNames::destroy(&raw mut (*this).lazily_generated_names);
        TypeFeedbackStorage::destroy(&raw mut (*this).type_feedback);
        VectorU32PairAllocatorU32::destroy(&raw mut (*this).inst_traces);
        UnorderedMapU32Vector::destroy_2(&raw mut (*this).feedback_slots_to_wire_byte_offsets);
        UnorderedSetU32::destroy(&raw mut (*this).marked_for_tierup);
        Mutex::destroy(&raw mut (*this).compilation_hints_mutex);
        MapU32PairVectorCallTargetVector::destroy_5(&raw mut (*this).call_targets);
        MapU32PairVectorU8::destroy::<TreeNodeU32PairVectorU8, ()>(&raw mut (*this).instruction_frequencies);
        MapCompilationPriority::destroy::<TreeNodeCompilationPriority, ()>(&raw mut (*this).compilation_priorities);
        UnorderedMapBranchHintMap::destroy_2(&raw mut (*this).branch_hints);
        VectorWasmElemSegment::destroy(&raw mut (*this).elem_segments);
        VectorWasmStringRefLiteral::destroy(&raw mut (*this).stringref_literals);
        VectorWasmTag::destroy(&raw mut (*this).tags);
        VectorWasmExport::destroy(&raw mut (*this).export_table);
        VectorWasmImport::destroy(&raw mut (*this).import_table);
        VectorWasmMemory::destroy(&raw mut (*this).memories);
        VectorWasmTable::destroy(&raw mut (*this).tables);
        VectorWasmDataSegment::destroy(&raw mut (*this).data_segments);
        VectorWasmGlobal::destroy(&raw mut (*this).globals);
        VectorWasmFunction::destroy(&raw mut (*this).functions);
        VectorCanonicalTypeIndex::destroy(&raw mut (*this).isorecursive_canonical_type_ids);
        VectorTypeDefinition::destroy(&raw mut (*this).types);
        Mutex::destroy(&raw mut (*this).signature_storage_mutex);
        WasmModuleSignatureStorage::destroy(&raw mut (*this).signature_storage);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmModule::destroy(this) }
}

impl WasmModule {
    /// ================ Interface for tests ======================================
    /// Tests sometimes add times iteratively instead of all at once via module
    /// decoding.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn add_type_for_testing(this: *mut Self, type_: TypeDefinition) {
        VectorTypeDefinition::push_back_5(&raw mut (*this).types, &raw const type_);
        if type_.supertype.base.valid() {
            // Set the subtyping depth. Outside of unit tests this is done by the
            // module decoder.
            (*VectorTypeDefinition::back(&raw mut (*this).types)).subtyping_depth =
                (*Self::type_(this, type_.supertype)).subtyping_depth.wrapping_add(1);
        }
        // Isorecursive canonical type will be computed later.
        VectorCanonicalTypeIndex::push_back_move_move(
            &raw mut (*this).isorecursive_canonical_type_ids,
            CanonicalTypeIndex { base: NO_SUPER_TYPE.base },
        );
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn add_signature_for_testing(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) {
        Self::add_type_for_testing(this, TypeDefinition::with_sig(sig, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_struct_type_for_testing(
        this: *mut Self,
        type_: *const StructType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) {
        Self::add_type_for_testing(this, TypeDefinition::with_type(type_, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_array_type_for_testing(
        this: *mut Self,
        type_: *const ArrayType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) {
        Self::add_type_for_testing(this, TypeDefinition::with_type_array_type(type_, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_cont_type_for_testing(
        this: *mut Self,
        type_: *const ContType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) {
        Self::add_type_for_testing(this, TypeDefinition::with_type_cont_type(type_, supertype, is_final, is_shared));
    }

    /// ================ Accessors ================================================
    #[inline]
    pub unsafe fn has_type(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < VectorTypeDefinition::size(&raw const (*this).types)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self, index: ModuleTypeIndex) -> *const TypeDefinition {
        VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)
    }

    #[inline]
    pub unsafe fn heap_type(this: *const Self, index: ModuleTypeIndex) -> HeapType {
        let t = Self::type_(this, index);
        HeapType::index(index, (*t).is_shared, RefTypeKind::ref_type_kind((*t).kind as u8), Exactness::AnySubtype)
    }

    #[inline]
    pub unsafe fn canonical_type_id(this: *const Self, index: ModuleTypeIndex) -> CanonicalTypeIndex {
        *VectorCanonicalTypeIndex::index_const(
            &raw const (*this).isorecursive_canonical_type_ids,
            index.base.index as usize,
        )
    }

    #[inline]
    pub unsafe fn canonical_type(this: *const Self, type_: ValueType) -> CanonicalValueType {
        if !type_.base.has_index() {
            return CanonicalValueType { base: type_.base };
        }
        type_.canonicalize(Self::canonical_type_id(this, type_.ref_index()))
    }

    #[inline]
    pub unsafe fn has_signature(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < VectorTypeDefinition::size(&raw const (*this).types)
            && (*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::FUNCTION
    }

    #[inline]
    pub unsafe fn signature(this: *const Self, index: ModuleTypeIndex) -> *const Signature<ValueType> {
        (*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).function_sig
    }

    #[inline]
    pub unsafe fn has_cont_type(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < VectorTypeDefinition::size(&raw const (*this).types)
            && (*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::CONT
    }

    #[inline]
    pub unsafe fn cont_type(this: *const Self, index: ModuleTypeIndex) -> *const ContType {
        *(*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).cont_type()
    }

    #[inline]
    pub unsafe fn canonical_sig_id(this: *const Self, index: ModuleTypeIndex) -> CanonicalTypeIndex {
        Self::canonical_type_id(this, index)
    }

    #[inline]
    pub unsafe fn has_struct(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < VectorTypeDefinition::size(&raw const (*this).types)
            && (*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::STRUCT
    }

    #[inline]
    pub unsafe fn struct_type(this: *const Self, index: ModuleTypeIndex) -> *const StructType {
        *(*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).struct_type()
    }

    #[inline]
    pub unsafe fn has_array(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < VectorTypeDefinition::size(&raw const (*this).types)
            && (*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::ARRAY
    }

    #[inline]
    pub unsafe fn array_type(this: *const Self, index: ModuleTypeIndex) -> *const ArrayType {
        *(*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).array_type()
    }

    #[inline]
    pub unsafe fn supertype(this: *const Self, index: ModuleTypeIndex) -> ModuleTypeIndex {
        (*VectorTypeDefinition::index_const(&raw const (*this).types, index.base.index as usize)).supertype
    }

    /// Linear search. Returns CanonicalTypeIndex::invalid() if types are empty.
    #[inline]
    pub unsafe fn max_canonical_type_index(this: *const Self) -> CanonicalTypeIndex {
        if VectorCanonicalTypeIndex::empty(&raw const (*this).isorecursive_canonical_type_ids) {
            return CanonicalTypeIndex::invalid();
        }
        *max_element::<__wrap_iter<*const CanonicalTypeIndex>>(
            VectorCanonicalTypeIndex::begin_const(&raw const (*this).isorecursive_canonical_type_ids),
            VectorCanonicalTypeIndex::end_const(&raw const (*this).isorecursive_canonical_type_ids),
        )
        .deref()
    }

    #[inline]
    pub unsafe fn get_compilation_priority(this: *const Self, func_index: u32) -> optional<CompilationPriority> {
        let iterator =
            MapCompilationPriority::find_const_u32(&raw const (*this).compilation_priorities, &raw const func_index);
        if eq_tree_const_iterator::<u32, CompilationPriority, TreeNodeCompilationPriority>(
            iterator,
            MapCompilationPriority::end_const_3(&raw const (*this).compilation_priorities),
        ) {
            return optional::new();
        }
        optional::from_v_2(
            (*__map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::arrow(&raw const iterator))
                .second,
        )
    }
}

impl rt::Destroy for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModule) { WasmModule::destroy(this) }
}

/// Interface to the storage (wire bytes) of a wasm module.
/// It is illegal for anyone receiving a ModuleWireBytes to store pointers based
/// on module_bytes, as this storage is only guaranteed to be alive as long as
/// this struct is alive.
/// As {ModuleWireBytes} is just a wrapper around a {base::Vector<const
/// uint8_t>}, it should generally be passed by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleWireBytes {
    pub module_bytes: ConstVector<u8>,
}

impl ModuleWireBytes {
    #[inline]
    pub unsafe fn new(module_bytes: ConstVector<u8>) -> Self { Self { module_bytes } }

    #[inline]
    pub unsafe fn with_start(start: *const u8, end: *const u8) -> Self {
        Self { module_bytes: ConstVector::<u8>::with_data(start, rt::ptr_diff(end, start) as i32 as usize) }
    }

    #[inline]
    pub unsafe fn get_function_bytes(self, function: *const WasmFunction) -> ConstVector<u8> {
        self.module_bytes.sub_vector((*function).code.offset() as usize, (*function).code.end_offset() as usize)
    }

    #[inline]
    pub unsafe fn module_bytes(self) -> ConstVector<u8> { self.module_bytes }

    #[inline]
    pub unsafe fn start(self) -> *const u8 { self.module_bytes.begin() }

    #[inline]
    pub unsafe fn length(self) -> usize { self.module_bytes.size() }
}

/// A helper for printing out the names of functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionName {
    pub func_index: i32,
    pub name: ConstVector<i8>,
}

/// Translate function index to the index relative to the first declared (i.e.
/// non-imported) function.
#[inline]
pub unsafe fn declared_function_index(module: *const WasmModule, func_index: i32) -> i32 {
    let declared_idx = func_index.wrapping_sub((*module).num_imported_functions as i32);
    declared_idx
}

/// TruncatedUserString makes it easy to output names up to a certain length, and
/// output a truncation followed by '...' if they exceed a limit.
/// Use like this:
///   TruncatedUserString<> name (pc, len);
///   printf("... %.*s ...", name.length(), name.start())
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncatedUserString {
    pub start: *const i8,
    pub length: i32,
    pub buffer: [i8; 50],
}

impl TruncatedUserString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: ConstVector<i8>) {
        Self::construct_with_start_2(this, name.begin(), name.size());
    }

    #[inline]
    pub unsafe fn construct_with_start(this: *mut Self, start: *const u8, len: usize) {
        Self::construct_with_start_2(this, start as *const i8, len);
    }

    #[inline]
    pub unsafe fn construct_with_start_2(this: *mut Self, start: *const i8, len: usize) {
        (*this).start = start;
        (*this).length = (len as i32).min(50);
        if len > 50 {
            rt::memcpy_inline(
                &raw mut (*this).buffer as *mut rt::c_void,
                start as *const rt::c_void,
                (50i32 - 3) as usize,
            );
            rt::memset_inline(
                (&raw mut (*this).buffer as *mut i8).add(50).sub(3) as *mut rt::c_void,
                b'.' as i32,
                3usize,
            );
            (*this).start = &raw mut (*this).buffer as *const i8;
        }
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *const i8 { (*this).start }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }
}

pub unsafe fn update_computed_information(memory: *mut WasmMemory) {
    let platform_max_pages =
        if WasmMemory::is_memory64(memory) { max_mem64_pages() } else { max_mem32_pages() } as usize;
    (*memory).min_memory_size = platform_max_pages.min((*memory).initial_pages as usize).wrapping_mul(WASM_PAGE_SIZE);
    (*memory).max_memory_size = platform_max_pages.min((*memory).maximum_pages).wrapping_mul(WASM_PAGE_SIZE);
    if !(*V8_FLAGS.p()).wasm_bounds_checks.to_bool() {
        (*memory).bounds_checks = BoundsCheckStrategy::NoBoundsChecks;
    } else if (*V8_FLAGS.p()).wasm_enforce_bounds_checks.to_bool() {
        // Explicit bounds checks requested via flag (for testing).
        (*memory).bounds_checks = BoundsCheckStrategy::ExplicitBoundsChecks;
    } else if WasmMemory::is_memory64(memory) && !(*V8_FLAGS.p()).wasm_memory64_trap_handling.to_bool() {
        (*memory).bounds_checks = BoundsCheckStrategy::ExplicitBoundsChecks;
    } else if is_trap_handler_enabled() {
        (*memory).bounds_checks = BoundsCheckStrategy::TrapHandler;
    } else {
        // If the trap handler is not enabled, fall back to explicit bounds checks.
        (*memory).bounds_checks = BoundsCheckStrategy::ExplicitBoundsChecks;
    }
}

// Ensure that the max subtyping depth can be stored in the TypeDefinition.
const _: () = assert!(V8_MAX_RTT_SUBTYPING_DEPTH <= u8::MAX as u32);

impl LazilyGeneratedNames {
    pub unsafe fn lookup_function_name(
        this: *mut Self,
        wire_bytes: ModuleWireBytes,
        function_index: u32,
    ) -> WireBytesRef {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if !(*this).has_functions {
            (*this).has_functions = true;
            decode_function_names(wire_bytes.module_bytes(), &raw mut (*this).function_names);
        }
        let result = AdaptiveMap::<WireBytesRef>::get(&raw const (*this).function_names, function_index);
        if result.is_null() {
            return WireBytesRef::new();
        }
        *result
    }

    pub unsafe fn has(this: *mut Self, function_index: u32) -> bool {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        !AdaptiveMap::<WireBytesRef>::get(&raw const (*this).function_names, function_index).is_null()
    }
}

/// Return the byte offset of the function identified by the given index.
/// The offset will be relative to the start of the module bytes.
/// Returns -1 if the function index is invalid.
pub unsafe fn get_wasm_function_offset(module: *const WasmModule, func_index: u32) -> i32 {
    let functions = &raw const (*module).functions;
    if func_index as usize >= VectorWasmFunction::size(functions) {
        return -1;
    }
    (*VectorWasmFunction::index_const(functions, func_index as usize)).code.offset() as i32
}

/// Returns the function containing the given byte offset.
/// Will return preceding function if the byte offset is not
/// contained within a function.
pub unsafe fn get_nearest_wasm_function(module: *const WasmModule, byte_offset: u32) -> i32 {
    let functions = &raw const (*module).functions;
    // Binary search for a function containing the given position.
    let mut left: i32 = 0; // inclusive
    let mut right = VectorWasmFunction::size(functions) as i32; // exclusive
    if right == 0 {
        return -1;
    }
    while right.wrapping_sub(left) > 1 {
        let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
        if (*VectorWasmFunction::index_const(functions, mid as usize)).code.offset() <= byte_offset {
            left = mid;
        } else {
            right = mid;
        }
    }
    left
}

/// Returns the function containing the given byte offset.
/// Returns -1 if the byte offset is not contained in any
/// function of this module.
pub unsafe fn get_containing_wasm_function(module: *const WasmModule, byte_offset: u32) -> i32 {
    let func_index = get_nearest_wasm_function(module, byte_offset);
    if func_index >= 0 {
        // If the found function does not contain the given position, return -1.
        let func = VectorWasmFunction::index_const(&raw const (*module).functions, func_index as usize);
        if byte_offset < (*func).code.offset() || byte_offset >= (*func).code.end_offset() {
            return -1;
        }
    }
    func_index
}

pub unsafe fn get_subtyping_depth(module: *const WasmModule, type_index: ModuleTypeIndex) -> i32 {
    let depth = (*WasmModule::type_(module, type_index)).subtyping_depth as i32;
    depth
}

impl LazilyGeneratedNames {
    pub unsafe fn add_for_testing(this: *mut Self, function_index: i32, name: WireBytesRef) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        AdaptiveMap::<WireBytesRef>::put(&raw mut (*this).function_names, function_index as u32, name);
    }
}

impl ModuleWireBytes {
    /// Get a string stored in the module bytes representing a name.
    pub unsafe fn get_name_or_null(this: *const Self, ref_: WireBytesRef) -> ConstVector<i8> {
        if !ref_.is_set() {
            // no name.
            return ConstVector::with_data(std::ptr::null::<i8>(), 0);
        }
        ConstVector::cast::<u8>((*this).module_bytes.sub_vector(ref_.offset() as usize, ref_.end_offset() as usize))
    }

    /// Get a string stored in the module bytes representing a function name.
    pub unsafe fn get_name_or_null_i32(
        this: *const Self,
        func_index: i32,
        module: *const WasmModule,
    ) -> ConstVector<i8> {
        Self::get_name_or_null(
            this,
            LazilyGeneratedNames::lookup_function_name(
                &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
                *this,
                func_index as u32,
            ),
        )
    }
}

pub unsafe fn print_wasm_function_name(os: *mut basic_ostream, name: *const WasmFunctionName) -> *mut basic_ostream {
    basic_ostream::shl_i32(print_str(os, c"#".as_ptr()), (*name).func_index);
    if !(*name).name.empty() {
        if !(*name).name.begin().is_null() {
            print_str(os, c":".as_ptr());
            basic_ostream::write(os, (*name).name.begin(), (*name).name.size() as isize);
        }
    } else {
        print_str(os, c"?".as_ptr());
    }
    os
}

impl WasmModule {
    /// ================ Constructors =============================================
    pub unsafe fn construct(this: *mut Self) {
        (*this).signature_storage = WasmModuleSignatureStorage::new();
        Mutex::construct(&raw mut (*this).signature_storage_mutex);
        (*this).start_function_index = -1;
        (*this).untagged_globals_buffer_size = 0;
        (*this).tagged_globals_buffer_size = 0;
        (*this).num_imported_globals = 0;
        (*this).num_imported_mutable_globals = 0;
        (*this).num_imported_functions = 0;
        (*this).num_imported_tables = 0;
        (*this).num_imported_tags = 0;
        (*this).num_declared_functions = 0;
        (*this).num_small_functions = AtomicU32::from_d(0);
        (*this).num_exported_functions = 0;
        (*this).num_declared_data_segments = 0;
        (*this).code = WireBytesRef::with_offset(0, 0);
        (*this).name = WireBytesRef::with_offset(0, 0);
        (*this).name_section = WireBytesRef::with_offset(0, 0);
        (*this).canonical_typenames_decoded = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).is_wasm_gc = false;
        (*this).has_shared_part = false;
        (*this).types = VectorTypeDefinition::new();
        (*this).isorecursive_canonical_type_ids = VectorCanonicalTypeIndex::new();
        (*this).functions = VectorWasmFunction::new();
        (*this).globals = VectorWasmGlobal::new();
        (*this).data_segments = VectorWasmDataSegment::new();
        (*this).tables = VectorWasmTable::new();
        (*this).memories = VectorWasmMemory::new();
        (*this).import_table = VectorWasmImport::new();
        (*this).export_table = VectorWasmExport::new();
        (*this).tags = VectorWasmTag::new();
        (*this).stringref_literals = VectorWasmStringRefLiteral::new();
        (*this).elem_segments = VectorWasmElemSegment::new();
        (*this).branch_hints = UnorderedMapBranchHintMap::new();
        MapCompilationPriority::construct(&raw mut (*this).compilation_priorities);
        MapU32PairVectorU8::construct(&raw mut (*this).instruction_frequencies);
        MapU32PairVectorCallTargetVector::construct(&raw mut (*this).call_targets);
        Mutex::construct(&raw mut (*this).compilation_hints_mutex);
        (*this).marked_for_tierup = UnorderedSetU32::new();
        (*this).feedback_slots_to_wire_byte_offsets = UnorderedMapU32Vector::new();
        (*this).inst_traces = VectorU32PairAllocatorU32::new();
        TypeFeedbackStorage::construct(&raw mut (*this).type_feedback);
        LazilyGeneratedNames::construct(&raw mut (*this).lazily_generated_names);
        (*this).debug_symbols = array::<WasmDebugSymbols, 3> {
            __elems: [
                WasmDebugSymbols { type_: WasmDebugSymbolsType::None_, external_url: WireBytesRef::new() },
                WasmDebugSymbols { type_: WasmDebugSymbolsType::None_, external_url: WireBytesRef::new() },
                WasmDebugSymbols { type_: WasmDebugSymbolsType::None_, external_url: WireBytesRef::new() },
            ],
        };
        (*this).build_id = WireBytesRef::new();
    }
}

impl Construct for WasmModule {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmModule::construct(this) }
}

impl WasmModule {
    pub unsafe fn signature_hash(
        this: *const Self,
        type_canonicalizer: *const TypeCanonicalizer,
        function_index: u32,
    ) -> usize {
        if function_index as usize >= VectorWasmFunction::size(&raw const (*this).functions) {
            return INVALID_WASM_SIGNATURE_HASH;
        }
        let canonical_type_id = Self::canonical_sig_id(
            this,
            (*VectorWasmFunction::index_const(&raw const (*this).functions, function_index as usize)).sig_index,
        );
        CanonicalSig::signature_hash(TypeCanonicalizer::lookup_function_signature(
            type_canonicalizer,
            canonical_type_id,
        ))
    }
}

pub unsafe fn is_wasm_codegen_allowed(isolate: *mut Isolate, context: DirectHandle<NativeContext>) -> bool {
    // TODO(wasm): Once wasm has its own CSP policy, we should introduce a
    // separate callback that includes information about the module about to be
    // compiled. For the time being, pass an empty string as placeholder for the
    // sources.
    let wasm_codegen_callback = Isolate::allow_wasm_code_gen_callback(isolate);
    if wasm_codegen_callback.is_some() {
        return rt::known(wasm_codegen_callback)(
            rt::same_bytes(Utils::to_local_native_context(context)),
            rt::same_bytes(Utils::to_local::<InternalizedString, String>(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))),
        );
    }
    true
}

pub unsafe fn error_string_for_codegen(
    isolate: *mut Isolate,
    context: DirectHandle<Context>,
) -> DirectHandle<string::String> {
    let error = Context::error_message_for_wasm_code_generation(context.arrow().arrow().arrow());
    Object::no_side_effects_to_string(isolate, error)
}

/// Converts the given {type} into a string representation that can be used in
/// reflective functions. Should be kept in sync with the {get_value_type} helper.
pub unsafe fn to_value_type_string(isolate: *mut Isolate, type_: ValueType) -> DirectHandle<string::String> {
    rt::temp!(t, basic_string<i8>);
    DirectHandle::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        <basic_string<i8>>::to_string_view({
            ValueTypeBase::name(t.p(), &raw const type_.base);
            t.live()
        }),
    ))
}

pub unsafe fn get_type_for_function(
    isolate: *mut Isolate,
    sig: *const Signature<ValueType>,
    for_tag: bool,
) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    // Extract values for the {ValueType[]} arrays.
    let mut param_index: i32 = 0;
    let param_count = Signature::<ValueType>::parameter_count(sig) as i32;
    let param_values = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        param_count as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let range = Signature::<ValueType>::parameters(sig);
    for type_ in rt::values(range.begin(), range.end()) {
        let type_value = to_value_type_string(isolate, type_);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            param_values.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            param_index as u32,
            TaggedObject::from_tagged_impl(type_value.deref().base.base),
            DEFAULT_MODE,
        );
        param_index = param_index.wrapping_add(1);
    }
    // Create the resulting {FunctionType} object.
    let object_function = DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate));
    let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        factory,
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let params = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
        factory,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(param_values),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let params_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"parameters".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ));
    let results_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"results".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(params_string),
        DirectHandle::<Object>::from_direct_handle_js_array(params),
        NONE,
    );
    // Now add the result types if needed.
    // With WasmFX, tags are allowed to have return types.
    if !(for_tag && !(*V8_FLAGS.p()).wasm_wasmfx.to_bool()) {
        let mut result_index: i32 = 0;
        let result_count = Signature::<ValueType>::return_count(sig) as i32;
        let result_values = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            result_count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let range_2 = Signature::<ValueType>::returns(sig);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            let type_value = to_value_type_string(isolate, type_);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                result_values.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                result_index as u32,
                TaggedObject::from_tagged_impl(type_value.deref().base.base),
                DEFAULT_MODE,
            );
            result_index = result_index.wrapping_add(1);
        }
        let results = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(result_values),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        JSObject::add_property(
            isolate,
            object,
            DirectHandle::<Name>::from_direct_handle(results_string),
            DirectHandle::<Object>::from_direct_handle_js_array(results),
            NONE,
        );
    }
    object
}

pub unsafe fn get_type_for_global(
    isolate: *mut Isolate,
    is_mutable: bool,
    unsafe_type: ValueType,
) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let object_function = DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate));
    let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        factory,
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mutable_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"mutable".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let value_string = DirectHandle::<string::String>::from_handle_internalized_string(
        FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>),
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(mutable_string),
        DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
            factory as *mut FactoryBase<Factory>,
            is_mutable,
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(value_string),
        DirectHandle::<Object>::from_direct_handle(to_value_type_string(isolate, unsafe_type)),
        NONE,
    );
    object
}

pub unsafe fn get_type_for_memory(
    isolate: *mut Isolate,
    min_size: u32,
    mut max_size: optional<usize>,
    mut shared: StrongAlias<SharedFlagTag, bool>,
    address_type: AddressType,
) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let object_function = DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate));
    let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        factory,
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let minimum_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"minimum".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let maximum_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"maximum".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let shared_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"shared".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ));
    let address_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"address".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(minimum_string),
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, min_size)),
        NONE,
    );
    if max_size.base.base.base.base.base.has_value() {
        let max: DirectHandle<UnionHeapNumberBigInt_4> = if matches!(address_type, AddressType::I32) {
            DirectHandle::<UnionHeapNumberBigInt_4>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
                Isolate,
                { AllocationType::Young as u8 },
            >(
                factory as *mut FactoryBase<Factory>,
                *optional::<usize>::deref_mut(&raw mut max_size) as u32,
            ))
        } else {
            DirectHandle::<UnionHeapNumberBigInt_4>::from_handle_bigint(BigInt::from_uint64::<Isolate, Factory>(
                isolate,
                *optional::<usize>::deref_mut(&raw mut max_size),
                AllocationType::Young,
            ))
        };
        JSObject::add_property(
            isolate,
            object,
            DirectHandle::<Name>::from_direct_handle(maximum_string),
            DirectHandle::<Object>::from_direct_handle_numeric(max),
            NONE,
        );
    }
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(shared_string),
        DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
            factory as *mut FactoryBase<Factory>,
            *StrongAlias::<SharedFlagTag, bool>::value(&raw mut shared),
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(address_string),
        DirectHandle::<Object>::from_handle_string(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8>::from_s(address_type_to_str(address_type)),
        )),
        NONE,
    );
    object
}

pub unsafe fn get_type_for_table(
    isolate: *mut Isolate,
    type_: ValueType,
    min_size: u32,
    mut max_size: optional<usize>,
    address_type: AddressType,
) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let element: DirectHandle<string::String> = {
        rt::temp!(t, basic_string<i8>);
        ValueTypeBase::name(t.p(), &raw const type_.base);
        DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
            factory,
            <basic_string<i8>>::to_string_view(t.live()),
        ))
    };
    let object_function = DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate));
    let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        factory,
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let element_string =
        DirectHandle::<string::String>::from_handle_internalized_string(FactoryBase::<Factory>::element_string::<
            Isolate,
        >(factory as *mut FactoryBase<Factory>));
    let minimum_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"minimum".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let maximum_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"maximum".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let address_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"address".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(element_string),
        DirectHandle::<Object>::from_direct_handle(element),
        NONE,
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(minimum_string),
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, min_size)),
        NONE,
    );
    if max_size.base.base.base.base.base.has_value() {
        let max: DirectHandle<UnionHeapNumberBigInt_4> = if matches!(address_type, AddressType::I32) {
            DirectHandle::<UnionHeapNumberBigInt_4>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
                Isolate,
                { AllocationType::Young as u8 },
            >(
                factory as *mut FactoryBase<Factory>,
                *optional::<usize>::deref_mut(&raw mut max_size) as u32,
            ))
        } else {
            DirectHandle::<UnionHeapNumberBigInt_4>::from_handle_bigint(BigInt::from_uint64::<Isolate, Factory>(
                isolate,
                *optional::<usize>::deref_mut(&raw mut max_size),
                AllocationType::Young,
            ))
        };
        JSObject::add_property(
            isolate,
            object,
            DirectHandle::<Name>::from_direct_handle(maximum_string),
            DirectHandle::<Object>::from_direct_handle_numeric(max),
            NONE,
        );
    }
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::<Name>::from_direct_handle(address_string),
        DirectHandle::<Object>::from_handle_string(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8>::from_s(address_type_to_str(address_type)),
        )),
        NONE,
    );
    object
}

pub unsafe fn get_imports(
    isolate: *mut Isolate,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let module_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"module".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ));
    let name_string = DirectHandle::<string::String>::from_handle_internalized_string(
        FactoryBase::<Factory>::name_string(factory as *mut FactoryBase<Factory>),
    );
    let kind_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"kind".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    let function_string =
        DirectHandle::<string::String>::from_handle_internalized_string(FactoryBase::<Factory>::function_string_2::<
            Isolate,
        >(factory as *mut FactoryBase<Factory>));
    let table_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"table".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ));
    let memory_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"memory".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ));
    let global_string = DirectHandle::<string::String>::from_handle_internalized_string(
        FactoryBase::<Factory>::global_string::<Isolate>(factory as *mut FactoryBase<Factory>),
    );
    let tag_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"tag".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ));
    // Create the result array.
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
    );
    let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    let num_imports = VectorWasmImport::size(&raw const (*module).import_table) as i32;
    let array_object = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
        factory,
        ElementsKind::PACKED_ELEMENTS,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    let storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        num_imports as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    JSArray::set_content(
        isolate,
        array_object,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(storage),
    );
    let object_function = DirectHandle::<JSFunction>::with_object(
        Context::object_function(Isolate::native_context(isolate).arrow().arrow() as *const Context),
        isolate,
    );
    // Populate the result array.
    let well_known_imports = &raw const (*(module as *mut WasmModule)).type_feedback.well_known_imports;
    let magic_string_constants = CompileTimeImports::constants_module_const(NativeModule::compile_imports(
        CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module),
    ));
    let has_magic_string_constants = CompileTimeImports::contains(
        NativeModule::compile_imports(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)),
        CompileTimeImport::StringConstants,
    );
    let mut cursor: i32 = 0;
    for index in 0..num_imports {
        let import = VectorWasmImport::index_const(&raw const (*module).import_table, index as usize);
        let entry = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            object_function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut import_kind = DirectHandle::<string::String>::new();
        match (*import).kind {
            EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                if is_compile_time_import((*well_known_imports).get((*import).index as i32)) {
                    continue;
                }
                // Since {EXTERNAL_EXACT_FUNCTION} is still a function import, it
                // uses the string "function" here.
                import_kind = function_string;
            }
            EXTERNAL_TABLE => {
                import_kind = table_string;
            }
            EXTERNAL_MEMORY => {
                import_kind = memory_string;
            }
            EXTERNAL_GLOBAL => {
                if has_magic_string_constants
                    && (*import).module_name.length() as usize == <basic_string<i8>>::size(magic_string_constants)
                    && equal_str(
                        <basic_string<i8>>::begin_const(magic_string_constants),
                        <basic_string<i8>>::end_const(magic_string_constants),
                        wire_bytes.begin().offset((*import).module_name.offset() as isize),
                    )
                {
                    continue;
                }
                import_kind = global_string;
            }
            EXTERNAL_TAG => {
                import_kind = tag_string;
            }
            _ => {}
        }
        let import_module = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            wire_bytes,
            (*import).module_name,
            InternalizeString::Internalize,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let import_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            wire_bytes,
            (*import).field_name,
            InternalizeString::Internalize,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::<Name>::from_direct_handle(module_string),
            DirectHandle::<Object>::from_direct_handle(import_module),
            NONE,
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::<Name>::from_direct_handle(name_string),
            DirectHandle::<Object>::from_direct_handle(import_name),
            NONE,
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::<Name>::from_direct_handle(kind_string),
            DirectHandle::<Object>::from_direct_handle(import_kind),
            NONE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            cursor as u32,
            TaggedObject::from_tagged_impl(entry.deref().base.base),
            DEFAULT_MODE,
        );
        cursor = cursor.wrapping_add(1);
    }
    JSArray::set_length(array_object.arrow().arrow().arrow(), Smi::from_int(cursor));
    // Make sure that values after the cursor are holes.
    for _ in cursor..num_imports {
        FixedArray::set_the_hole(storage.arrow().arrow().arrow(), isolate, cursor as u32);
        cursor = cursor.wrapping_add(1);
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array_object.deref()));
    array_object
}

pub unsafe fn get_exports(
    isolate: *mut Isolate,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let name_string = DirectHandle::<string::String>::from_handle_internalized_string(
        FactoryBase::<Factory>::name_string(factory as *mut FactoryBase<Factory>),
    );
    let kind_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"kind".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    let function_string =
        DirectHandle::<string::String>::from_handle_internalized_string(FactoryBase::<Factory>::function_string_2::<
            Isolate,
        >(factory as *mut FactoryBase<Factory>));
    let table_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"table".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ));
    let memory_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"memory".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ));
    let global_string = DirectHandle::<string::String>::from_handle_internalized_string(
        FactoryBase::<Factory>::global_string::<Isolate>(factory as *mut FactoryBase<Factory>),
    );
    let tag_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"tag".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ));
    // Create the result array.
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
    );
    let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    let num_exports = VectorWasmExport::size(&raw const (*module).export_table) as i32;
    let array_object = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
        factory,
        ElementsKind::PACKED_ELEMENTS,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    let storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        num_exports as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    JSArray::set_content(
        isolate,
        array_object,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(storage),
    );
    let object_function = DirectHandle::<JSFunction>::with_object(
        Context::object_function(Isolate::native_context(isolate).arrow().arrow() as *const Context),
        isolate,
    );
    // Populate the result array.
    for index in 0..num_exports {
        let exp = VectorWasmExport::index_const(&raw const (*module).export_table, index as usize);
        let export_kind: DirectHandle<string::String> = match (*exp).kind {
            EXTERNAL_FUNCTION => function_string,
            EXTERNAL_TABLE => table_string,
            EXTERNAL_MEMORY => memory_string,
            EXTERNAL_GLOBAL => global_string,
            EXTERNAL_TAG => tag_string,
            _ => unreachable!(),
        };
        let entry = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            object_function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let export_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)),
            (*exp).name,
            InternalizeString::NoInternalize,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::<Name>::from_direct_handle(name_string),
            DirectHandle::<Object>::from_direct_handle(export_name),
            NONE,
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::<Name>::from_direct_handle(kind_string),
            DirectHandle::<Object>::from_direct_handle(export_kind),
            NONE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            index as u32,
            TaggedObject::from_tagged_impl(entry.deref().base.base),
            DEFAULT_MODE,
        );
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array_object.deref()));
    array_object
}

pub unsafe fn get_custom_sections(
    isolate: *mut Isolate,
    module_object: DirectHandle<WasmModuleObject>,
    name: DirectHandle<string::String>,
    thrower: *mut ErrorThrower,
) -> DirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
    );
    let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    rt::object!(VectorCustomSectionOffset, custom_sections = decode_custom_sections(wire_bytes));
    rt::scoped!(DirectHandleVector<Object>, matching_sections = DirectHandleVector::<Object>::new(isolate));
    // Gather matching sections.
    for section in rt::each(
        VectorCustomSectionOffset::begin(custom_sections).__i,
        VectorCustomSectionOffset::end(custom_sections).__i,
    ) {
        let section_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            wire_bytes,
            (*section).name,
            InternalizeString::NoInternalize,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        if !string::String::equals(name.arrow().arrow().arrow(), section_name.deref()) {
            continue;
        }
        // Make a copy of the payload data in the section.
        let size = (*section).payload.length() as usize;
        let result =
            MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(Factory::new_js_array_buffer_and_backing_store(
                Isolate::factory(isolate),
                size,
                StrongAlias::<InitializedFlagTag, bool>::from_move(false),
                AllocationType::Young,
            ));
        let mut array_buffer = DirectHandle::<JSArrayBuffer>::new();
        if !result.to_handle(&raw mut array_buffer) {
            ErrorThrower::range_error(thrower, c"out of memory allocating custom section data".as_ptr(), rt::va!());
            return DirectHandle::new();
        }
        rt::memcpy(
            JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()),
            wire_bytes.begin().offset((*section).payload.offset() as isize) as *const rt::c_void,
            (*section).payload.length() as usize,
        );
        DirectHandleVector::<Object>::push_back(
            &raw mut matching_sections,
            DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
        );
    }
    let num_custom_sections = DirectHandleVector::<Object>::size(&raw const matching_sections) as i32;
    let array_object = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
        factory,
        ElementsKind::PACKED_ELEMENTS,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    let storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        num_custom_sections as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    JSArray::set_content(
        isolate,
        array_object,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(storage),
    );
    for i in 0..num_custom_sections {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            (*DirectHandleVector::<Object>::index(&raw mut matching_sections, i as usize)).deref_object(),
            DEFAULT_MODE,
        );
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array_object.deref()));
    array_object
}

/// Get the source position from a given function index and byte offset.
/// Get the source position from a given function index and wire bytes offset
/// (relative to the function entry).
pub unsafe fn get_source_position(module: *const WasmModule, func_index: u32, byte_offset: u32) -> i32 {
    // Add the function's start offset to make a module-relative position.
    (byte_offset as i32).wrapping_add(get_wasm_function_offset(module, func_index))
}

impl WasmModule {
    /// No tracing.
    pub unsafe fn estimate_stored_size(this: *const Self) -> usize {
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        // --
        size_of::<Self>()
            .wrapping_add(content_size::<TypeDefinition>(&raw const (*this).types))
            .wrapping_add(content_size::<CanonicalTypeIndex>(&raw const (*this).isorecursive_canonical_type_ids))
            .wrapping_add(content_size::<WasmFunction>(&raw const (*this).functions))
            .wrapping_add(content_size::<WasmGlobal>(&raw const (*this).globals))
            .wrapping_add(content_size::<WasmDataSegment>(&raw const (*this).data_segments))
            .wrapping_add(content_size::<WasmTable>(&raw const (*this).tables))
            .wrapping_add(content_size::<WasmMemory>(&raw const (*this).memories))
            .wrapping_add(content_size::<WasmImport>(&raw const (*this).import_table))
            .wrapping_add(content_size::<WasmExport>(&raw const (*this).export_table))
            .wrapping_add(content_size::<WasmTag>(&raw const (*this).tags))
            .wrapping_add(content_size::<WasmStringRefLiteral>(&raw const (*this).stringref_literals))
            .wrapping_add(content_size::<WasmElemSegment>(&raw const (*this).elem_segments))
            .wrapping_add(content_size_map_2::<u32, BranchHintMap, hash<u32>>(&raw const (*this).branch_hints))
            .wrapping_add(content_size_map::<u32, CompilationPriority>(&raw const (*this).compilation_priorities))
            .wrapping_add(content_size_map::<u32, VectorU32PairAllocatorU8>(&raw const (*this).instruction_frequencies))
            .wrapping_add(content_size_map::<u32, VectorU32PairAllocatorCallTargetVector>(
                &raw const (*this).call_targets,
            ))
            .wrapping_add(content_size::<pair<u32, u32>>(&raw const (*this).inst_traces))
    }
}

impl LazilyGeneratedNames {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(&raw const (*this).function_names)
    }
}

impl TypeFeedbackStorage {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        // Not including sizeof(TFS) because that's contained in sizeof(WasmModule).
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        let mut result =
            content_size_map_2::<u32, FunctionTypeFeedback, hash<u32>>(&raw const (*this).feedback_for_function);
        let mut begin = UnorderedMapFunctionTypeFeedback::begin_const(&raw const (*this).feedback_for_function);
        let end = UnorderedMapFunctionTypeFeedback::end_const(&raw const (*this).feedback_for_function);
        while !eq_hash_const_iterator::<u32, FunctionTypeFeedback>(begin, end) {
            let parts = begin.deref();
            let feedback = &raw const (*parts).second;
            result = result.wrapping_add(content_size_call_site_feedback(&raw const (*feedback).feedback_vector));
            result = result.wrapping_add(
                <UniqueArray<u32>>::size(&raw const (*feedback).call_targets).wrapping_mul(size_of::<u32>()),
            );
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeFunctionTypeFeedback>>::inc(&raw mut begin);
        }
        result =
            result.wrapping_add(content_size_map_2::<u32, u32, hash<u32>>(&raw const (*this).deopt_count_for_function));
        // The size of {well_known_imports} can only be estimated at the WasmModule
        // level.
        if (*V8_FLAGS.p()).trace_wasm_offheap_memory.to_bool() {
            print_f(c"TypeFeedback: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl WasmModule {
    /// With tracing.
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result = Self::estimate_stored_size(this);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).signature_storage_mutex));
            result = result.wrapping_add(WasmModuleSignatureStorage::total_reserved_size(
                &raw const (*(this as *mut Self)).signature_storage,
            ));
        }
        result = result.wrapping_add(TypeFeedbackStorage::estimate_current_memory_consumption(
            &raw const (*(this as *mut Self)).type_feedback,
        ));
        // For type_feedback.well_known_imports:
        result = result.wrapping_add((*this).num_imported_functions as usize * size_of::<WellKnownImport>());
        result = result.wrapping_add(LazilyGeneratedNames::estimate_current_memory_consumption(
            &raw const (*(this as *mut Self)).lazily_generated_names,
        ));
        {
            let _compilation_hints_mutex_guard =
                rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).compilation_hints_mutex));
            result = result.wrapping_add(content_size_unordered_set::<u32, hash<u32>>(
                &raw const (*(this as *mut Self)).marked_for_tierup,
            ));
            result = result.wrapping_add(content_size_map_2::<u32, VectorU32Allocator, hash<u32>>(
                &raw const (*(this as *mut Self)).feedback_slots_to_wire_byte_offsets,
            ));
        }
        if (*V8_FLAGS.p()).trace_wasm_offheap_memory.to_bool() {
            print_f(c"WasmModule: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

/// Print the signature into the given {buffer}, using {delimiter} as separator
/// between parameter types and return types. If {buffer} is non-empty, it will
/// be null-terminated, even if the signature is cut off. Returns the number of
/// characters written, excluding the terminating null-byte.
pub unsafe fn print_signature(mut buffer: Vector<i8>, sig: *const CanonicalSig, delimiter: i8) -> usize {
    if buffer.empty() {
        return 0;
    }
    let old_size = buffer.size();
    let append_char = PrintSignatureClosure { buffer: &raw mut buffer };
    let range = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
    for t in rt::values(range.begin(), range.end()) {
        PrintSignatureClosure::call(&raw const append_char, t.base.short_name());
    }
    PrintSignatureClosure::call(&raw const append_char, delimiter);
    let range_2 = Signature::<CanonicalValueType>::returns(sig as *const Signature<CanonicalValueType>);
    for t in rt::values(range_2.begin(), range_2.end()) {
        PrintSignatureClosure::call(&raw const append_char, t.base.short_name());
    }
    *buffer.index(0) = 0;
    old_size.wrapping_sub(buffer.size())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintSignatureClosure {
    pub buffer: *mut Vector<i8>,
}

impl PrintSignatureClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) {
        if (*(*this).buffer).size() == 1 {
            // Keep last character for '\0'.
            return;
        }
        *(*(*this).buffer).index(0) = c;
        Vector::<i8>::add_assign((*this).buffer, 1);
    }
}

/// Translate from function index to jump table offset.
pub unsafe fn jump_table_offset(module: *const WasmModule, func_index: i32) -> i32 {
    JumpTableAssembler::jump_slot_index_to_offset(declared_function_index(module, func_index) as u32) as i32
}

pub unsafe fn get_wire_bytes_hash(wire_bytes: ConstVector<u8>) -> usize {
    StringHasher::hash_sequential_string_i8(
        wire_bytes.begin() as *const i8,
        wire_bytes.size() as u32,
        HashSeed::default(),
        std::ptr::null_mut::<optional<bool>>(),
    ) as usize
}

/// Get the required number of feedback slots for a function.
pub unsafe fn num_feedback_slots(module: *const WasmModule, func_index: i32) -> i32 {
    let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
    let it = UnorderedMapFunctionTypeFeedback::find_u32(
        &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function,
        &(func_index as u32),
    );
    if unordered_map::eq::<u32, FunctionTypeFeedback>(
        it,
        UnorderedMapFunctionTypeFeedback::end(
            &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function,
        ),
    ) {
        // The first slot is reserved for total invocation count.
        return FeedbackConstants::HEADER_SLOTS;
    }
    // The number of call instructions is capped by max function size.
    const {
        assert!(
            (V8_MAX_WASM_FUNCTION_SIZE * FeedbackConstants::SLOTS_PER_INSTRUCTION as usize
                + FeedbackConstants::HEADER_SLOTS as usize)
                < i32::MAX as usize
        )
    };
    // The first slot is reserved for total invocation count.
    FeedbackConstants::SLOTS_PER_INSTRUCTION
        .wrapping_mul(<UniqueArray<u32>>::size(&raw const (*it.arrow()).second.call_targets) as i32)
        .wrapping_add(FeedbackConstants::HEADER_SLOTS)
}
