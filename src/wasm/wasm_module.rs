// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module.cc, src/wasm/wasm-module.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::include::v8_primitive::String;
use crate::lib::unordered_map;
use crate::lib::algorithm::max_element;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBool, __atomic_base, atomic};
use crate::lib::functional::less;
use crate::lib::map::{
    CompilationPriorities, MapU32PairCallTargetVector, MapU32PairU8, MapWireBytesRef, eq, eq_tree_const_iterator, map,
    ne,
};
use crate::lib::memory::{NewWithEntryIndex, allocator, default_delete, unique_ptr};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeWireBytesRef;
use crate::lib::unordered_map::{
    BranchHintInfo, UnorderedMapFunctionTypeFeedback, UnorderedMapU32U32, UnorderedMapU32Vector, eq_hash_const_iterator,
};
use crate::lib::unordered_set::UnorderedSetU32;
use crate::lib::utility::{make_pair, make_pair_4, pair};
use crate::lib::vector::{VectorU32PairU32, VectorU8Vector, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_le, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::strong_alias::{InitializedFlag, SharedFlag};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of_vector_2};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{AllocationHint, AllocationType, INVALID_WASM_SIGNATURE_HASH, NewJSObjectType};
use crate::src::compiler::operator::OpShl;
use crate::src::copies::lib::algorithm::equal_str;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::ArrayStorageAllocationMode;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::string;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::Numeric;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::utils::printf;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::wasm::module_decoder::{CustomSectionOffset, decode_custom_sections, decode_function_names};
use crate::src::wasm::std_object_sizes::{
    content_size, content_size_call_site_feedback, content_size_map, content_size_map_2, content_size_unordered_set,
};
use crate::src::wasm::struct_types::{ArrayType, ContType, StructType};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, NO_TYPE,
    RefTypeKind, TypeIndex, ValueType, WASM_BOTTOM, WASM_VOID,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
    ImportExportKindCode, WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};
use crate::src::wasm::wasm_features::CompileTimeImport;
use crate::src::wasm::wasm_limits::{V8_MAX_RTT_SUBTYPING_DEPTH, V8_MAX_WASM_FUNCTION_SIZE};
use crate::src::wasm::wasm_objects::{FeedbackConstants, InternalizeString, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList, is_compile_time_import};
use crate::src::zone::zone_containers::NewWithSig;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_usize};

impl AddressType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::I64 as u8 {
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
pub unsafe fn address_type_to_str(address_type: AddressType) -> Ptr<i8> {
    (if matches!(address_type, AddressType::I32) {
        Ptr::new(rt::literal(b"i32\0"))
    } else {
        Ptr::new(rt::literal(b"i64\0"))
    })
    .cast()
}

#[inline]
pub unsafe fn print_address_type(os: Ptr<ostream>, address_type: AddressType) -> Ptr<ostream> {
    print_str(os, address_type_to_str(address_type))
}

rt::forward!(Ptr<ostream> as OpShl<AddressType>: op_shl(os: Self, address_type: AddressType) -> Self = print_address_type);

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
    // DCHECK_IMPLIES(offset == 0, length == 0);
    // DCHECK_LE(offset, offset + length);  // no uint32_t overflow.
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

rt::forward!(WireBytesRef as New: new() -> Self = Self::new);

/// Static representation of a wasm function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunction {
    /// signature of the function.
    pub sig: Ptr<FunctionSig>,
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
            sig: Ptr::null(),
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

rt::forward!(WasmFunction as New: new() -> Self = Self::new);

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
    pub shared: SharedFlag,
    pub imported: bool,
    pub exported: bool,
    pub initializer_ends_with_struct_new: bool,
}

impl WasmGlobal {
    /// Used for non-imported or non-mutable globals: Index into the instance's
    /// `tagged_globals_buffer` or `untagged_globals_buffer`.
    #[inline(always)]
    pub unsafe fn index_in_buffer(&self) -> Ptr<u32> {
        Ptr::new(&raw const self.mutable_imported_global_index as *mut u32)
    }
}

/// Static representation of a wasm tag type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTag {
    /// type signature of the tag.
    pub sig: Ptr<FunctionSig>,
    pub sig_index: ModuleTypeIndex,
}

impl WasmTag {
    #[inline]
    pub unsafe fn new(sig: Ptr<FunctionSig>, sig_index: ModuleTypeIndex) -> Self { Self { sig, sig_index } }

    #[inline]
    pub unsafe fn to_function_sig(self) -> Ptr<FunctionSig> { self.sig }
}

rt::forward!(WasmTag as NewWithObject<Ptr<FunctionSig>, ModuleTypeIndex>: new(sig: Ptr<FunctionSig>, sig_index: ModuleTypeIndex) -> Self = Self::new);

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
    pub is_shared: SharedFlag,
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
            is_shared: SharedFlag::new(false),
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

rt::forward!(WasmMemory as New: new() -> Self = Self::new);

impl WasmMemory {
    #[inline]
    pub unsafe fn is_memory64(&self) -> bool { matches!(self.address_type, AddressType::I64) }

    #[inline]
    pub unsafe fn can_grow(&self) -> bool { self.initial_pages as usize != self.maximum_pages }

    #[inline]
    pub unsafe fn can_move(&self) -> bool {
        // Memories that can't grow have no reason to move.
        // Trap handler enabled memories never move.
        // Shared memories can only be grown in-place.
        self.can_grow() && !matches!(self.bounds_checks, BoundsCheckStrategy::TrapHandler) && !*self.is_shared.to_ref()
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

rt::forward!(WasmStringRefLiteral as NewWithZone<WireBytesRef, false, (), (), (), false>: new(source: WireBytesRef) -> Self = Self::new);

/// Static representation of a wasm data segment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDataSegment {
    /// true if copied automatically during instantiation.
    pub active: bool,
    pub shared: SharedFlag,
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
        is_shared: SharedFlag,
        memory_index: u32,
        dest_addr: ConstantExpression,
        source: WireBytesRef,
    ) -> Self {
        Self { active: is_active, shared: is_shared, memory_index, dest_addr, source }
    }

    #[inline]
    pub unsafe fn passive_for_testing() -> Self {
        Self::new(false, SharedFlag::new(false), 0, ConstantExpression::new(), WireBytesRef::new())
    }
}

rt::forward!(WasmDataSegment as NewWithEntryIndex<bool, SharedFlag, u32, ConstantExpression, WireBytesRef>: new(is_active: bool, is_shared: SharedFlag, memory_index: u32, dest_addr: ConstantExpression, source: WireBytesRef) -> Self = Self::new);

/// Static representation of wasm element segment (table initializer).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmElemSegment {
    pub status: WasmElemSegmentStatus,
    pub shared: SharedFlag,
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
        shared: SharedFlag,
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
        shared: SharedFlag,
        type_: ValueType,
        element_type: ElementType,
        element_count: u32,
        elements_wire_bytes_offset: u32,
    ) -> Self {
        rt::dcheck!(!matches!(status, WasmElemSegmentStatus::StatusActive));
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
            shared: SharedFlag::new(false),
            type_: WASM_BOTTOM.to_value_type(),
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

pub type IndirectNameMap = AdaptiveMap<NameMap>;

impl IndirectNameMap {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.map.destroy::<(), (), (), ()>();
        self.vector.destroy_2();
    }

    #[inline]
    pub unsafe fn put_name_map(&self, key: u32, value: Ptr<NameMap>) {
        // DCHECK(mode == Initializing);
        // DCHECK_LE(key, MAX_KEY);
        rt::temp!(t, pair<u32, NameMap>);
        self.map.insert_pair({
            make_pair_4::<Ptr<u32>, NameMap, u32, _, _>(t.p(), key, value);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn get(&self, key: u32) -> Ptr<NameMap> {
        if matches!(self.mode, AdaptiveMapMode::Dense) {
            if key as usize >= self.vector.size() {
                return Ptr::null();
            }
            if !self.vector.index(key as usize).is_set() {
                return Ptr::null();
            }
            self.vector.index(key as usize)
        } else {
            // DCHECK(mode == Sparse || mode == Initializing);
            let it = self.map.find_mut(key.p());
            if eq(it, self.map.end_mut()) {
                return Ptr::null();
            }
            it.arrow().second.p()
        }
    }

    pub unsafe fn finish_initialization(&self) {
        let mut count: u32 = 0;
        let mut max: u32 = 0;
        // DCHECK_EQ(mode, Initializing);
        let range = self.map.deref();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while ne(begin, end) {
            let entry = begin.deref();
            count = count.wrapping_add(1);
            max = max.max(entry.first);
            begin.inc();
        }
        if count >= max.wrapping_add(1) / LOAD_FACTOR {
            self.m().mode = AdaptiveMapMode::Dense;
            self.vector.resize_usize_2(max.wrapping_add(1) as usize);
            let range_2 = self.map.deref();
            let begin_2 = range_2.begin_mut();
            let end_2 = range_2.end_mut();
            while ne(begin_2, end_2) {
                let entry = begin_2.deref();
                self.vector.index_mut(entry.first as usize).assign_move(entry.second.p());
                begin_2.inc();
            }
            self.map.reset::<(), (), (), ()>(Ptr::null());
        } else {
            self.m().mode = AdaptiveMapMode::Sparse;
        }
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result = content_size(self.vector.p());
        for inner_map in rt::each(self.vector.begin().__i, self.vector.end().__i) {
            result = result.wrapping_add(inner_map.estimate_current_memory_consumption());
        }
        if self.map.to_bool() {
            result = result.wrapping_add(content_size_map(self.map.deref()));
            let range = self.map.deref();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while ne(begin, end) {
                let parts = begin.deref();
                let inner_map = parts.second.p();
                result = result.wrapping_add(inner_map.estimate_current_memory_consumption());
                begin.inc();
            }
        }
        result
    }
}

pub type NameMap = AdaptiveMap<WireBytesRef>;

impl NameMap {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.map.destroy::<(), (), (), ()>();
        self.vector.destroy();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().mode = AdaptiveMapMode::Initializing;
        self.m().vector = vector::<WireBytesRef, allocator<WireBytesRef>>::new();
        self.m().map = unique_ptr::<MapWireBytesRef, default_delete<MapWireBytesRef>>::new();
        self.assign_move(other);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().mode = other.mode;
        self.vector.swap(other.vector.p());
        self.map.swap(other.map.p());
        self.p()
    }

    #[inline]
    pub unsafe fn put(&self, key: u32, value: WireBytesRef) {
        // DCHECK(mode == Initializing);
        // DCHECK_LE(key, MAX_KEY);
        self.map.insert_pair_pair::<TreeNodeWireBytesRef, ()>(Ptr::to(&mut make_pair::<
            Ptr<u32>,
            Ptr<WireBytesRef>,
            _,
            _,
            u32,
            WireBytesRef,
        >(key, value)));
    }

    #[inline]
    pub unsafe fn get(&self, key: u32) -> Ptr<WireBytesRef> {
        if matches!(self.mode, AdaptiveMapMode::Dense) {
            if key as usize >= self.vector.size() {
                return Ptr::null();
            }
            if !self.vector.index(key as usize).is_set() {
                return Ptr::null();
            }
            self.vector.index(key as usize)
        } else {
            // DCHECK(mode == Sparse || mode == Initializing);
            let it = self.map.find_mut_2(key.p());
            if eq(it, self.map.end_mut_4()) {
                return Ptr::null();
            }
            it.arrow().second.p()
        }
    }

    #[inline]
    pub unsafe fn has(&self, key: u32) -> bool {
        if matches!(self.mode, AdaptiveMapMode::Dense) {
            (key as usize) < self.vector.size() && self.vector.index(key as usize).is_set()
        } else {
            ne(self.map.find_mut_2(key.p()), self.map.end_mut_4())
        }
    }

    pub unsafe fn finish_initialization(&self) {
        let mut count: u32 = 0;
        let mut max: u32 = 0;
        // DCHECK_EQ(mode, Initializing);
        let range = self.map.deref();
        let begin = range.begin_mut_4();
        let end = range.end_mut_4();
        while ne(begin, end) {
            let entry = begin.deref();
            count = count.wrapping_add(1);
            max = max.max(entry.first);
            begin.inc();
        }
        if count >= max.wrapping_add(1) / LOAD_FACTOR {
            self.m().mode = AdaptiveMapMode::Dense;
            self.vector.resize(max.wrapping_add(1) as usize);
            let range_2 = self.map.deref();
            let begin_2 = range_2.begin_mut_4();
            let end_2 = range_2.end_mut_4();
            while ne(begin_2, end_2) {
                let entry = begin_2.deref();
                *self.vector.index_mut(entry.first as usize).m() = entry.second;
                begin_2.inc();
            }
            self.map.reset::<(), (), (), ()>(Ptr::null());
        } else {
            self.m().mode = AdaptiveMapMode::Sparse;
        }
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result = content_size(self.vector.p());
        if self.map.to_bool() {
            result = result.wrapping_add(content_size_map(self.map.deref()));
        }
        result
    }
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
            vector: vector::new(),
            map: unique_ptr::with_ptr({
                let p = rt::operator_new(size_of::<map<u32, Value, less<u32>, allocator<pair<u32, Value>>>>())
                    .cast::<map<u32, Value, less<u32>, allocator<pair<u32, Value>>>>();
                p.construct();
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn is_set(&self) -> bool { !matches!(self.mode, AdaptiveMapMode::Initializing) }
}

pub const LOAD_FACTOR: u32 = 4;

impl rt::Destroy for NameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameMap) { NameMap::destroy(&*this) }
}

impl<Value: Copy> New for AdaptiveMap<Value> {
    #[inline(always)]
    unsafe fn new() -> Self { AdaptiveMap::<Value>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazilyGeneratedNames {
    /// Lazy loading must guard against concurrent modifications from multiple
    /// {WasmModuleObject}s.
    pub mutex: Mutex,
    pub has_functions: bool,
    pub function_names: NameMap,
}

impl LazilyGeneratedNames {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().has_functions = false;
        self.m().function_names = NameMap::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.function_names.destroy();
        self.mutex.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDefinition {
    pub function_sig: Ptr<FunctionSig>,
    pub supertype: ModuleTypeIndex,
    pub descriptor: ModuleTypeIndex,
    pub describes: ModuleTypeIndex,
    pub kind: TypeDefinitionKind,
    pub is_final: bool,
    pub is_shared: SharedFlag,
    pub subtyping_depth: u8,
}

impl TypeDefinition {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> Ptr<Ptr<StructType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<StructType>)
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> Ptr<Ptr<ArrayType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<ArrayType>)
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> Ptr<Ptr<ContType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<ContType>)
    }
}

pub type TypeDefinitionKind = i8;
impl TypeDefinition {
    pub const FUNCTION: TypeDefinitionKind = RefTypeKind::Function as i8;
    pub const STRUCT: TypeDefinitionKind = RefTypeKind::Struct as i8;
    pub const ARRAY: TypeDefinitionKind = RefTypeKind::Array as i8;
    pub const CONT: TypeDefinitionKind = RefTypeKind::Cont as i8;

    #[inline]
    pub unsafe fn with_sig(
        sig: Ptr<FunctionSig>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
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
        type_: Ptr<StructType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let this = Self {
            function_sig: Ptr::null(),
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::STRUCT,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.struct_type().m() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type_array_type(
        type_: Ptr<ArrayType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let this = Self {
            function_sig: Ptr::null(),
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::ARRAY,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.array_type().m() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type_cont_type(
        type_: Ptr<ContType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let this = Self {
            function_sig: Ptr::null(),
            supertype,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::CONT,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.cont_type().m() = type_;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            function_sig: Ptr::null(),
            supertype: NO_SUPER_TYPE,
            descriptor: NO_TYPE,
            describes: NO_TYPE,
            kind: Self::FUNCTION,
            is_final: false,
            is_shared: SharedFlag::new(false),
            subtyping_depth: 0,
        }
    }

    #[inline]
    pub unsafe fn has_descriptor(&self) -> bool { self.descriptor.valid() }

    #[inline]
    pub unsafe fn is_descriptor(&self) -> bool { self.describes.valid() }
}

rt::forward!(TypeDefinition as NewWithSig<Ptr<FunctionSig>, ModuleTypeIndex, bool, SharedFlag>: new(sig: Ptr<FunctionSig>, supertype: ModuleTypeIndex, is_final: bool, is_shared: SharedFlag) -> Self = Self::with_sig);
rt::forward!(TypeDefinition as NewWithSig<Ptr<StructType>, ModuleTypeIndex, bool, SharedFlag>: new(type_: Ptr<StructType>, supertype: ModuleTypeIndex, is_final: bool, is_shared: SharedFlag) -> Self = Self::with_type);
rt::forward!(TypeDefinition as NewWithSig<Ptr<ArrayType>, ModuleTypeIndex, bool, SharedFlag>: new(type_: Ptr<ArrayType>, supertype: ModuleTypeIndex, is_final: bool, is_shared: SharedFlag) -> Self = Self::with_type_array_type);
rt::forward!(TypeDefinition as New: new() -> Self = Self::new);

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
    pub unsafe fn create_megamorphic(ret: Ptr<Self>) {
        *ret.m() = Self::new();
        let _feedback = rt::guard(ret);
        ret.m().is_megamorphic = true;
        // DCHECK(!feedback.is_invalid());
        // DCHECK(!feedback.is_monomorphic());
        // DCHECK(!feedback.is_polymorphic());
        // DCHECK(feedback.is_megamorphic());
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
    pub unsafe fn with_polymorphic_cases(polymorphic_cases: Ptr<PolymorphicCase>, num_cases: i32) -> Self {
        Self {
            index_or_count: num_cases.wrapping_neg(),
            has_non_inlineable_targets: false,
            is_megamorphic: false,
            frequency_or_ool: polymorphic_cases.raw() as usize as isize,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().index_or_count = other.index_or_count;
        if other.is_polymorphic() {
            let num_cases = other.num_cases();
            let polymorphic = rt::operator_new_array(rt::array_size::<PolymorphicCase>(num_cases as usize, 0))
                .cast::<PolymorphicCase>();
            for i in 0..num_cases {
                polymorphic.offset(i as isize).m().function_index = other.function_index(i);
                polymorphic.offset(i as isize).m().absolute_call_frequency = other.call_count(i);
            }
            self.m().frequency_or_ool = polymorphic.raw() as usize as isize;
        } else {
            self.m().frequency_or_ool = other.frequency_or_ool;
        }
        self.m().has_non_inlineable_targets = other.has_non_inlineable_targets;
        self.m().is_megamorphic = other.is_megamorphic;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            self.m().index_or_count = other.index_or_count;
            self.m().frequency_or_ool = other.frequency_or_ool;
            other.m().frequency_or_ool = 0;
        }
        self.m().has_non_inlineable_targets = other.has_non_inlineable_targets;
        self.m().is_megamorphic = other.is_megamorphic;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.is_polymorphic() {
            let p = self.polymorphic_storage();
            if !p.is_null() {
                rt::operator_delete_array(p.cast::<rt::c_void>());
            }
        }
    }

    #[inline]
    pub unsafe fn num_cases(&self) -> i32 {
        if self.is_monomorphic() {
            return 1;
        }
        if self.is_invalid() || self.is_megamorphic() {
            return 0;
        }
        self.index_or_count.wrapping_neg()
    }

    #[inline]
    pub unsafe fn function_index(&self, i: i32) -> i32 {
        rt::dcheck!(!self.is_invalid() && !self.is_megamorphic());
        if self.is_monomorphic() {
            rt::dcheck!(i == 0);
            return self.index_or_count;
        }
        self.polymorphic_storage().offset(i as isize).function_index
    }

    /// The call count of the function at this particular call site.
    #[inline]
    pub unsafe fn call_count(&self, i: i32) -> i32 {
        rt::dcheck!(!self.is_invalid() && !self.is_megamorphic());
        if self.is_monomorphic() {
            rt::dcheck!(i == 0);
            return self.frequency_or_ool as i32;
        }
        self.polymorphic_storage().offset(i as isize).absolute_call_frequency
    }

    #[inline]
    pub unsafe fn has_non_inlineable_targets(&self) -> bool { self.has_non_inlineable_targets }

    #[inline]
    pub unsafe fn set_has_non_inlineable_targets(&self, has_non_inlineable_targets: bool) {
        self.m().has_non_inlineable_targets = has_non_inlineable_targets;
    }

    #[inline]
    pub unsafe fn is_megamorphic(&self) -> bool { self.is_megamorphic }

    #[inline]
    pub unsafe fn is_monomorphic(&self) -> bool { self.index_or_count >= 0 }

    #[inline]
    pub unsafe fn is_polymorphic(&self) -> bool { self.index_or_count <= -2 }

    #[inline]
    pub unsafe fn is_invalid(&self) -> bool { self.index_or_count == -1 && !self.is_megamorphic }

    #[inline]
    // DCHECK(is_polymorphic());
    pub unsafe fn polymorphic_storage(&self) -> Ptr<PolymorphicCase> {
        Ptr::new(self.frequency_or_ool as usize as *mut PolymorphicCase)
    }
}

impl rt::Destroy for CallSiteFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallSiteFeedback) { CallSiteFeedback::destroy(&*this) }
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
    /// Roughly how many bytes of its Liftoff code this function has executed, and
    /// the number of times it was invoked. Both are updated when {feedback_vector}
    /// is.
    pub num_executed_bytes: usize,
    pub num_invocations: i32,
    /// {tierup_priority} is updated and used when triggering tier-up.
    /// TODO(clemensb): This does not belong here; find a better place.
    pub tierup_priority: i32,
    /// The sum of the tiering budgets this function has used up. Unlike
    /// {tierup_priority}, this is never reset.
    pub used_tiering_budget: usize,
    pub bits: u32,
}

impl FunctionTypeFeedback {
    /// The size of the stack frame in liftoff in bytes.
    #[inline(always)]
    pub unsafe fn liftoff_frame_size(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 31) as u32 }

    #[inline(always)]
    pub unsafe fn set_liftoff_frame_size(&self, value: u32) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 31, value as u32)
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
    pub unsafe fn set_needs_reprocessing_after_deopt(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 31, 1, value as u32)
    }
}

impl FunctionTypeFeedback {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.feedback_vector.construct(other.feedback_vector.p());
        self.call_targets.construct(other.call_targets.p());
        self.m().num_executed_bytes = other.num_executed_bytes;
        self.m().num_invocations = other.num_invocations;
        self.m().tierup_priority = other.tierup_priority;
        self.m().used_tiering_budget = other.used_tiering_budget;
        self.m().bits = 0;
        self.set_liftoff_frame_size(other.liftoff_frame_size());
        self.set_needs_reprocessing_after_deopt(other.needs_reprocessing_after_deopt());
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            feedback_vector: UniqueArray::new(),
            call_targets: UniqueArray::new(),
            num_executed_bytes: 0,
            num_invocations: 0,
            tierup_priority: 0,
            used_tiering_budget: 0,
            bits: 0,
        };
        this.set_liftoff_frame_size(Self::UNINITIALIZED_LIFTOFF_FRAME_SIZE);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.call_targets.destroy();
        self.feedback_vector.destroy();
    }
}

rt::forward!(FunctionTypeFeedback as New: new() -> Self = Self::new);

impl FunctionTypeFeedback {
    pub const UNINITIALIZED_LIFTOFF_FRAME_SIZE: u32 = 1;

    pub const CALL_REF: u32 = 0xFFFFFFFF;

    pub const CALL_INDIRECT: u32 = Self::CALL_REF - 1;
}

impl rt::Destroy for FunctionTypeFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionTypeFeedback) { FunctionTypeFeedback::destroy(&*this) }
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
    /// - trigger_tier_up: increments {tierup_priority} and {used_tiering_budget}.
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
    pub unsafe fn construct(&self) {
        self.m().feedback_for_function = UnorderedMapFunctionTypeFeedback::new();
        self.m().deopt_count_for_function = UnorderedMapU32U32::new();
        self.mutex.construct();
        self.m().well_known_imports = WellKnownImportsList::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.well_known_imports.destroy();
        self.mutex.destroy();
        self.deopt_count_for_function.destroy_2();
        self.feedback_for_function.destroy();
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
    pub shared: SharedFlag,
    pub imported: bool,
    pub exported: bool,
    pub initial_value: ConstantExpression,
}

impl WasmTable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: WASM_VOID.to_value_type(),
            initial_size: 0,
            maximum_size: 0,
            has_maximum_size: false,
            address_type: AddressType::I32,
            shared: SharedFlag::new(false),
            imported: false,
            exported: false,
            initial_value: ConstantExpression::new(),
        }
    }
}

rt::forward!(WasmTable as New: new() -> Self = Self::new);

impl WasmTable {
    #[inline]
    pub unsafe fn is_table64(&self) -> bool { matches!(self.address_type, AddressType::I64) }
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
    pub storage: VectorU8Vector,
}

impl WasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn destroy(&self) { self.storage.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { storage: VectorU8Vector::new() } }

    /// Move assignment / construction is needed for tests which internally
    /// construct a WasmModule and then pass out e.g. a signature pointer plus the
    /// storage.
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { storage: VectorU8Vector::new_move(other.storage.p()) } }

    #[inline]
    pub unsafe fn allocate(&self, length: usize, align: usize) -> Ptr<u8> {
        rt::dcheck!(is_power_of_two_usize(align));
        if self.storage.empty() {
            return self.expand_and_allocate(length, align);
        }
        let last = self.storage.back_mut();
        let last_size = last.size();
        let ptr = last.data_mut().add(last_size);
        let padding = (ptr.raw() as usize as isize).wrapping_neg() as usize & align.wrapping_sub(1);
        if last.capacity().wrapping_sub(last_size) < length.wrapping_add(padding) {
            return self.expand_and_allocate(length, align);
        }
        self.allocate_unchecked(length, align)
    }

    #[inline(always)]
    pub unsafe fn allocate_unchecked(&self, length: usize, align: usize) -> Ptr<u8> {
        let last = self.storage.back_mut();
        let last_size = last.size();
        let ptr = last.data_mut().add(last_size);
        let padding = (ptr.raw() as usize as isize).wrapping_neg() as usize & align.wrapping_sub(1);
        // DCHECK_LE(last_size + length + padding, last->capacity());
        last.resize(last_size.wrapping_add(length).wrapping_add(padding));
        rt::dcheck!(0 == (ptr.add(padding).raw() as usize & align.wrapping_sub(1)));
        ptr.add(padding)
    }

    #[inline]
    pub unsafe fn allocate_array<T: Copy>(&self, count: usize) -> Ptr<T> {
        check_le!(count, usize::MAX / size_of::<T>(), c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        self.allocate(count.wrapping_mul(size_of::<T>()), align_of::<T>()).cast()
    }

    #[inline]
    pub unsafe fn make(&self, args: Ptr<ModuleTypeIndex>) -> Ptr<ContType> {
        let memory = self.allocate_array::<ContType>(1);
        rt::new_at(memory, ContType::new(*args))
    }

    #[inline]
    pub unsafe fn make_struct_type(
        &self,
        args: Ptr<u32>,
        args_2: Ptr<Ptr<u32>>,
        args_3: Ptr<Ptr<ValueType>>,
        args_4: Ptr<Ptr<bool>>,
        args_5: Ptr<bool>,
        args_6: Ptr<SharedFlag>,
    ) -> Ptr<StructType> {
        let memory = self.allocate_array::<StructType>(1);
        rt::new_at(memory, StructType::new(*args, *args_2, *args_3, *args_4, *args_5, *args_6))
    }

    #[inline]
    pub unsafe fn make_array_type(
        &self,
        args: Ptr<ValueType>,
        args_2: Ptr<bool>,
        args_3: Ptr<SharedFlag>,
    ) -> Ptr<ArrayType> {
        let memory = self.allocate_array::<ArrayType>(1);
        rt::new_at(memory, ArrayType::new(*args, *args_2, *args_3))
    }

    #[inline]
    pub unsafe fn total_reserved_size(&self) -> usize {
        let mut size: usize = 0;
        for vec in rt::each(self.storage.begin().__i, self.storage.end().__i) {
            size = size.wrapping_add(size_of::<vector<u8, allocator<u8>>>().wrapping_add(vec.capacity()));
        }
        size
    }

    #[inline(never)]
    pub unsafe fn expand_and_allocate(&self, length: usize, align: usize) -> Ptr<u8> {
        self.allocate_more_storage(length.wrapping_add(align).wrapping_sub(1));
        self.allocate_unchecked(length, align)
    }

    #[inline(never)]
    pub unsafe fn allocate_more_storage(&self, min_length: usize) {
        let new_length = min_length.max(if self.storage.empty() {
            4 * (size_of::<FunctionSig>() + 4)
        } else {
            self.storage.back_mut().capacity()
        });
        rt::scoped!(vector<u8, allocator<u8>>, new_storage = vector::<u8, allocator<u8>>::new());
        new_storage.reserve(new_length);
        self.storage.push_back(new_storage.p());
    }
}

rt::forward!(WasmModuleSignatureStorage as NewWithZone<Ptr<WasmModuleSignatureStorage>, false, (), (), (), false>: new(other: Ptr<WasmModuleSignatureStorage>) -> Self = Self::new_move);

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
    pub num_small_functions: atomic<u32, __atomic_base<u32>>,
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
    pub canonical_typenames_decoded: AtomicBool,
    /// Set to true if this module has wasm-gc types in its type section.
    pub is_wasm_gc: bool,
    /// Set to true if this module has any shared elements other than memories.
    pub has_shared_part: bool,
    /// by type index
    pub types: vector<TypeDefinition, allocator<TypeDefinition>>,
    /// Maps each type index to its global (cross-module) canonical index as per
    /// isorecursive type canonicalization.
    pub isorecursive_canonical_type_ids: vector<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>,
    pub functions: vector<WasmFunction, allocator<WasmFunction>>,
    pub globals: vector<WasmGlobal, allocator<WasmGlobal>>,
    pub data_segments: vector<WasmDataSegment, allocator<WasmDataSegment>>,
    pub tables: vector<WasmTable, allocator<WasmTable>>,
    pub memories: vector<WasmMemory, allocator<WasmMemory>>,
    pub import_table: vector<WasmImport, allocator<WasmImport>>,
    pub export_table: vector<WasmExport, allocator<WasmExport>>,
    pub tags: vector<WasmTag, allocator<WasmTag>>,
    pub stringref_literals: vector<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>,
    pub elem_segments: vector<WasmElemSegment, allocator<WasmElemSegment>>,
    pub branch_hints: BranchHintInfo,
    pub compilation_priorities: CompilationPriorities,
    pub instruction_frequencies: MapU32PairU8,
    pub call_targets: MapU32PairCallTargetVector,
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
    pub inst_traces: VectorU32PairU32,
    /// TODO(jkummerow): Rename.
    pub type_feedback: TypeFeedbackStorage,
    pub lazily_generated_names: LazilyGeneratedNames,
    pub debug_symbols: array<WasmDebugSymbols, 3>,
    pub build_id: WireBytesRef,
}

impl WasmModule {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.lazily_generated_names.destroy();
        self.type_feedback.destroy();
        self.inst_traces.destroy();
        self.feedback_slots_to_wire_byte_offsets.destroy();
        self.marked_for_tierup.destroy();
        self.compilation_hints_mutex.destroy();
        self.call_targets.destroy();
        self.instruction_frequencies.destroy();
        self.compilation_priorities.destroy_4();
        self.branch_hints.destroy();
        self.elem_segments.destroy();
        self.stringref_literals.destroy();
        self.tags.destroy();
        self.export_table.destroy();
        self.import_table.destroy();
        self.memories.destroy();
        self.tables.destroy();
        self.data_segments.destroy();
        self.globals.destroy();
        self.functions.destroy();
        self.isorecursive_canonical_type_ids.destroy();
        self.types.destroy();
        self.signature_storage_mutex.destroy();
        self.signature_storage.destroy();
    }

    /// ================ Interface for tests ======================================
    /// Tests sometimes add times iteratively instead of all at once via module
    /// decoding.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn add_type_for_testing(&self, type_: TypeDefinition) {
        self.types.push_back_copy_3(type_.p());
        if type_.supertype.valid() {
            // Set the subtyping depth. Outside of unit tests this is done by the
            // module decoder.
            // DCHECK_GT(types.size(), 0);
            self.types.back_mut().m().subtyping_depth = self.type_(type_.supertype).subtyping_depth.wrapping_add(1);
        }
        // Isorecursive canonical type will be computed later.
        self.isorecursive_canonical_type_ids.push_back_move(CanonicalTypeIndex { base: NO_SUPER_TYPE.base });
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn add_signature_for_testing(
        &self,
        sig: Ptr<FunctionSig>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        rt::dcheck!(!sig.is_null());
        self.add_type_for_testing(TypeDefinition::with_sig(sig, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_struct_type_for_testing(
        &self,
        type_: Ptr<StructType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        rt::dcheck!(!type_.is_null());
        self.add_type_for_testing(TypeDefinition::with_type(type_, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_array_type_for_testing(
        &self,
        type_: Ptr<ArrayType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        rt::dcheck!(!type_.is_null());
        self.add_type_for_testing(TypeDefinition::with_type_array_type(type_, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_cont_type_for_testing(
        &self,
        type_: Ptr<ContType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        rt::dcheck!(!type_.is_null());
        self.add_type_for_testing(TypeDefinition::with_type_cont_type(type_, supertype, is_final, is_shared));
    }

    /// ================ Accessors ================================================
    #[inline]
    pub unsafe fn has_type(&self, index: ModuleTypeIndex) -> bool { (index.index as usize) < self.types.size() }

    #[inline]
    pub unsafe fn type_(&self, index: ModuleTypeIndex) -> Ptr<TypeDefinition> { self.types.index(index.index as usize) }

    #[inline]
    pub unsafe fn heap_type(&self, index: ModuleTypeIndex) -> HeapType {
        let t = self.type_(index);
        HeapType::index(index, t.is_shared, RefTypeKind::from_raw(t.kind as u8), Exactness::AnySubtype)
    }

    #[inline]
    // DCHECK_EQ(num_types, types.size());
    pub unsafe fn canonical_type_id(&self, index: ModuleTypeIndex) -> CanonicalTypeIndex {
        *self.isorecursive_canonical_type_ids.index(index.index as usize)
    }

    #[inline]
    pub unsafe fn canonical_type(&self, type_: ValueType) -> CanonicalValueType {
        if !type_.has_index() {
            return CanonicalValueType { base: type_.base };
        }
        type_.canonicalize(self.canonical_type_id(type_.ref_index()))
    }

    #[inline]
    pub unsafe fn has_signature(&self, index: ModuleTypeIndex) -> bool {
        (index.index as usize) < self.types.size()
            && self.types.index(index.index as usize).kind == TypeDefinition::FUNCTION
    }

    #[inline]
    // DCHECK(has_signature(index));
    pub unsafe fn signature(&self, index: ModuleTypeIndex) -> Ptr<FunctionSig> {
        self.types.index(index.index as usize).function_sig
    }

    #[inline]
    pub unsafe fn has_cont_type(&self, index: ModuleTypeIndex) -> bool {
        (index.index as usize) < self.types.size()
            && self.types.index(index.index as usize).kind == TypeDefinition::CONT
    }

    #[inline]
    // DCHECK(has_cont_type(index));
    pub unsafe fn cont_type(&self, index: ModuleTypeIndex) -> Ptr<ContType> {
        *self.types.index(index.index as usize).cont_type()
    }

    #[inline]
    // DCHECK(has_signature(index));
    pub unsafe fn canonical_sig_id(&self, index: ModuleTypeIndex) -> CanonicalTypeIndex {
        self.canonical_type_id(index)
    }

    #[inline]
    pub unsafe fn has_struct(&self, index: ModuleTypeIndex) -> bool {
        (index.index as usize) < self.types.size()
            && self.types.index(index.index as usize).kind == TypeDefinition::STRUCT
    }

    #[inline]
    // DCHECK(has_struct(index));
    pub unsafe fn struct_type(&self, index: ModuleTypeIndex) -> Ptr<StructType> {
        *self.types.index(index.index as usize).struct_type()
    }

    #[inline]
    pub unsafe fn has_array(&self, index: ModuleTypeIndex) -> bool {
        (index.index as usize) < self.types.size()
            && self.types.index(index.index as usize).kind == TypeDefinition::ARRAY
    }

    #[inline]
    // DCHECK(has_array(index));
    pub unsafe fn array_type(&self, index: ModuleTypeIndex) -> Ptr<ArrayType> {
        *self.types.index(index.index as usize).array_type()
    }

    #[inline]
    pub unsafe fn supertype(&self, index: ModuleTypeIndex) -> ModuleTypeIndex {
        self.types.index(index.index as usize).supertype
    }

    /// Linear search. Returns CanonicalTypeIndex::invalid() if types are empty.
    #[inline]
    pub unsafe fn max_canonical_type_index(&self) -> CanonicalTypeIndex {
        if self.isorecursive_canonical_type_ids.empty() {
            return CanonicalTypeIndex::invalid();
        }
        *max_element(self.isorecursive_canonical_type_ids.begin(), self.isorecursive_canonical_type_ids.end()).deref()
    }

    #[inline]
    pub unsafe fn declared_functions(&self) -> Vector<WasmFunction> {
        vector_of_vector_2(self.functions.p()).add(self.num_imported_functions as usize)
    }

    #[inline]
    pub unsafe fn get_compilation_priority(&self, func_index: u32) -> optional_3<CompilationPriority> {
        let iterator = self.compilation_priorities.find_u32(func_index.p());
        if eq_tree_const_iterator(iterator, self.compilation_priorities.end_3()) {
            return optional_3::new();
        }
        optional_3::from_value_2(iterator.arrow().second)
    }
}

impl rt::Destroy for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModule) { WasmModule::destroy(&*this) }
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
    pub module_bytes: Vector<u8>,
}

impl ModuleWireBytes {
    #[inline]
    pub unsafe fn new(module_bytes: Vector<u8>) -> Self { Self { module_bytes } }

    #[inline]
    // DCHECK_GE(MAX_INT, end - start);
    pub unsafe fn with_start(start: Ptr<u8>, end: Ptr<u8>) -> Self {
        Self { module_bytes: Vector::with_data(start, rt::ptr_diff(end, start) as i32 as usize) }
    }

    #[inline]
    pub unsafe fn get_function_bytes(self, function: Ptr<WasmFunction>) -> Vector<u8> {
        self.module_bytes.sub_vector(function.code.offset() as usize, function.code.end_offset() as usize)
    }

    #[inline]
    pub unsafe fn module_bytes(self) -> Vector<u8> { self.module_bytes }

    #[inline]
    pub unsafe fn start(self) -> Ptr<u8> { self.module_bytes.begin() }

    #[inline]
    pub unsafe fn length(self) -> usize { self.module_bytes.size() }
}

/// A helper for printing out the names of functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionName {
    pub func_index: i32,
    pub name: Vector<i8>,
}

/// Translate function index to the index relative to the first declared (i.e.
/// non-imported) function.
#[inline]
pub unsafe fn declared_function_index(module: Ptr<WasmModule>, func_index: i32) -> i32 {
    rt::dcheck!(module.num_imported_functions as i128 <= func_index as i128);
    let declared_idx = func_index.wrapping_sub(module.num_imported_functions as i32);
    rt::dcheck!(module.num_declared_functions as i128 > declared_idx as i128);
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
    pub start: Ptr<i8>,
    pub length: i32,
    pub buffer: [i8; 50],
}

impl TruncatedUserString {
    #[inline]
    pub unsafe fn construct(&self, name: Vector<i8>) { self.construct_with_start_2(name.begin(), name.size()); }

    #[inline]
    pub unsafe fn construct_with_start(&self, start: Ptr<u8>, len: usize) {
        self.construct_with_start_2(start.cast(), len);
    }

    #[inline]
    pub unsafe fn construct_with_start_2(&self, start: Ptr<i8>, len: usize) {
        self.m().start = start;
        self.m().length = (len as i32).min(50);
        if len > 50 {
            rt::memcpy_inline(self.buffer.p().cast::<rt::c_void>(), start.cast::<rt::c_void>(), (50i32 - 3) as usize);
            rt::memset_inline(self.buffer.p().cast::<i8>().add(50).sub(3).cast::<rt::c_void>(), b'.' as i32, 3usize);
            self.m().start = self.buffer.p().cast();
        }
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<i8> { self.start }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length }
}

pub unsafe fn update_computed_information(memory: Ptr<WasmMemory>) {
    let platform_max_pages = if memory.is_memory64() { max_mem64_pages() } else { max_mem32_pages() } as usize;
    memory.m().min_memory_size = platform_max_pages.min(memory.initial_pages as usize).wrapping_mul(WASM_PAGE_SIZE);
    memory.m().max_memory_size = platform_max_pages.min(memory.maximum_pages).wrapping_mul(WASM_PAGE_SIZE);
    if !V8_FLAGS.wasm_bounds_checks.to_value() {
        memory.m().bounds_checks = BoundsCheckStrategy::NoBoundsChecks;
    } else if V8_FLAGS.wasm_enforce_bounds_checks.to_value() {
        // Explicit bounds checks requested via flag (for testing).
        memory.m().bounds_checks = BoundsCheckStrategy::ExplicitBoundsChecks;
    } else if memory.is_memory64() && !V8_FLAGS.wasm_memory64_trap_handling.to_value() {
        memory.m().bounds_checks = BoundsCheckStrategy::ExplicitBoundsChecks;
    } else if is_trap_handler_enabled() {
        memory.m().bounds_checks = BoundsCheckStrategy::TrapHandler;
    } else {
        // If the trap handler is not enabled, fall back to explicit bounds checks.
        memory.m().bounds_checks = BoundsCheckStrategy::ExplicitBoundsChecks;
    }
}

// Ensure that the max subtyping depth can be stored in the TypeDefinition.
const _: () = assert!(V8_MAX_RTT_SUBTYPING_DEPTH <= u8::MAX as u32);

impl LazilyGeneratedNames {
    pub unsafe fn lookup_function_name(&self, wire_bytes: ModuleWireBytes, function_index: u32) -> WireBytesRef {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !self.has_functions {
            self.m().has_functions = true;
            decode_function_names(wire_bytes.module_bytes(), self.function_names.p());
        }
        let result = self.function_names.get(function_index);
        if result.is_null() {
            return WireBytesRef::new();
        }
        *result
    }

    pub unsafe fn has(&self, function_index: u32) -> bool {
        rt::dcheck!(self.has_functions);
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        !self.function_names.get(function_index).is_null()
    }
}

/// Return the byte offset of the function identified by the given index.
/// The offset will be relative to the start of the module bytes.
/// Returns -1 if the function index is invalid.
pub unsafe fn get_wasm_function_offset(module: Ptr<WasmModule>, func_index: u32) -> i32 {
    let functions = module.functions.p();
    if func_index as usize >= functions.size() {
        return -1;
    }
    // DCHECK_GE(MAX_INT, functions[func_index].code.offset());
    functions.index(func_index as usize).code.offset() as i32
}

/// Returns the function containing the given byte offset.
/// Will return preceding function if the byte offset is not
/// contained within a function.
pub unsafe fn get_nearest_wasm_function(module: Ptr<WasmModule>, byte_offset: u32) -> i32 {
    let functions = module.functions.p();
    // Binary search for a function containing the given position.
    let mut left: i32 = 0; // inclusive
    let mut right = functions.size() as i32; // exclusive
    if right == 0 {
        return -1;
    }
    while right.wrapping_sub(left) > 1 {
        let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
        if functions.index(mid as usize).code.offset() <= byte_offset {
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
pub unsafe fn get_containing_wasm_function(module: Ptr<WasmModule>, byte_offset: u32) -> i32 {
    let func_index = get_nearest_wasm_function(module, byte_offset);
    if func_index >= 0 {
        // If the found function does not contain the given position, return -1.
        let func = module.functions.index(func_index as usize);
        if byte_offset < func.code.offset() || byte_offset >= func.code.end_offset() {
            return -1;
        }
    }
    func_index
}

pub unsafe fn get_subtyping_depth(module: Ptr<WasmModule>, type_index: ModuleTypeIndex) -> i32 {
    // DCHECK_LT(type_index.index, module->types.size());
    let depth = module.type_(type_index).subtyping_depth as i32;
    rt::dcheck!(depth as i128 <= V8_MAX_RTT_SUBTYPING_DEPTH as i128);
    depth
}

impl LazilyGeneratedNames {
    pub unsafe fn add_for_testing(&self, function_index: i32, name: WireBytesRef) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.function_names.put(function_index as u32, name);
    }
}

impl ModuleWireBytes {
    /// Get a string stored in the module bytes representing a name.
    pub unsafe fn get_name_or_null(&self, ref_: WireBytesRef) -> Vector<i8> {
        if !ref_.is_set() {
            // no name.
            return Vector::with_data(Ptr::null(), 0);
        }
        // DCHECK(BoundsCheck(ref));
        Vector::cast(self.module_bytes.sub_vector(ref_.offset() as usize, ref_.end_offset() as usize))
    }

    /// Get a string stored in the module bytes representing a function name.
    pub unsafe fn get_name_or_null_i32(&self, func_index: i32, module: Ptr<WasmModule>) -> Vector<i8> {
        self.get_name_or_null(module.lazily_generated_names.lookup_function_name(*self, func_index as u32))
    }
}

pub unsafe fn print_wasm_function_name(os: Ptr<ostream>, name: Ptr<WasmFunctionName>) -> Ptr<ostream> {
    print_str(os, c"#".p()).shl_i32(name.func_index);
    if !name.name.empty() {
        if !name.name.begin().is_null() {
            print_str(os, c":".p());
            os.write(name.name.begin(), name.name.size() as isize);
        }
    } else {
        print_str(os, c"?".p());
    }
    os
}

impl WasmModule {
    /// ================ Constructors =============================================
    pub unsafe fn construct(&self) {
        self.m().signature_storage = WasmModuleSignatureStorage::new();
        self.signature_storage_mutex.construct();
        self.m().start_function_index = -1;
        self.m().untagged_globals_buffer_size = 0;
        self.m().tagged_globals_buffer_size = 0;
        self.m().num_imported_globals = 0;
        self.m().num_imported_mutable_globals = 0;
        self.m().num_imported_functions = 0;
        self.m().num_imported_tables = 0;
        self.m().num_imported_tags = 0;
        self.m().num_declared_functions = 0;
        self.m().num_small_functions = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().num_exported_functions = 0;
        self.m().num_declared_data_segments = 0;
        self.m().code = WireBytesRef::with_offset(0, 0);
        self.m().name = WireBytesRef::with_offset(0, 0);
        self.m().name_section = WireBytesRef::with_offset(0, 0);
        self.m().canonical_typenames_decoded = AtomicBool::from_value(false);
        self.m().is_wasm_gc = false;
        self.m().has_shared_part = false;
        self.m().types = vector::<TypeDefinition, allocator<TypeDefinition>>::new();
        self.m().isorecursive_canonical_type_ids = vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::new();
        self.m().functions = vector::<WasmFunction, allocator<WasmFunction>>::new();
        self.m().globals = vector::<WasmGlobal, allocator<WasmGlobal>>::new();
        self.m().data_segments = vector::<WasmDataSegment, allocator<WasmDataSegment>>::new();
        self.m().tables = vector::<WasmTable, allocator<WasmTable>>::new();
        self.m().memories = vector::<WasmMemory, allocator<WasmMemory>>::new();
        self.m().import_table = vector::<WasmImport, allocator<WasmImport>>::new();
        self.m().export_table = vector::<WasmExport, allocator<WasmExport>>::new();
        self.m().tags = vector::<WasmTag, allocator<WasmTag>>::new();
        self.m().stringref_literals = vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::new();
        self.m().elem_segments = vector::<WasmElemSegment, allocator<WasmElemSegment>>::new();
        self.m().branch_hints = BranchHintInfo::new();
        self.compilation_priorities.construct();
        self.instruction_frequencies.construct();
        self.call_targets.construct();
        self.compilation_hints_mutex.construct();
        self.m().marked_for_tierup = UnorderedSetU32::new();
        self.m().feedback_slots_to_wire_byte_offsets = UnorderedMapU32Vector::new();
        self.m().inst_traces = VectorU32PairU32::new();
        self.type_feedback.construct();
        self.lazily_generated_names.construct();
        self.m().debug_symbols = array::<WasmDebugSymbols, 3> {
            __elems: [
                WasmDebugSymbols { type_: WasmDebugSymbolsType::None_, external_url: WireBytesRef::new() },
                WasmDebugSymbols { type_: WasmDebugSymbolsType::None_, external_url: WireBytesRef::new() },
                WasmDebugSymbols { type_: WasmDebugSymbolsType::None_, external_url: WireBytesRef::new() },
            ],
        };
        self.m().build_id = WireBytesRef::new();
    }

    pub unsafe fn signature_hash(&self, type_canonicalizer: Ptr<TypeCanonicalizer>, function_index: u32) -> usize {
        if function_index as usize >= self.functions.size() {
            return INVALID_WASM_SIGNATURE_HASH;
        }
        let canonical_type_id = self.canonical_sig_id(self.functions.index(function_index as usize).sig_index);
        type_canonicalizer.lookup_function_signature(canonical_type_id).signature_hash()
    }
}

pub unsafe fn is_wasm_codegen_allowed(isolate: Ptr<Isolate>, context: DirectHandle<NativeContext>) -> bool {
    // TODO(wasm): Once wasm has its own CSP policy, we should introduce a
    // separate callback that includes information about the module about to be
    // compiled. For the time being, pass an empty string as placeholder for the
    // sources.
    let wasm_codegen_callback = isolate.allow_wasm_code_gen_callback();
    if wasm_codegen_callback.is_some() {
        return rt::known(wasm_codegen_callback)(
            rt::same_bytes(Utils::to_local_native_context(context)),
            rt::same_bytes(Utils::to_local::<InternalizedString, _, String>(isolate.factory().empty_string())),
        );
    }
    true
}

pub unsafe fn error_string_for_codegen(
    isolate: Ptr<Isolate>,
    context: DirectHandle<Context>,
) -> DirectHandle<string::String> {
    let error = context.error_message_for_wasm_code_generation();
    // DCHECK(!error.is_null());
    Object::no_side_effects_to_string(isolate, error)
}

/// Converts the given {type} into a string representation that can be used in
/// reflective functions. Should be kept in sync with the {get_value_type} helper.
pub unsafe fn to_value_type_string(isolate: Ptr<Isolate>, type_: ValueType) -> DirectHandle<string::String> {
    rt::temp!(t, crate::lib::string::string);
    <DirectHandle<string::String>>::from_handle(
        isolate.factory().internalize_utf8_string(
            ({
                type_.name(t.p());
                t.live()
            })
            .to_basic_string_view(),
        ),
    )
}

pub unsafe fn get_type_for_function(
    isolate: Ptr<Isolate>,
    sig: Ptr<FunctionSig>,
    for_tag: bool,
) -> DirectHandle<JSObject> {
    let factory = isolate.factory();
    // Extract values for the {ValueType[]} arrays.
    let mut param_index: i32 = 0;
    let param_count = sig.parameter_count() as i32;
    let param_values = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        param_count as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let range = sig.parameters();
    for type_ in rt::values(range.begin(), range.end()) {
        let type_value = to_value_type_string(isolate, type_);
        param_values.set_value(
            param_index as u32,
            TaggedObject::from_tagged_impl(type_value.deref().base.base),
            DEFAULT_MODE,
        );
        param_index = param_index.wrapping_add(1);
    }
    // Create the resulting {FunctionType} object.
    let object_function = <DirectHandle<JSFunction>>::from_handle(isolate.object_function());
    let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let params = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
        DirectHandle::from_direct_handle_fixed_array(param_values),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let params_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"parameters")));
    let results_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"results")));
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(params_string),
        DirectHandle::from_direct_handle_js_array(params),
        NONE,
    );
    // Now add the result types if needed.
    // With WasmFX, tags are allowed to have return types.
    // DCHECK_EQ(sig->returns().size(), 0);
    if !(for_tag && !V8_FLAGS.wasm_wasmfx.to_value()) {
        let mut result_index: i32 = 0;
        let result_count = sig.return_count() as i32;
        let result_values = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            result_count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let range_2 = sig.returns();
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            let type_value = to_value_type_string(isolate, type_);
            result_values.set_value(
                result_index as u32,
                TaggedObject::from_tagged_impl(type_value.deref().base.base),
                DEFAULT_MODE,
            );
            result_index = result_index.wrapping_add(1);
        }
        let results = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(result_values),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        JSObject::add_property(
            isolate,
            object,
            DirectHandle::from_direct_handle(results_string),
            DirectHandle::from_direct_handle_js_array(results),
            NONE,
        );
    }
    object
}

pub unsafe fn get_type_for_global(
    isolate: Ptr<Isolate>,
    is_mutable: bool,
    unsafe_type: ValueType,
) -> DirectHandle<JSObject> {
    let factory = isolate.factory();
    let object_function = <DirectHandle<JSFunction>>::from_handle(isolate.object_function());
    let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mutable_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"mutable")));
    let value_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.value_string());
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(mutable_string),
        DirectHandle::<Object, Handle<Object>>::from_handle_boolean(factory.to_boolean(is_mutable)),
        NONE,
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(value_string),
        DirectHandle::from_direct_handle(to_value_type_string(isolate, unsafe_type)),
        NONE,
    );
    object
}

pub unsafe fn get_type_for_memory(
    isolate: Ptr<Isolate>,
    min_size: u32,
    max_size: optional_2<usize>,
    shared: SharedFlag,
    address_type: AddressType,
) -> DirectHandle<JSObject> {
    let factory = isolate.factory();
    let object_function = <DirectHandle<JSFunction>>::from_handle(isolate.object_function());
    let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let minimum_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"minimum")));
    let maximum_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"maximum")));
    let shared_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"shared")));
    let address_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"address")));
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(minimum_string),
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(min_size)),
        NONE,
    );
    if max_size.has_value() {
        let max: DirectHandle<Numeric, Handle<Numeric>> = if matches!(address_type, AddressType::I32) {
            DirectHandle::<Numeric, Handle<Numeric>>::from_handle_number(
                factory.new_number_from_uint_young(*max_size.deref_mut() as u32),
            )
        } else {
            DirectHandle::<Numeric, Handle<Numeric>>::from_handle_bigint(BigInt::from_uint64_isolate(
                isolate,
                *max_size.deref_mut(),
                AllocationType::Young,
            ))
        };
        JSObject::add_property(
            isolate,
            object,
            DirectHandle::from_direct_handle(maximum_string),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_numeric(max),
            NONE,
        );
    }
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(shared_string),
        DirectHandle::<Object, Handle<Object>>::from_handle_boolean(factory.to_boolean(*shared.value_mut())),
        NONE,
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(address_string),
        DirectHandle::from_handle_string(
            factory.internalize_utf8_string(string_view::from_value(address_type_to_str(address_type))),
        ),
        NONE,
    );
    object
}

pub unsafe fn get_type_for_table(
    isolate: Ptr<Isolate>,
    type_: ValueType,
    min_size: u32,
    max_size: optional_2<usize>,
    address_type: AddressType,
) -> DirectHandle<JSObject> {
    let factory = isolate.factory();
    let element: DirectHandle<string::String> = {
        rt::object!(crate::lib::string::string, t = type_.name());
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(t.to_basic_string_view()))
    };
    let object_function = <DirectHandle<JSFunction>>::from_handle(isolate.object_function());
    let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
        object_function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let element_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.element_string());
    let minimum_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"minimum")));
    let maximum_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"maximum")));
    let address_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"address")));
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(element_string),
        DirectHandle::from_direct_handle(element),
        NONE,
    );
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(minimum_string),
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(min_size)),
        NONE,
    );
    if max_size.has_value() {
        let max: DirectHandle<Numeric, Handle<Numeric>> = if matches!(address_type, AddressType::I32) {
            DirectHandle::<Numeric, Handle<Numeric>>::from_handle_number(
                factory.new_number_from_uint_young(*max_size.deref_mut() as u32),
            )
        } else {
            DirectHandle::<Numeric, Handle<Numeric>>::from_handle_bigint(BigInt::from_uint64_isolate(
                isolate,
                *max_size.deref_mut(),
                AllocationType::Young,
            ))
        };
        JSObject::add_property(
            isolate,
            object,
            DirectHandle::from_direct_handle(maximum_string),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_numeric(max),
            NONE,
        );
    }
    JSObject::add_property(
        isolate,
        object,
        DirectHandle::from_direct_handle(address_string),
        DirectHandle::from_handle_string(
            factory.internalize_utf8_string(string_view::from_value(address_type_to_str(address_type))),
        ),
        NONE,
    );
    object
}

pub unsafe fn get_imports(
    isolate: Ptr<Isolate>,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<JSArray> {
    let factory = isolate.factory();
    let module_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"module")));
    let name_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.name_string());
    let kind_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"kind")));
    let function_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.function_string_2());
    let table_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"table")));
    let memory_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"memory")));
    let global_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.global_string());
    let tag_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"tag")));
    // Create the result array.
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
    let module = native_module.arrow_mut().module();
    let wire_bytes = native_module.arrow_mut().wire_bytes();
    let num_imports = module.import_table.size() as i32;
    let array_object = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
        ElementsKind::PACKED_ELEMENTS,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    let storage = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        num_imports as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    JSArray::set_content(isolate, array_object, DirectHandle::from_direct_handle_fixed_array(storage));
    let object_function = <DirectHandle<JSFunction>>::with_object(isolate.native_context().object_function(), isolate);
    // Populate the result array.
    let well_known_imports = module.type_feedback.well_known_imports.p();
    let magic_string_constants = native_module.arrow_mut().compile_imports().constants_module();
    let has_magic_string_constants =
        native_module.arrow_mut().compile_imports().contains(CompileTimeImport::StringConstants);
    let mut cursor: i32 = 0;
    for index in 0..num_imports {
        let import = module.import_table.index(index as usize);
        let entry = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            object_function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut import_kind = <DirectHandle<string::String>>::new();
        match import.kind {
            EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                if is_compile_time_import(well_known_imports.get(import.index as i32)) {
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
                    && import.module_name.length() as usize == magic_string_constants.size()
                    && equal_str(
                        magic_string_constants.begin(),
                        magic_string_constants.end(),
                        wire_bytes.begin().offset(import.module_name.offset() as isize),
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
        // DCHECK(!import_kind.is_null());
        let import_module = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            wire_bytes,
            import.module_name,
            InternalizeString::Internalize,
            SharedFlag::new(false),
        );
        let import_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            wire_bytes,
            import.field_name,
            InternalizeString::Internalize,
            SharedFlag::new(false),
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::from_direct_handle(module_string),
            DirectHandle::from_direct_handle(import_module),
            NONE,
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::from_direct_handle(name_string),
            DirectHandle::from_direct_handle(import_name),
            NONE,
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::from_direct_handle(kind_string),
            DirectHandle::from_direct_handle(import_kind),
            NONE,
        );
        storage.set_value(cursor as u32, TaggedObject::from_tagged_impl(entry.deref().base.base), DEFAULT_MODE);
        cursor = cursor.wrapping_add(1);
    }
    array_object.set_length(Smi::from_int(cursor));
    // Make sure that values after the cursor are holes.
    for _ in cursor..num_imports {
        storage.set_the_hole(isolate, cursor as u32);
        cursor = cursor.wrapping_add(1);
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(array_object.deref()));
    array_object
}

pub unsafe fn get_exports(
    isolate: Ptr<Isolate>,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<JSArray> {
    let factory = isolate.factory();
    let name_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.name_string());
    let kind_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"kind")));
    let function_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.function_string_2());
    let table_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"table")));
    let memory_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"memory")));
    let global_string = <DirectHandle<string::String>>::from_handle_internalized_string(factory.global_string());
    let tag_string =
        <DirectHandle<string::String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"tag")));
    // Create the result array.
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
    let module = native_module.arrow_mut().module();
    let num_exports = module.export_table.size() as i32;
    let array_object = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
        ElementsKind::PACKED_ELEMENTS,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    let storage = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        num_exports as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    JSArray::set_content(isolate, array_object, DirectHandle::from_direct_handle_fixed_array(storage));
    // DCHECK_EQ(array_object->length(), Smi::from_int(num_exports));
    let object_function = <DirectHandle<JSFunction>>::with_object(isolate.native_context().object_function(), isolate);
    // Populate the result array.
    for index in 0..num_exports {
        let exp = module.export_table.index(index as usize);
        let export_kind: DirectHandle<string::String> = match exp.kind {
            EXTERNAL_FUNCTION => function_string,
            EXTERNAL_TABLE => table_string,
            EXTERNAL_MEMORY => memory_string,
            EXTERNAL_GLOBAL => global_string,
            EXTERNAL_TAG => tag_string,
            _ => unreachable!(),
        };
        let entry = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            object_function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let export_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            native_module.arrow_mut().wire_bytes(),
            exp.name,
            InternalizeString::NoInternalize,
            SharedFlag::new(false),
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::from_direct_handle(name_string),
            DirectHandle::from_direct_handle(export_name),
            NONE,
        );
        JSObject::add_property(
            isolate,
            entry,
            DirectHandle::from_direct_handle(kind_string),
            DirectHandle::from_direct_handle(export_kind),
            NONE,
        );
        storage.set_value(index as u32, TaggedObject::from_tagged_impl(entry.deref().base.base), DEFAULT_MODE);
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(array_object.deref()));
    array_object
}

pub unsafe fn get_custom_sections(
    isolate: Ptr<Isolate>,
    module_object: DirectHandle<WasmModuleObject>,
    name: DirectHandle<string::String>,
    thrower: Ptr<ErrorThrower>,
) -> DirectHandle<JSArray> {
    let factory = isolate.factory();
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
    let wire_bytes = native_module.arrow_mut().wire_bytes();
    rt::object!(vector<CustomSectionOffset, allocator<CustomSectionOffset>>, custom_sections = decode_custom_sections(wire_bytes));
    rt::scoped!(DirectHandleVector<Object, Handle<Object>>, matching_sections = DirectHandleVector::<Object, Handle<Object>>::new(isolate));
    // Gather matching sections.
    for section in rt::each(custom_sections.begin_mut().__i, custom_sections.end_mut().__i) {
        let section_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
            isolate,
            wire_bytes,
            section.name,
            InternalizeString::NoInternalize,
            SharedFlag::new(false),
        );
        if !name.arrow().arrow().arrow().equals(section_name.deref()) {
            continue;
        }
        // Make a copy of the payload data in the section.
        let size = section.payload.length() as usize;
        let result = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_js_array_buffer_and_backing_store(
            size,
            InitializedFlag::new(false),
            AllocationType::Young,
        ));
        let mut array_buffer = <DirectHandle<JSArrayBuffer>>::new();
        if !result.to_handle(array_buffer.p()) {
            thrower.range_error(c"out of memory allocating custom section data".p(), rt::va!());
            return DirectHandle::new();
        }
        rt::memcpy(
            array_buffer.backing_store(),
            wire_bytes.begin().offset(section.payload.offset() as isize).cast::<rt::c_void>(),
            section.payload.length() as usize,
        );
        matching_sections
            .push_back(DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array_buffer(array_buffer));
    }
    let num_custom_sections = matching_sections.size() as i32;
    let array_object = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
        ElementsKind::PACKED_ELEMENTS,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    let storage = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        num_custom_sections as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    JSArray::set_content(isolate, array_object, DirectHandle::from_direct_handle_fixed_array(storage));
    // DCHECK_EQ(array_object->length(), Smi::FromInt(num_custom_sections));
    for i in 0..num_custom_sections {
        storage.set_value(i as u32, (*matching_sections.index_mut(i as usize)).deref_object(), DEFAULT_MODE);
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(array_object.deref()));
    array_object
}

/// Get the source position from a given function index and byte offset.
/// Get the source position from a given function index and wire bytes offset
/// (relative to the function entry).
pub unsafe fn get_source_position(module: Ptr<WasmModule>, func_index: u32, byte_offset: u32) -> i32 {
    // Add the function's start offset to make a module-relative position.
    (byte_offset as i32).wrapping_add(get_wasm_function_offset(module, func_index))
}

impl WasmModule {
    /// No tracing.
    pub unsafe fn estimate_stored_size(&self) -> usize {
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
            .wrapping_add(content_size(self.types.p()))
            .wrapping_add(content_size(self.isorecursive_canonical_type_ids.p()))
            .wrapping_add(content_size(self.functions.p()))
            .wrapping_add(content_size(self.globals.p()))
            .wrapping_add(content_size(self.data_segments.p()))
            .wrapping_add(content_size(self.tables.p()))
            .wrapping_add(content_size(self.memories.p()))
            .wrapping_add(content_size(self.import_table.p()))
            .wrapping_add(content_size(self.export_table.p()))
            .wrapping_add(content_size(self.tags.p()))
            .wrapping_add(content_size(self.stringref_literals.p()))
            .wrapping_add(content_size(self.elem_segments.p()))
            .wrapping_add(content_size_map_2(self.branch_hints.p()))
            .wrapping_add(content_size_map(self.compilation_priorities.p()))
            .wrapping_add(content_size_map(self.instruction_frequencies.p()))
            .wrapping_add(content_size_map(self.call_targets.p()))
            .wrapping_add(content_size(self.inst_traces.p()))
    }
}

impl LazilyGeneratedNames {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.function_names.estimate_current_memory_consumption()
    }
}

impl TypeFeedbackStorage {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        // Not including sizeof(TFS) because that's contained in sizeof(WasmModule).
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut result = content_size_map_2(self.feedback_for_function.p());
        let begin = self.feedback_for_function.begin();
        let end = self.feedback_for_function.end();
        while !eq_hash_const_iterator(begin, end) {
            let parts = begin.deref();
            let feedback = parts.second.p();
            result = result.wrapping_add(content_size_call_site_feedback(feedback.feedback_vector.p()));
            result = result.wrapping_add(feedback.call_targets.size().wrapping_mul(size_of::<u32>()));
            begin.inc();
        }
        result = result.wrapping_add(content_size_map_2(self.deopt_count_for_function.p()));
        // The size of {well_known_imports} can only be estimated at the WasmModule
        // level.
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"TypeFeedback: %zu\n".p(), rt::va!(result));
        }
        result
    }
}

impl WasmModule {
    /// With tracing.
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result = self.estimate_stored_size();
        {
            let _lock = rt::scoped(MutexGuard::new(self.signature_storage_mutex.p()));
            result = result.wrapping_add(self.signature_storage.total_reserved_size());
        }
        result = result.wrapping_add(self.type_feedback.estimate_current_memory_consumption());
        // For type_feedback.well_known_imports:
        result = result.wrapping_add(self.num_imported_functions as usize * size_of::<WellKnownImport>());
        result = result.wrapping_add(self.lazily_generated_names.estimate_current_memory_consumption());
        {
            let _compilation_hints_mutex_guard = rt::scoped(MutexGuard::new(self.compilation_hints_mutex.p()));
            result = result.wrapping_add(content_size_unordered_set(self.marked_for_tierup.p()));
            result = result.wrapping_add(content_size_map_2(self.feedback_slots_to_wire_byte_offsets.p()));
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"WasmModule: %zu\n".p(), rt::va!(result));
        }
        result
    }
}

/// Print the signature into the given {buffer}, using {delimiter} as separator
/// between parameter types and return types. If {buffer} is non-empty, it will
/// be null-terminated, even if the signature is cut off. Returns the number of
/// characters written, excluding the terminating null-byte.
pub unsafe fn print_signature(mut buffer: Vector<i8>, sig: Ptr<CanonicalSig>, delimiter: i8) -> usize {
    if buffer.empty() {
        return 0;
    }
    let old_size = buffer.size();
    let append_char = {
        let buffer = buffer.p();
        move |c: i8| {
            if buffer.size() == 1 {
                // Keep last character for '\0'.
                return;
            }
            *buffer.index(0).m() = c;
            buffer.add_assign(1);
        }
    };
    let range = sig.parameters();
    for t in rt::values(range.begin(), range.end()) {
        append_char(t.short_name());
    }
    append_char(delimiter);
    let range_2 = sig.returns();
    for t in rt::values(range_2.begin(), range_2.end()) {
        append_char(t.short_name());
    }
    *buffer.index(0).m() = 0;
    old_size.wrapping_sub(buffer.size())
}

/// Translate from function index to jump table offset.
pub unsafe fn jump_table_offset(module: Ptr<WasmModule>, func_index: i32) -> i32 {
    JumpTableAssembler::jump_slot_index_to_offset(declared_function_index(module, func_index) as u32) as i32
}

pub unsafe fn get_wire_bytes_hash(wire_bytes: Vector<u8>) -> usize {
    StringHasher::hash_sequential_string_i8(
        wire_bytes.begin().cast(),
        wire_bytes.size() as u32,
        HashSeed::default(),
        Ptr::null(),
    ) as usize
}

/// Get the required number of feedback slots for a function.
pub unsafe fn num_feedback_slots(module: Ptr<WasmModule>, func_index: i32) -> i32 {
    let _mutex_guard = rt::scoped(MutexGuard::new(module.type_feedback.mutex.p()));
    let it = module.type_feedback.feedback_for_function.find_mut_3(Ptr::to(&mut (func_index as u32)));
    if unordered_map::eq(it, module.type_feedback.feedback_for_function.end_mut()) {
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
        .wrapping_mul(it.second.call_targets.size() as i32)
        .wrapping_add(FeedbackConstants::HEADER_SLOTS)
}
