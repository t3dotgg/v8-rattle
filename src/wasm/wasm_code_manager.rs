// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-manager.cc, src/wasm/wasm-code-manager.h

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::OOMDetails;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::{KB, MB, ManagedTypeId, NULL_ADDRESS};
use crate::include::v8_isolate::MemoryPressureLevel;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PagePermissions};
use crate::include::v8_primitive::String;
use crate::lib::map;
use crate::lib::algorithm::fill_n;
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::hash_table::{HashConstIteratorWasmWrapperHandle, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, make_move_iterator, ne_wrap_iter, reverse_iterator};
use crate::lib::map::{
    MapConstIteratorWasmCodeUniquePtr, MapIteratorWasmCodeUniquePtr, MapU32U32, MapUsizePairUsize,
    MapWasmCodeUniquePtr, __map_const_iterator, ne,
};
use crate::lib::memory::{
    HashSharedPtr, UniquePtrArrayU32, UniquePtrArray_2, allocator, default_delete, eq_unique_ptr, make_shared,
    make_unique_4, make_unique_with_n, make_unique_with_n_2, shared_ptr, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::SetAddressRegion;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeConstIteratorUsizeValueType, TreeNodeU32U32, TreeNodeUsizePairUsize, __tree_const_iterator, __tree_node,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tuple::{
    TupleI8ArrayI8, TupleI8ArrayI8Usize_4, TupleI8ArrayI8Usize_5, TupleI8ArrayI8Usize_6, TupleI8ArrayI8Usize_7,
    TupleI8ArrayI8Usize_8, TupleI8ArrayU32_2, TupleI8ArrayUsizeFormattedStringPartI8Array_2,
    TupleI8ArrayUsizeFormattedStringPartI8Array_3, TupleI8ArrayUsizeFormattedStringPartI8Array_4,
    TupleI8ArrayUsizeFormattedStringPartI8Array_5, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4, TupleI8ArrayUsize_21, TupleI8ArrayUsize_22,
    TupleI8ArrayUsize_23, TupleI8ArrayUsize_24, TupleI8ArrayUsize_25, TupleI8ArrayUsize_26, get_mut_0, get_mut_1,
    get_mut_2_2, tuple, tuple_0,
};
use crate::lib::unordered_map::UnorderedMapWasmCode;
use crate::lib::unordered_set::UnorderedSetWasmWrapperHandle;
use crate::lib::utility::{PairUsizeConstWasmCode, PairWasmCodeVector, make_pair, pair};
use crate::lib::vector::{VectorU32PairWellKnownImport, VectorWasmCode, vector};
use crate::opaque::{UpdateResultTag, ValueTypeWasmCode};
use crate::src::base::macros;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_7, BitField};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_le_2, cmp_eq_impl_i32_usize, fatal, fatal_no_security_impact, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_i32, round_up_usize};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::string_format::{FormattedString, FormattedStringPartI8};
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::eq;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_with_size};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocInfoMode, RelocIteratorBase, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::safepoint_table::{SafepointEntry, SafepointTable};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::MachineSignature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::codegen::x64::assembler_x64::APPLY_MASK;
use crate::src::common::code_memory_access::{
    JitAllocationType, RwxMemoryWriteScope, ThreadIsolation, WritableJitAllocation, WritableJumpTablePair,
};
use crate::src::common::globals::{
    AllocationType, CODE_ALIGNMENT, DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB, GarbageCollectionReason, INT64_SIZE,
    NO_SOURCE_POSITION, SYSTEM_POINTER_SIZE, SaveFPRegsMode, WasmCodePointer,
};
use crate::src::copies::base::address_region::address_region_of;
use crate::src::copies::base::logging::{cmp_eq_impl_address_region, cmp_eq_impl_thread_id};
use crate::src::copies::base::macros::round_up;
use crate::src::copies::base::small_vector::INLINE_SIZE_1;
use crate::src::copies::lib::algorithm::{binary_search_trapping_instruction_data, sort_with_comp_wasm_code};
use crate::src::copies::lib::memory::{
    SharedPtrSharedPtrDefaultDeleteArray, atomic_load, atomic_store, make_unique_names_provider,
    make_unique_wasm_module_source_map,
};
use crate::src::copies::lib::ostream::endl;
use crate::src::debug::debug_interface::{DisassemblyCollector, disassemble};
use crate::src::execution::frame_constants::WasmFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::{CodeTag, Logger};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::backing_store::Call;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tasks::operations_barrier::{OperationsBarrier, OperationsBarrierToken};
use crate::src::trap_handler::handler_outside::{register_handler_data, release_handler_data};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation;
use crate::src::utils::allocation::{VirtualMemory, get_platform_page_allocator, set_permissions};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{compute_address_hash, print_f};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::compilation_environment::{CompilationState, WireBytesStorage};
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationResult, WasmCompilationResultKind};
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::pgo::dump_profile_to_file;
use crate::src::wasm::std_object_sizes::{content_size, content_size_map, content_size_unordered_set};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_debug::{DebugInfo, DebugSideTable};
use crate::src::wasm::wasm_engine::{
    WasmEngine, get_wasm_code_manager, get_wasm_engine, get_wasm_import_wrapper_cache,
    get_wasm_stack_entry_wrapper_cache,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_FUNCTION_PARAMS;
use crate::src::wasm::wasm_module::{
    LazilyGeneratedNames, ModuleWireBytes, WasmDebugSymbols, WasmDebugSymbolsType, WasmFunction, WasmModule,
    WireBytesRef, declared_function_index, jump_table_offset,
};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapU32WasmCodePointer};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::address_region::StartAddressLess;

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiData {
    pub target: atomic<usize, AtomicBaseTrue<usize>>,
    pub signature: AtomicPtr<*const MachineSignature>,
}

#[cfg(not(feature = "libv8.so"))]
impl FastApiData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            target: atomic::<usize, AtomicBaseTrue<usize>>::new(),
            signature: AtomicPtr::<*const MachineSignature>::new(),
        }
    }
}

/// Sorted, disjoint and non-overlapping memory regions. A region is of the
/// form [start, end). So there's no [start, end), [end, other_end),
/// because that should have been reduced to [start, other_end).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPool {
    pub regions: SetAddressRegion,
}

impl DisjointAllocationPool {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetAddressRegion::destroy(&raw mut (*this).regions); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { SetAddressRegion::construct(&raw mut (*this).regions); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_region(this: *mut Self, region: AddressRegion) {
        SetAddressRegion::construct_with_il(
            &raw mut (*this).regions,
            initializer_list::of(&[region]),
            rt::zeroed!(StartAddressLess),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { SetAddressRegion::empty(&raw const (*this).regions) }

    #[inline]
    pub unsafe fn regions(this: *const Self) -> *const SetAddressRegion { &raw const (*this).regions }
}

impl rt::Destroy for DisjointAllocationPool {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisjointAllocationPool) { DisjointAllocationPool::destroy(this) }
}

pub const INVALID_WASM_CODE_POINTER: WasmCodePointer = WasmCodePointer { value: u32::MAX };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCode {
    pub native_module: *mut NativeModule,
    pub instructions: *mut u8,
    pub signature_hash: usize,
    /// {meta_data} contains several byte vectors concatenated into one:
    ///  - trapping instructions data of size {trapping_instructions_size}
    ///  - relocation info of size {reloc_info_size}
    ///  - source positions of size {source_positions_size}
    ///  - deopt data of size {deopt_data_size}
    /// Note that the trapping instructions come first to ensure alignment.
    pub meta_data: UniquePtrArray_2<[u8; 0], *const u8>,
    pub instructions_size: u32,
    pub reloc_info_size: u32,
    pub source_positions_size: u32,
    pub inlining_positions_size: u32,
    pub deopt_data_size: u32,
    pub trapping_instructions_size: u32,
    /// The wasm function-index within the module.
    pub index: i32,
    pub constant_pool_offset: i32,
    pub stack_slots: i32,
    pub ool_spills: i32,
    /// Number and position of tagged parameters passed to this function via the
    /// stack, packed into a single uint32. These values are used by the stack
    /// walker (e.g. GC) to find references.
    pub tagged_parameter_slots: u32,
    /// We care about safepoint data for wasm-to-js functions, since there may be
    /// stack/register tagged values for large number conversions.
    pub safepoint_table_offset: i32,
    pub handler_table_offset: i32,
    pub code_comments_offset: i32,
    pub jump_table_info_offset: i32,
    pub unpadded_binary_size: i32,
    pub trap_handler_index: i32,
    pub effect_handlers_size: u32,
    /// Bit field, see below.
    pub flags: u8,
    pub ref_count_bitfield: atomic<u32, AtomicBaseTrue<u32>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmCodeKind {
    WasmFunction,
    WasmToCapiWrapper,
    WasmToJsWrapper,
    WasmStackEntryWrapper,
    JumpTable,
}

impl WasmCodeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::JumpTable as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl WasmCode {
    #[inline]
    pub unsafe fn get_record_write_builtin(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            SaveFPRegsMode::Ignore => builtin::RecordWriteIgnoreFP,
            SaveFPRegsMode::Save => builtin::RecordWriteSaveFP,
        }
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> Vector<u8> {
        vector_of_with_size::<*mut u8, Vector<u8>>((*this).instructions, (*this).instructions_size as usize)
    }

    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize { (*this).instructions as usize }

    #[inline]
    pub unsafe fn instructions_size(this: *const Self) -> usize { (*this).instructions_size as usize }

    #[inline]
    pub unsafe fn reloc_info(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(Self::trapping_instructions_data(this).end(), (*this).reloc_info_size as usize)
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(Self::reloc_info(this).end(), (*this).source_positions_size as usize)
    }

    #[inline]
    pub unsafe fn inlining_positions(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(Self::source_positions(this).end(), (*this).inlining_positions_size as usize)
    }

    #[inline]
    pub unsafe fn deopt_data(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(Self::inlining_positions(this).end(), (*this).deopt_data_size as usize)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index }

    /// Anonymous functions are functions that don't carry an index.
    #[inline]
    pub unsafe fn is_anonymous(this: *const Self) -> bool { (*this).index == ANONYMOUS_FUNC_INDEX }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> WasmCodeKind { BitField::<WasmCodeKind, 0, 3, u8>::decode((*this).flags) }

    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule { (*this).native_module }

    #[inline]
    pub unsafe fn tier(this: *const Self) -> ExecutionTier {
        BitField::<ExecutionTier, 3, 2, u8>::decode::<
            { BitField::<ExecutionTier, 3, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_3 },
        >((*this).flags)
    }

    #[inline]
    pub unsafe fn constant_pool_offset(this: *const Self) -> i32 { (*this).constant_pool_offset }

    #[inline]
    pub unsafe fn safepoint_table_offset(this: *const Self) -> i32 { (*this).safepoint_table_offset }

    #[inline]
    pub unsafe fn handler_table_offset(this: *const Self) -> i32 { (*this).handler_table_offset }

    #[inline]
    pub unsafe fn code_comments_offset(this: *const Self) -> i32 { (*this).code_comments_offset }

    #[inline]
    pub unsafe fn jump_table_info_offset(this: *const Self) -> i32 { (*this).jump_table_info_offset }

    #[inline]
    pub unsafe fn unpadded_binary_size(this: *const Self) -> i32 { (*this).unpadded_binary_size }

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> i32 { (*this).stack_slots }

    #[inline]
    pub unsafe fn ool_spills(this: *const Self) -> i32 { (*this).ool_spills }

    #[inline]
    pub unsafe fn signature_hash(this: *const Self) -> usize { (*this).signature_hash }

    #[inline]
    pub unsafe fn first_tagged_parameter_slot(this: *const Self) -> u16 {
        ((*this).tagged_parameter_slots >> 16) as u16
    }

    #[inline]
    pub unsafe fn num_tagged_parameter_slots(this: *const Self) -> u16 {
        ((*this).tagged_parameter_slots & 0xFFFF) as u16
    }

    #[inline]
    pub unsafe fn raw_tagged_parameter_slots_for_serialization(this: *const Self) -> u32 {
        (*this).tagged_parameter_slots
    }

    #[inline]
    pub unsafe fn is_liftoff(this: *const Self) -> bool { matches!(Self::tier(this), ExecutionTier::Liftoff) }

    #[inline]
    pub unsafe fn is_turbofan(this: *const Self) -> bool { matches!(Self::tier(this), ExecutionTier::Turbofan) }

    #[inline]
    pub unsafe fn contains(this: *const Self, pc: usize) -> bool {
        (*this).instructions as usize <= pc
            && pc < (*this).instructions.offset((*this).instructions_size as isize) as usize
    }

    /// Only Liftoff code that was generated for debugging can be inspected
    /// (otherwise debug side table positions would not match up).
    #[inline]
    pub unsafe fn is_inspectable(this: *const Self) -> bool {
        Self::is_liftoff(this) && !matches!(Self::for_debugging(this), ForDebugging::NotForDebugging)
    }

    #[inline]
    pub unsafe fn trapping_instructions_data(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data((*this).meta_data.get(), (*this).trapping_instructions_size as usize)
    }

    #[inline]
    pub unsafe fn trapping_instructions(this: *const Self) -> ConstVector<TrappingInstructionData> {
        ConstVector::<TrappingInstructionData>::cast_u8_vector(Self::trapping_instructions_data(this))
    }

    #[inline]
    pub unsafe fn effect_handlers(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(Self::deopt_data(this).end(), (*this).effect_handlers_size as usize)
    }

    #[inline]
    pub unsafe fn inc_ref(this: *mut Self) {
        AtomicBaseTrue::<u32>::fetch_add(&raw mut (*this).ref_count_bitfield.base, 1, MEMORY_ORDER_ACQ_REL);
    }

    /// Returns true if the refcount was incremented, false if {this->is_dying()}.
    #[inline]
    pub unsafe fn inc_ref_if_not_dying(this: *mut Self) -> bool {
        let mut old_field = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).ref_count_bitfield.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        loop {
            if Self::is_dying_with_bit_field_value(old_field) {
                return false;
            }
            if __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::compare_exchange_weak(
                &raw mut (*this).ref_count_bitfield.base.base,
                &raw mut old_field,
                old_field.wrapping_add(1),
                MEMORY_ORDER_ACQ_REL,
            ) {
                return true;
            }
        }
    }

    /// Decrement the ref count. Returns whether this code becomes dead and needs
    /// to be freed.
    #[inline]
    pub unsafe fn dec_ref(this: *mut Self) -> bool {
        let mut old_field = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).ref_count_bitfield.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        loop {
            if Self::refcount(old_field) == 1 {
                if Self::is_dying_with_bit_field_value(old_field) {
                    // The code was already on the path to deletion, only temporary
                    // C++ references to it are left. Decrement the refcount, and
                    // return true if it drops to zero.
                    return Self::dec_ref_on_dead_code(this);
                }
                // Otherwise, the code enters the path to destruction now.
                if __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::compare_exchange_weak(
                    &raw mut (*this).ref_count_bitfield.base.base,
                    &raw mut old_field,
                    old_field | Self::IS_DYING_MASK,
                    MEMORY_ORDER_ACQ_REL,
                ) {
                    // No other thread got in the way. Commit to the decision.
                    Self::dec_ref_on_potentially_dead_code(this);
                    return false;
                }
                // Another thread interfered. Re-evaluate what to do.
                continue;
            }
            if __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::compare_exchange_weak(
                &raw mut (*this).ref_count_bitfield.base.base,
                &raw mut old_field,
                old_field.wrapping_sub(1),
                MEMORY_ORDER_ACQ_REL,
            ) {
                return false;
            }
        }
    }

    /// Decrement the ref count on code that is known to be in use (i.e. the ref
    /// count cannot drop to zero here).
    #[inline]
    pub unsafe fn dec_ref_on_live_code(this: *mut Self) {
        AtomicBaseTrue::<u32>::fetch_sub(&raw mut (*this).ref_count_bitfield.base, 1, MEMORY_ORDER_ACQ_REL);
    }

    /// Decrement the ref count on code that is known to be dead, even though there
    /// might still be C++ references. Returns whether this drops the last
    /// reference and the code needs to be freed.
    #[inline]
    pub unsafe fn dec_ref_on_dead_code(this: *mut Self) -> bool {
        let old_bitfield_value =
            AtomicBaseTrue::<u32>::fetch_sub(&raw mut (*this).ref_count_bitfield.base, 1, MEMORY_ORDER_ACQ_REL);
        Self::refcount(old_bitfield_value) == 1
    }

    /// Returns whether this code was generated for debugging. If this returns
    /// {ForDebugging}, but {tier()} is not {kLiftoff}, then Liftoff compilation
    /// bailed out.
    #[inline]
    pub unsafe fn for_debugging(this: *const Self) -> ForDebugging {
        BitField::<ForDebugging, 5, 2, u8>::decode((*this).flags)
    }

    #[inline]
    pub unsafe fn is_dying(this: *const Self) -> bool {
        Self::is_dying_with_bit_field_value(__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).ref_count_bitfield.base.base,
            MEMORY_ORDER_ACQUIRE,
        ))
    }

    #[inline]
    pub unsafe fn is_dying_with_bit_field_value(bit_field_value: u32) -> bool {
        (bit_field_value & Self::IS_DYING_MASK) != 0
    }

    #[inline]
    pub unsafe fn refcount(bit_field_value: u32) -> u32 { bit_field_value & !Self::IS_DYING_MASK }

    /// Returns {true} for Liftoff code that sets up a feedback vector slot in its
    /// stack frame.
    /// TODO(jkummerow): This can be dropped when we ship Wasm inlining.
    #[inline]
    pub unsafe fn frame_has_feedback_slot(this: *const Self) -> bool {
        BitField::<bool, 7, 1, u8>::decode::<{ BitField::<bool, 7, 1, u8>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        native_module: *mut NativeModule,
        index: i32,
        instructions: Vector<u8>,
        stack_slots: i32,
        ool_spills: i32,
        tagged_parameter_slots: u32,
        safepoint_table_offset: i32,
        handler_table_offset: i32,
        constant_pool_offset: i32,
        code_comments_offset: i32,
        jump_table_info_offset: i32,
        unpadded_binary_size: i32,
        trapping_instructions_data: ConstVector<u8>,
        reloc_info: ConstVector<u8>,
        source_position_table: ConstVector<u8>,
        inlining_positions: ConstVector<u8>,
        deopt_data: ConstVector<u8>,
        kind: WasmCodeKind,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        signature_hash: usize,
        effect_handlers: ConstVector<u8>,
        frame_has_feedback_slot: bool,
    ) {
        (*this).native_module = native_module;
        (*this).instructions = instructions.begin();
        (*this).signature_hash = signature_hash;
        (*this).meta_data = Self::concatenate_bytes(
            this,
            initializer_list::of(&[
                trapping_instructions_data,
                reloc_info,
                source_position_table,
                inlining_positions,
                deopt_data,
                effect_handlers,
            ]),
        );
        (*this).instructions_size = instructions.size() as u32;
        (*this).reloc_info_size = reloc_info.size() as u32;
        (*this).source_positions_size = source_position_table.size() as u32;
        (*this).inlining_positions_size = inlining_positions.size() as u32;
        (*this).deopt_data_size = deopt_data.size() as u32;
        (*this).trapping_instructions_size = trapping_instructions_data.size() as u32;
        (*this).index = index;
        (*this).constant_pool_offset = constant_pool_offset;
        (*this).stack_slots = stack_slots;
        (*this).ool_spills = ool_spills;
        (*this).tagged_parameter_slots = tagged_parameter_slots;
        (*this).safepoint_table_offset = safepoint_table_offset;
        (*this).handler_table_offset = handler_table_offset;
        (*this).code_comments_offset = code_comments_offset;
        (*this).jump_table_info_offset = jump_table_info_offset;
        (*this).unpadded_binary_size = unpadded_binary_size;
        (*this).trap_handler_index = -1;
        (*this).effect_handlers_size = effect_handlers.size() as u32;
        (*this).flags = BitField::<WasmCodeKind, 0, 3, u8>::encode(kind)
            | BitField::<ExecutionTier, 3, 2, u8>::encode::<{ BIT_FIELD_SHIFT_3 }>(tier)
            | BitField::<ForDebugging, 5, 2, u8>::encode(for_debugging)
            | BitField::<bool, 7, 1, u8>::encode::<{ BIT_FIELD_SHIFT_7 }>(frame_has_feedback_slot);
        (*this).ref_count_bitfield = atomic::<u32, AtomicBaseTrue<u32>>::from_d(1);
    }

    /// Code objects that have been registered with the global trap
    /// handler within this process, will have a {trap_handler_index} associated
    /// with them.
    #[inline]
    pub unsafe fn trap_handler_index(this: *const Self) -> i32 {
        check!(Self::has_trap_handler_index(this), c"has_trap_handler_index()");
        (*this).trap_handler_index
    }

    #[inline]
    pub unsafe fn set_trap_handler_index(this: *mut Self, value: i32) {
        check!(!Self::has_trap_handler_index(this), c"!has_trap_handler_index()");
        (*this).trap_handler_index = value;
    }

    #[inline]
    pub unsafe fn has_trap_handler_index(this: *const Self) -> bool { (*this).trap_handler_index >= 0 }

    /// WasmCode is ref counted. Counters are held by:
    ///   1) The jump table / code table.
    ///   2) {WasmCodeRefScope}s.
    ///   3) The set of potentially dead code in the {WasmEngine}.
    /// If a decrement of (1) would drop the ref count to 0, that code becomes a
    /// candidate for garbage collection. At that point, we add a ref count for (3)
    /// *before* decrementing the counter to ensure the code stays alive as long as
    /// it's being used. Once the ref count drops to zero (i.e. after being removed
    /// from (3) and all (2)), the code object is deleted and the memory for the
    /// machine code is freed.
    /// The topmost bit is used to indicate that the code is in (3). It is stored
    /// in this same field to avoid race conditions between atomic updates to
    /// that state and the refcount.
    pub const IS_DYING_MASK: u32 = 0x8000_0000;
}

/// Unpublished code is still tied to the assumptions made when generating this
/// code; those will be checked right before publishing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnpublishedWasmCode {
    pub code: unique_ptr<WasmCode, default_delete<WasmCode>>,
    pub assumptions: unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
    pub for_deopt: bool,
}

impl UnpublishedWasmCode {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            code: unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut (*other).code),
            assumptions: unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::new_move(
                &raw mut (*other).assumptions,
            ),
            for_deopt: (*other).for_deopt,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr::<WasmCode, default_delete<WasmCode>>::assign_move_unique_ptr(
            &raw mut (*this).code,
            &raw mut (*other).code,
        );
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::assign_move_unique_ptr(
            &raw mut (*this).assumptions,
            &raw mut (*other).assumptions,
        );
        (*this).for_deopt = (*other).for_deopt;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::destroy_2::<()>(
            &raw mut (*this).assumptions,
        );
        unique_ptr::<WasmCode, default_delete<WasmCode>>::destroy_2::<()>(&raw mut (*this).code);
    }
}

rt::forward!(UnpublishedWasmCode as NewWithZone<*mut UnpublishedWasmCode, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(UnpublishedWasmCode as AssignMove<*mut UnpublishedWasmCode, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(UnpublishedWasmCode as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub static NO_ASSUMPTIONS: rt::Const<*mut AssumptionsJournal> =
    rt::Const::new(std::ptr::null_mut::<AssumptionsJournal>());

impl rt::Destroy for UnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnpublishedWasmCode) { UnpublishedWasmCode::destroy(this) }
}

/// Manages the code reservations and allocations of a single {NativeModule} or
/// the {WasmImportWrapperCache}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeAllocator {
    //
    // These fields are protected by the mutex in {NativeModule}.
    /// Code space that was reserved and is available for allocations
    /// (subset of {owned_code_space}).
    pub free_code_space: DisjointAllocationPool,
    /// Code space that was allocated before but is dead now. Full
    /// pages within this region are discarded. It's still a subset of
    /// {owned_code_space}.
    pub freed_code_space: DisjointAllocationPool,
    pub owned_code_space: vector<VirtualMemory, allocator<VirtualMemory>>,
    // End of fields protected by {mutex}.
    pub committed_code_space: atomic<usize, AtomicBaseTrue<usize>>,
    pub generated_code_size: atomic<usize, AtomicBaseTrue<usize>>,
    pub freed_code_size: atomic<usize, AtomicBaseTrue<usize>>,
    pub counter_updates: *mut DelayedCounterUpdates,
}

impl WasmCodeAllocator {
    #[inline]
    pub unsafe fn committed_code_space(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).committed_code_space.base.base,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    #[inline]
    pub unsafe fn generated_code_size(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).generated_code_size.base.base,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    #[inline]
    pub unsafe fn freed_code_size(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).freed_code_size.base.base,
            MEMORY_ORDER_ACQUIRE,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModule {
    // -- Fields of {NativeModule} start here.
    /// Keep the engine alive as long as this NativeModule is alive. In its
    /// destructor, the NativeModule still communicates with the WasmCodeManager,
    /// owned by the engine. This fields comes before other fields which also still
    /// access the engine (like the code allocator), so that it's destructor runs
    /// last.
    pub engine_scope: OperationsBarrierToken,
    /// Features enabled for this module. We keep a copy of the features that
    /// were enabled at the time of the creation of this native module,
    /// to be consistent across asynchronous compilations later.
    pub enabled_features: WasmEnabledFeatures,
    /// Compile-time imports requested for this module.
    pub compile_imports: CompileTimeImports,
    /// The decoded module, stored in a shared_ptr such that background compile
    /// tasks can keep this alive.
    pub module: shared_ptr<WasmModule, *const WasmModule>,
    /// Wire bytes, held in a shared_ptr so they can be kept alive by the
    /// {WireBytesStorage}, held by background compile tasks.
    pub wire_bytes: shared_ptr<UniqueArray<u8, *const u8>>,
    /// The first allocated jump table. Always used by external calls (from JS).
    /// Wasm calls might use one of the other jump tables stored in
    /// {code_space_data}.
    pub main_jump_table: *mut WasmCode,
    /// The first allocated far jump table.
    pub main_far_jump_table: *mut WasmCode,
    /// Lazy compile stub table, containing entries to jump to the
    /// {WasmCompileLazy} builtin, passing the function index.
    pub lazy_compile_table: *mut WasmCode,
    /// The compilation state keeps track of compilation tasks for this module.
    /// Note that its destructor blocks until all tasks are finished/aborted and
    /// hence needs to be destructed first when this native module dies.
    pub compilation_state: unique_ptr<CompilationState, default_delete<CompilationState>>,
    /// Array to handle number of function calls.
    pub tiering_budgets: UniquePtrArrayU32,
    /// This mutex protects concurrent calls to {add_code} and friends.
    /// TODO(dlehmann): Revert this to a regular {Mutex} again.
    /// This needs to be a {RecursiveMutex} only because of {CodeSpaceWriteScope}
    /// usages, which are (1) either at places that already hold the
    /// {allocation_mutex} or (2) because of multiple open {CodeSpaceWriteScope}s
    /// in the call hierarchy. Both are fixable.
    pub allocation_mutex: RecursiveMutex,
    //
    // Protected by {allocation_mutex}:
    /// Holds allocated code objects for fast lookup and deletion. For lookup based
    /// on pc, the key is the instruction start address of the value. Filled lazily
    /// from {new_owned_code} (below).
    pub owned_code: MapWasmCodeUniquePtr,
    /// Holds owned code which is not inserted into {owned_code} yet. It will be
    /// inserted on demand. This has much better performance than inserting
    /// individual code objects.
    pub new_owned_code: VectorWasmCode,
    /// Table of the latest code object per function, updated on initial
    /// compilation and tier up. The number of entries is
    /// {WasmModule::num_declared_functions}, i.e. there are no entries for
    /// imported functions.
    pub code_table: UniquePtrArray_2<[*mut WasmCode; 0], *mut *mut WasmCode>,
    /// CodePointerTable handles for all declared functions. The entries are
    /// initialized to point to the lazy compile table and will later be updated to
    /// point to the compiled code.
    pub code_pointer_handles: UniquePtrArray_2<[WasmCodePointer; 0], *mut WasmCodePointer>,
    /// The size will usually be num_declared_functions, except that we sometimes
    /// allocate larger arrays for testing.
    pub code_pointer_handles_size: usize,
    /// Data (especially jump table) per code space.
    pub code_space_data: vector<CodeSpaceData, allocator<CodeSpaceData>>,
    /// Debug information for this module. You only need to hold the allocation
    /// mutex while getting the {DebugInfo} pointer, or initializing this field.
    /// Further accesses to the {DebugInfo} do not need to be protected by the
    /// mutex.
    pub debug_info: unique_ptr<DebugInfo, default_delete<DebugInfo>>,
    pub source_map: unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>,
    pub names_provider: unique_ptr<NamesProvider, default_delete<NamesProvider>>,
    /// {WasmCodeAllocator} manages all code reservations and allocations for this
    /// {NativeModule}. It must be declared after {owned_code} so that its
    /// destructor runs before {owned_code}, removing memory ranges from the
    /// global {WasmCodeManager::lookup_map} before code objects are freed.
    pub code_allocator: WasmCodeAllocator,
    pub debug_state: DebugState,
    // End of fields protected by {allocation_mutex}.
    pub lazy_compile_frozen: bool,
    pub liftoff_bailout_count: atomic<usize, AtomicBaseTrue<usize>>,
    /// Whether the next instantiation should trigger repeated output of PGO data
    /// (if --wasm-pgo-to-file is enabled).
    pub should_pgo_data_be_written: AtomicBool,
    /// A lock-free quick-access flag to indicate whether code for this
    /// NativeModule might need to be logged in any isolate. This is updated by the
    /// {WasmEngine}, which keeps the source of truth. After checking this flag,
    /// you would typically call into {WasmEngine::log_code} which then checks
    /// (under a mutex) which isolate needs logging.
    pub log_code: AtomicBool,
    pub fast_api_data: shared_ptr<[FastApiData; 0], *mut FastApiData>,
    pub coverage_data: shared_ptr<WasmModuleCoverageData>,
    /// The native module does not belong to an isolate, so we cannot immediately
    /// update counters in an isolate. Store them here instead and publish them the
    /// next time we get hold of an isolate.
    pub counter_updates: DelayedCounterUpdates,
    /// The stack wrappers are compiled lazily and shared across modules, but the
    /// cache itself only holds weak pointers. Keep strong pointers in the module
    /// to keep them alive.
    pub stack_wrapper_mutex: Mutex,
    pub stack_entry_wrappers: UnorderedSetWasmWrapperHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTablesRef {
    pub jump_table_start: usize,
    pub far_jump_table_start: usize,
}

impl JumpTablesRef {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.far_jump_table_start != NULL_ADDRESS }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RemoveFilter {
    RemoveDebugCode,
    RemoveNonDebugCode,
    RemoveLiftoffCode,
    RemoveTurbofanCode,
    RemoveAllCode,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JumpTableType {
    JumpTable,
    FarJumpTable,
    LazyCompileTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpaceData {
    pub region: AddressRegion,
    pub jump_table: *mut WasmCode,
    pub far_jump_table: *mut WasmCode,
}

impl NativeModule {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::WasmNativeModule;

    pub const NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES: bool = true;
}

impl JumpTablesRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS } }
}

impl NativeModule {
    #[inline]
    pub unsafe fn jump_table_start(this: *const Self) -> usize {
        if !(*this).main_jump_table.is_null() {
            WasmCode::instruction_start((*this).main_jump_table)
        } else {
            NULL_ADDRESS
        }
    }

    #[inline]
    pub unsafe fn compilation_state(this: *const Self) -> *mut CompilationState { (*this).compilation_state.get() }

    #[inline]
    pub unsafe fn num_functions(this: *const Self) -> u32 {
        (*(*this).module.arrow()).num_declared_functions.wrapping_add((*(*this).module.arrow()).num_imported_functions)
    }

    #[inline]
    pub unsafe fn num_imported_functions(this: *const Self) -> u32 { (*(*this).module.arrow()).num_imported_functions }

    #[inline]
    pub unsafe fn num_declared_functions(this: *const Self) -> u32 { (*(*this).module.arrow()).num_declared_functions }

    #[inline]
    pub unsafe fn set_lazy_compile_frozen(this: *mut Self, frozen: bool) { (*this).lazy_compile_frozen = frozen; }

    #[inline]
    pub unsafe fn wire_bytes(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(
            rt::scoped(atomic_load(&raw const (*this).wire_bytes)).0.arrow(),
        ))
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *const WasmModule { (*this).module.get() }

    #[inline]
    pub unsafe fn shared_module(this: *const Self) -> shared_ptr<WasmModule, *const WasmModule> {
        shared_ptr::<WasmModule, *const WasmModule>::new_copy((*this).module)
    }

    #[inline]
    pub unsafe fn committed_code_space(this: *const Self) -> usize {
        WasmCodeAllocator::committed_code_space(&raw const (*this).code_allocator)
    }

    #[inline]
    pub unsafe fn generated_code_size(this: *const Self) -> usize {
        WasmCodeAllocator::generated_code_size(&raw const (*this).code_allocator)
    }

    #[inline]
    pub unsafe fn liftoff_bailout_count(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).liftoff_bailout_count.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// Scheduling a repeated task to write out PGO data is only
    /// needed once per module, not per instantiation.
    #[inline]
    pub unsafe fn should_pgo_data_be_written(this: *mut Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &raw mut (*this).should_pgo_data_be_written.base,
            false,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn has_wire_bytes(this: *const Self) -> bool {
        rt::scoped!(shared_ptr<UniqueArray<u8, *const u8>>, wire_bytes = atomic_load(&raw const (*this).wire_bytes));
        wire_bytes.to_bool() && !UniqueArray::<u8, *const u8>::empty(wire_bytes.arrow())
    }

    #[inline]
    pub unsafe fn add_liftoff_bailout(this: *mut Self) {
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).liftoff_bailout_count.base, 1, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn enabled_features(this: *const Self) -> WasmEnabledFeatures { (*this).enabled_features }

    #[inline]
    pub unsafe fn compile_imports(this: *const Self) -> *const CompileTimeImports { &raw const (*this).compile_imports }

    /// Check whether this modules is in debug state.
    #[inline]
    pub unsafe fn is_in_debug_state(this: *const Self) -> DebugState {
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        (*this).debug_state
    }

    #[inline]
    pub unsafe fn tiering_budget_array(this: *const Self) -> *mut atomic<u32, AtomicBaseTrue<u32>> {
        (*this).tiering_budgets.get()
    }

    #[inline]
    pub unsafe fn log_code(this: *const Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).log_code.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn enable_code_logging(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).log_code.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn disable_code_logging(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).log_code.base,
            false,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// This function tries to set the fast API call target of function import
    /// `index`. If the call target has been set before with a different value,
    /// then this function returns false, and this import will be marked as not
    /// suitable for well-known imports, i.e. all existing compiled code of the
    /// module gets flushed, and future calls to this import will not use fast API
    /// calls.
    #[inline]
    pub unsafe fn try_set_fast_api_call_target(this: *mut Self, func_index: i32, target: usize) -> bool {
        let mut old_val = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*(*this).fast_api_data.index(func_index as isize)).target.base.base,
            MEMORY_ORDER_RELAXED,
        );
        if old_val == target {
            return true;
        }
        if old_val != NULL_ADDRESS {
            // If already a different target is stored, then there are conflicting
            // targets and fast api calls are not possible. In that case the import
            // will be marked as not suitable for well-known imports, and the
            // `fast_api_target` of this import will never be used anymore in the
            // future.
            return false;
        }
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_strong(
            &raw mut (*(*this).fast_api_data.index(func_index as isize)).target.base.base,
            &raw mut old_val,
            target,
            MEMORY_ORDER_RELAXED,
        ) {
            return true;
        }
        // If a concurrent call to `TrySetFastAPICallTarget` set the call target to
        // the same value as this call, we consider also this call successful.
        old_val == target
    }

    #[inline]
    pub unsafe fn fast_api_data(this: *const Self) -> *const shared_ptr<[FastApiData; 0], *mut FastApiData> {
        &raw const (*this).fast_api_data
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Stores the signature of the C++ call target of an imported web API
    /// function. The signature got copied from the `FunctionTemplateInfo` object
    /// of the web API function into the `signature_storage` of the `WasmModule` so
    /// that it stays alive as long as the `WasmModule` exists.
    #[inline]
    pub unsafe fn set_fast_api_signature(this: *mut Self, func_index: i32, sig: *const MachineSignature) {
        AtomicPtr::<*const MachineSignature>::assign(
            &raw mut (*(*this).fast_api_data.index(func_index as isize)).signature,
            sig,
        );
    }

    #[inline]
    pub unsafe fn has_fast_api_signature(this: *mut Self, index: i32) -> bool {
        !__atomic_base::<*const MachineSignature, __cxx_atomic_base_impl<*const MachineSignature>>::to_machine_signature_ptr(&raw const (*(*this).fast_api_data.index(index as isize)).signature.base).is_null()
    }

    #[inline]
    pub unsafe fn coverage_data(this: *const Self) -> *const shared_ptr<WasmModuleCoverageData> {
        &raw const (*this).coverage_data
    }

    #[inline]
    pub unsafe fn counter_updates(this: *mut Self) -> *mut DelayedCounterUpdates { &raw mut (*this).counter_updates }

    #[inline]
    pub unsafe fn register_stack_entry_wrapper(this: *mut Self, mut wrapper: shared_ptr<WasmWrapperHandle>) {
        let _wrapper = rt::guard(&raw mut wrapper);
        let _guard = rt::scoped(MutexGuard::from_mutex(&raw mut (*this).stack_wrapper_mutex));
        UnorderedSetWasmWrapperHandle::insert_3(&raw mut (*this).stack_entry_wrappers, &raw mut wrapper);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeManager {
    pub max_committed_code_space: usize,
    pub total_committed_code_space: atomic<usize, AtomicBaseTrue<usize>>,
    /// If the committed code space exceeds {critical_committed_code_space}, then
    /// we trigger a GC before creating the next module. This value is set to the
    /// currently committed space plus 50% of the available code space on creation
    /// and updated after each GC.
    pub critical_committed_code_space: atomic<usize, AtomicBaseTrue<usize>>,
    pub native_modules_mutex: Mutex,
    //
    // Protected by {native_modules_mutex}:
    pub lookup_map: MapUsizePairUsize,
    // End of fields protected by {native_modules_mutex}.
    /// We remember the end address of the last allocated code space and use that
    /// as a hint for the next code space. As the WasmCodeManager is shared by the
    /// whole process this ensures that Wasm code spaces are allocated next to each
    /// other with a high likelyhood. This improves the performance of cross-module
    /// calls as the branch predictor can only predict indirect call targets within
    /// a certain range around the call instruction.
    pub next_code_space_hint: atomic<usize, AtomicBaseTrue<usize>>,
}

impl WasmCodeManager {
    #[inline]
    pub unsafe fn committed_code_space(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).total_committed_code_space.base.base,
            MEMORY_ORDER_SEQ_CST,
        )
    }
}

/// {WasmCodeRefScope}s form a perfect stack. New {WasmCode} pointers generated
/// by e.g. creating new code or looking up code by its address are added to the
/// top-most {WasmCodeRefScope}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeRefScope {
    pub previous_scope: *mut WasmCodeRefScope,
    pub code_ptrs: vector<*mut WasmCode, allocator<*mut WasmCode>>,
}

impl rt::Destroy for WasmCodeRefScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeRefScope) { WasmCodeRefScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeLookupCache {
    pub cache: [CacheEntry; WasmCodeLookupCache::WASM_CODE_LOOKUP_CACHE_SIZE as usize],
}

impl WasmCodeLookupCache {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).cache as *mut CacheEntry, rt::len(&raw const (*this).cache));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheEntry {
    pub pc: atomic<usize, AtomicBaseTrue<usize>>,
    pub code: *mut WasmCode,
    pub safepoint_entry: SafepointEntry,
}

impl CacheEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            pc: atomic::<usize, AtomicBaseTrue<usize>>::new(),
            code: std::ptr::null_mut::<WasmCode>(),
            safepoint_entry: SafepointEntry::new(),
        }
    }
}

impl rt::Destroy for CacheEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CacheEntry) { CacheEntry::destroy(this) }
}

impl WasmCodeLookupCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(&raw mut (*this).cache as *mut CacheEntry, rt::len(&raw const (*this).cache), |e_1| {
            *e_1 = CacheEntry::new()
        });
        Self::flush(this);
    }
}

impl CacheEntry {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SafepointEntry::destroy(&raw mut (*this).safepoint_entry); }
}

impl WasmCodeLookupCache {
    pub const WASM_CODE_LOOKUP_CACHE_SIZE: i32 = 1024;
}

// Check that {WasmCode} objects are sufficiently small. We create many of them,
// often for rather small functions.
// Increase the limit if needed, but first check if the size increase is
// justified.
const _: () = assert!(size_of::<WasmCode>() <= 128);

impl DisjointAllocationPool {
    /// Merge the parameter region into this object. The assumption is that the
    /// passed parameter is not intersecting this object - for example, it was
    /// obtained from a previous Allocate. Returns the merged region.
    pub unsafe fn merge(this: *mut Self, new_region: AddressRegion) -> AddressRegion {
        // Find the possible insertion position by identifying the first region whose
        // start address is not less than that of {new_region}. Since there cannot be
        // any overlap between regions, this also means that the start of {above} is
        // bigger or equal than the *end* of {new_region}.
        let above = SetAddressRegion::lower_bound(&raw mut (*this).regions, &raw const new_region);
        // Check whether to merge with {above}.
        if ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
            above,
            SetAddressRegion::end_mut(&raw mut (*this).regions),
        ) && new_region.end()
            == (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                &raw const above,
            ))
            .begin()
        {
            let mut merged_region = AddressRegion::with_address(
                new_region.begin(),
                new_region.size().wrapping_add(
                    (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                        &raw const above,
                    ))
                    .size(),
                ),
            );
            // Check whether to also merge with the region below.
            if ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
                above,
                SetAddressRegion::begin_mut(&raw mut (*this).regions),
            ) {
                let mut below = above;
                __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::dec(
                    &raw mut below,
                );
                if (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                    &raw const below,
                ))
                .end()
                    == new_region.begin()
                {
                    merged_region = AddressRegion::with_address((*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(&raw const below)).begin(), (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(&raw const below)).size().wrapping_add(merged_region.size()));
                    SetAddressRegion::erase::<
                        __tree_node<AddressRegion, AddressRegion>,
                        allocator<__tree_node<AddressRegion, AddressRegion>>,
                    >(&raw mut (*this).regions, below);
                }
            }
            let insert_pos = SetAddressRegion::erase::<
                __tree_node<AddressRegion, AddressRegion>,
                allocator<__tree_node<AddressRegion, AddressRegion>>,
            >(&raw mut (*this).regions, above);
            SetAddressRegion::insert_tree_const_iterator_copy(
                &raw mut (*this).regions,
                insert_pos,
                &raw const merged_region,
            );
            return merged_region;
        }
        // No element below, and not adjavent to {above}: insert and done.
        if eq_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
            above,
            SetAddressRegion::begin_mut(&raw mut (*this).regions),
        ) {
            SetAddressRegion::insert_tree_const_iterator_copy(&raw mut (*this).regions, above, &raw const new_region);
            return new_region;
        }
        let mut below = above;
        __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::dec(&raw mut below);
        // Consistency check:
        // Adjacent to {below}: merge and done.
        if (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
            &raw const below,
        ))
        .end()
            == new_region.begin()
        {
            let mut merged_region = AddressRegion::with_address(
                (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                    &raw const below,
                ))
                .begin(),
                (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                    &raw const below,
                ))
                .size()
                .wrapping_add(new_region.size()),
            );
            SetAddressRegion::erase::<
                __tree_node<AddressRegion, AddressRegion>,
                allocator<__tree_node<AddressRegion, AddressRegion>>,
            >(&raw mut (*this).regions, below);
            SetAddressRegion::insert_tree_const_iterator_copy(
                &raw mut (*this).regions,
                above,
                &raw const merged_region,
            );
            return merged_region;
        }
        // Not adjacent to any existing region: insert between {below} and {above}.
        SetAddressRegion::insert_tree_const_iterator_copy(&raw mut (*this).regions, above, &raw const new_region);
        new_region
    }

    /// Allocate a contiguous region of size {size}. Return an empty region on
    /// failure.
    pub unsafe fn allocate(this: *mut Self, size: usize) -> AddressRegion {
        Self::allocate_in_region(this, size, AddressRegion::with_address(NULL_ADDRESS, usize::MAX))
    }

    /// Allocate a contiguous region of size {size} within {region}. Return an
    /// empty region on failure.
    pub unsafe fn allocate_in_region(this: *mut Self, size: usize, region: AddressRegion) -> AddressRegion {
        // Get an iterator to the first contained region whose start address is not
        // smaller than the start address of {region}. Start the search from the
        // region one before that (the last one whose start address is smaller).
        let mut it = SetAddressRegion::lower_bound(&raw mut (*this).regions, &raw const region);
        if ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
            it,
            SetAddressRegion::begin_mut(&raw mut (*this).regions),
        ) {
            __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::dec(&raw mut it);
        }
        let end = SetAddressRegion::end_mut(&raw mut (*this).regions);
        while ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(it, end) {
            'next: {
                let overlap =
                    (*__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::arrow(
                        &raw const it,
                    ))
                    .get_overlap(region);
                if size > overlap.size() {
                    break 'next;
                }
                let ret_ = AddressRegion::with_address(overlap.begin(), size);
                let old =
                    *__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::deref::<
                        AddressRegion,
                    >(&raw const it);
                let insert_pos = SetAddressRegion::erase::<
                    __tree_node<AddressRegion, AddressRegion>,
                    allocator<__tree_node<AddressRegion, AddressRegion>>,
                >(&raw mut (*this).regions, it);
                if size == old.size() {
                    // We use the full region --> nothing to add back.
                } else if ret_.begin() == old.begin() {
                    // We return a region at the start --> shrink old region from front.
                    SetAddressRegion::insert_tree_const_iterator::<__tree_node<AddressRegion, AddressRegion>>(
                        &raw mut (*this).regions,
                        insert_pos,
                        &mut AddressRegion::with_address(old.begin().wrapping_add(size), old.size().wrapping_sub(size)),
                    );
                } else if ret_.end() == old.end() {
                    // We return a region at the end --> shrink remaining region.
                    SetAddressRegion::insert_tree_const_iterator::<__tree_node<AddressRegion, AddressRegion>>(
                        &raw mut (*this).regions,
                        insert_pos,
                        &mut AddressRegion::with_address(old.begin(), old.size().wrapping_sub(size)),
                    );
                } else {
                    // We return something in the middle --> split the remaining region
                    // (insert the region with smaller address first).
                    SetAddressRegion::insert_tree_const_iterator::<__tree_node<AddressRegion, AddressRegion>>(
                        &raw mut (*this).regions,
                        insert_pos,
                        &mut AddressRegion::with_address(old.begin(), ret_.begin().wrapping_sub(old.begin())),
                    );
                    SetAddressRegion::insert_tree_const_iterator::<__tree_node<AddressRegion, AddressRegion>>(
                        &raw mut (*this).regions,
                        insert_pos,
                        &mut AddressRegion::with_address(ret_.end(), old.end().wrapping_sub(ret_.end())),
                    );
                }
                return ret_;
            }
            __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::inc(&raw mut it);
        }
        AddressRegion::new()
    }
}

impl WasmCode {
    pub unsafe fn constant_pool(this: *const Self) -> usize { NULL_ADDRESS }

    pub unsafe fn handler_table(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add((*this).handler_table_offset as usize)
    }

    pub unsafe fn handler_table_size(this: *const Self) -> i32 {
        (*this).constant_pool_offset.wrapping_sub((*this).handler_table_offset)
    }

    pub unsafe fn code_comments(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add((*this).code_comments_offset as usize)
    }

    pub unsafe fn code_comments_size(this: *const Self) -> i32 {
        (*this).jump_table_info_offset.wrapping_sub((*this).code_comments_offset)
    }

    pub unsafe fn jump_table_info(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add((*this).jump_table_info_offset as usize)
    }

    pub unsafe fn jump_table_info_size(this: *const Self) -> i32 {
        (*this).unpadded_binary_size.wrapping_sub((*this).jump_table_info_offset)
    }

    pub unsafe fn concatenate_bytes(
        this: *mut Self,
        vectors: initializer_list<ConstVector<u8>>,
    ) -> UniquePtrArray_2<[u8; 0], *const u8> {
        let mut total_size: usize = 0;
        for vec in rt::each(vectors.begin(), vectors.end()) {
            total_size = total_size.wrapping_add((*vec).size());
        }
        // Use default-initialization (== no initialization).
        rt::scoped!(UniquePtrArray_2<[u8; 0], *mut u8>, result = UniquePtrArray_2::<[u8; 0], *mut u8>::with_ptr(rt::operator_new_array(rt::array_size::<u8>(total_size, 0)) as *mut u8));
        let mut ptr = result.get();
        for vec in rt::each(vectors.begin(), vectors.end()) {
            if (*vec).empty() {
                // Avoid nullptr in {memcpy}.
                continue;
            }
            rt::memcpy(ptr as *mut rt::c_void, (*vec).begin() as *const rt::c_void, (*vec).size());
            ptr = ptr.add((*vec).size());
        }
        UniquePtrArray_2::<[u8; 0], *const u8>::from_u8(&raw mut result)
    }

    /// Register trapping instruction information with the trap handler. Sets
    /// trap_handler_index.
    pub unsafe fn register_trap_handler_data(this: *mut Self) {
        if !matches!(Self::kind(this), WasmCodeKind::WasmFunction) {
            return;
        }
        if (*this).trapping_instructions_size == 0 {
            return;
        }
        let base = Self::instruction_start(this);
        let size = Self::instructions(this).size();
        let protected_instruction_data = Self::trapping_instructions(this);
        let index =
            register_handler_data(base, size, protected_instruction_data.size(), protected_instruction_data.begin());
        // TODO(eholk): if index is negative, fail.
        check_le_2!(0, index, c"0 <= index");
        Self::set_trap_handler_index(this, index);
    }

    pub unsafe fn should_be_logged(isolate: *mut Isolate) -> bool {
        // The return value is cached in {WasmEngine::IsolateData::log_codes}. Ensure
        // to call {WasmEngine::enable_code_logging} if this return value would change
        // for any isolate. Otherwise we might lose code events.
        Isolate::is_logging_code_creation(isolate)
    }

    /// Tries to get a reasonable name. Lazily looks up the name section, and falls
    /// back to the function index. Return value is guaranteed to not be empty.
    pub unsafe fn debug_name(ret: *mut string, this: *const Self) {
        match Self::kind(this) {
            WasmCodeKind::WasmToCapiWrapper => {
                *ret = string::with_s(c"wasm-to-c".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::JumpTable => {
                *ret = string::with_s(c"jump-table".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::WasmToJsWrapper => {
                *ret = string::with_s(c"wasm-to-js".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::WasmStackEntryWrapper => {
                *ret = string::with_s(c"wasm-stack-entry".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::WasmFunction => {
                // Gets handled below
            }
        }
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(Self::native_module(this)));
        let module = NativeModule::module(Self::native_module(this));
        let name_ref = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            wire_bytes,
            Self::index(this) as u32,
        );
        let name = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, name_ref);
        *ret = string::new();
        let _name_buffer = rt::guard(ret);
        if name.empty() {
            string::resize(ret, 32);
            string::resize(
                ret,
                sn_print_f(
                    <span<i8>>::from_r(vector_of_with_size::<*mut i8, Vector<i8>>(
                        string::front_mut(ret),
                        string::size(ret),
                    )),
                    c"wasm-function[%d]".as_ptr(),
                    rt::va!(Self::index(this)),
                ) as usize,
            );
        } else {
            string::append_with_last_str(ret, name.begin(), name.end());
        }
        core::mem::forget(_name_buffer);
    }

    pub unsafe fn log_code(this: *const Self, isolate: *mut Isolate, source_url: *const i8, script_id: i32) {
        if Self::is_anonymous(this) && !matches!(Self::kind(this), WasmCodeKind::WasmToJsWrapper) {
            return;
        }
        rt::object!(string, fn_name = Self::debug_name(this));
        let name = vector_of::<string, i8>(fn_name).to_i8_vector();
        // Record source positions before adding code, otherwise when code is added,
        // there are no source positions to associate with the added code.
        if !Self::source_positions(this).empty() {
            let logger = Isolate::v8_file_logger(isolate);
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::wasm_code_line_pos_info_record_event(
                    logger,
                    Self::instruction_start(this),
                    Self::source_positions(this),
                );
            }
        }
        let mut code_offset: i32 = 0;
        if !Self::is_anonymous(this) {
            code_offset = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*NativeModule::module((*this).native_module)).functions,
                (*this).index as usize,
            ))
            .code
            .offset() as i32;
        }
        Logger::code_create_event_wasm_code(
            Isolate::logger(isolate),
            CodeTag::Function,
            this,
            name,
            source_url,
            code_offset,
            script_id,
        );
    }
}

pub unsafe fn trapping_instruction_data_compare(left: TrappingInstructionData, right: TrappingInstructionData) -> bool {
    left.instr_offset < right.instr_offset
}

pub unsafe fn trapping_instruction_data_compare_plain(
    p0: *const TrappingInstructionData,
    p1: *const TrappingInstructionData,
) -> bool {
    trapping_instruction_data_compare(*p0, *p1)
}

impl WasmCode {
    pub unsafe fn is_trapping_instruction(this: *mut Self, pc: usize) -> bool {
        let instructions = Self::trapping_instructions(this);
        let offset = TrappingInstructionData { instr_offset: pc.wrapping_sub(Self::instruction_start(this)) as u32 };
        binary_search_trapping_instruction_data(
            instructions.begin(),
            instructions.end(),
            &raw const offset,
            Some(trapping_instruction_data_compare_plain),
        )
    }

    pub unsafe fn validate(this: *const Self) {
        // The packing strategy for {tagged_parameter_slots} only works if both the
        // max number of parameters and their max combined stack slot usage fits into
        // their respective half of the result value.
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS < u16::MAX as usize) };
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS * 4 < u16::MAX as usize) };
    }

    pub unsafe fn maybe_print(this: *const Self) {
        // Determines whether flags want this code to be printed.
        let function_index_matches =
            !Self::is_anonymous(this) && V8_FLAGS.print_wasm_code_function_index.to_i32() == Self::index(this);
        if FlagValues::PRINT_CODE.to_bool()
            || if matches!(Self::kind(this), WasmCodeKind::WasmFunction) {
                V8_FLAGS.print_wasm_code.to_bool() || function_index_matches
            } else {
                V8_FLAGS.print_wasm_stub_code.value()
            }
        {
            rt::object!(string, name = Self::debug_name(this));
            Self::print(this, string::c_str(name));
        }
    }

    pub unsafe fn print(this: *const Self, name: *const i8) {
        rt::object!(os = StdoutStream::construct());
        print_str(os as *mut ostream, c"--- WebAssembly code ---\n".as_ptr());
        Self::disassemble(this, name, os as *mut ostream, NULL_ADDRESS);
        if !(*this).native_module.is_null() && NativeModule::has_debug_info((*this).native_module) {
            let debug_side_table =
                DebugInfo::get_debug_side_table_if_exists(NativeModule::get_debug_info((*this).native_module), this);
            if !debug_side_table.is_null() {
                DebugSideTable::print(debug_side_table, os as *mut ostream);
            }
        }
        print_str(os as *mut ostream, c"--- End code ---\n".as_ptr());
    }

    pub unsafe fn disassemble(this: *const Self, name: *const i8, os: *mut ostream, current_pc: usize) {
        if !name.is_null() {
            print_str(print_str(print_str(os, c"name: ".as_ptr()), name), c"\n".as_ptr());
        }
        if !Self::is_anonymous(this) {
            print_str(ostream::shl_i32(print_str(os, c"index: ".as_ptr()), Self::index(this)), c"\n".as_ptr());
        }
        print_str(
            print_str(print_str(os, c"kind: ".as_ptr()), get_wasm_code_kind_as_string(Self::kind(this))),
            c"\n".as_ptr(),
        );
        if matches!(Self::kind(this), WasmCodeKind::WasmFunction) {
            let compiler: *const i8 = if Self::is_liftoff(this) {
                if !matches!(Self::for_debugging(this), ForDebugging::NotForDebugging) {
                    c"Liftoff (debug)".as_ptr()
                } else {
                    c"Liftoff".as_ptr()
                }
            } else {
                c"TurboFan".as_ptr()
            };
            print_str(print_str(print_str(os, c"compiler: ".as_ptr()), compiler), c"\n".as_ptr());
        }
        let padding = Self::instructions(this).size().wrapping_sub((*this).unpadded_binary_size as usize);
        print_str(
            ostream::shl_usize(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_usize(
                                print_str(os, c"Body (size = ".as_ptr()),
                                Self::instructions(this).size(),
                            ),
                            c" = ".as_ptr(),
                        ),
                        (*this).unpadded_binary_size,
                    ),
                    c" + ".as_ptr(),
                ),
                padding,
            ),
            c" padding)\n".as_ptr(),
        );
        let mut instruction_size = (*this).unpadded_binary_size;
        if (*this).constant_pool_offset < instruction_size {
            instruction_size = (*this).constant_pool_offset;
        }
        if (*this).safepoint_table_offset != 0 && (*this).safepoint_table_offset < instruction_size {
            instruction_size = (*this).safepoint_table_offset;
        }
        if (*this).handler_table_offset < instruction_size {
            instruction_size = (*this).handler_table_offset;
        }
        print_str(
            ostream::shl_void(
                print_str(
                    ostream::shl_void(
                        print_str(
                            ostream::shl_i32(print_str(os, c"Instructions (size = ".as_ptr()), instruction_size),
                            c", ".as_ptr(),
                        ),
                        Self::instructions(this).begin() as *const rt::c_void,
                    ),
                    c"-".as_ptr(),
                ),
                Self::instructions(this).begin().offset(instruction_size as isize) as *const rt::c_void,
            ),
            c")\n".as_ptr(),
        );
    }
}

/// Return a textual description of the kind.
pub unsafe fn get_wasm_code_kind_as_string(kind: WasmCodeKind) -> *const i8 {
    match kind {
        WasmCodeKind::WasmFunction => c"wasm function".as_ptr(),
        WasmCodeKind::WasmToCapiWrapper => c"wasm-to-capi".as_ptr(),
        WasmCodeKind::WasmToJsWrapper => c"wasm-to-js".as_ptr(),
        WasmCodeKind::WasmStackEntryWrapper => c"wasm-stack-entry".as_ptr(),
        WasmCodeKind::JumpTable => c"jump table".as_ptr(),
    }
}

impl WasmCode {
    pub unsafe fn destroy(this: *mut Self) {
        if Self::has_trap_handler_index(this) {
            release_handler_data(Self::trap_handler_index(this));
        }
        UniquePtrArray_2::<[u8; 0], *const u8>::destroy(&raw mut (*this).meta_data);
    }
}

rt::forward!(WasmCode as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WasmCode {
    /// Slow path for {dec_ref}: The code becomes potentially dead. Schedule it
    /// for consideration in the next Code GC cycle.
    #[inline(never)]
    pub unsafe fn dec_ref_on_potentially_dead_code(this: *mut Self) {
        WasmEngine::add_potentially_dead_code(get_wasm_engine(), this);
    }

    /// Decrement the ref count on a set of {WasmCode} objects, potentially
    /// belonging to different {NativeModule}s. Dead code will be deleted.
    pub unsafe fn decrement_ref_count(code_vec: ConstVector<*mut Self>) {
        // Decrement the ref counter of all given code objects. Keep the ones whose
        // ref count drops to zero.
        rt::scoped!(UnorderedMapWasmCode, dead_code = UnorderedMapWasmCode::new());
        rt::scoped!(
            vector<*mut Self, allocator<*mut Self>>,
            dead_import_wrappers = vector::<*mut Self, allocator<*mut Self>>::new()
        );
        rt::scoped!(
            vector<*mut Self, allocator<*mut Self>>,
            dead_stack_wrappers = vector::<*mut Self, allocator<*mut Self>>::new()
        );
        for code in rt::values(code_vec.begin(), code_vec.end()) {
            if !Self::dec_ref(code) {
                // Remaining references.
                continue;
            }
            let native_module = Self::native_module(code);
            if !native_module.is_null() {
                vector::<*mut Self, allocator<*mut Self>>::push_back_copy(
                    UnorderedMapWasmCode::index_copy_2(&raw mut dead_code, &raw const native_module),
                    code,
                );
            } else if matches!(Self::kind(code), WasmCodeKind::WasmStackEntryWrapper) {
                vector::<*mut Self, allocator<*mut Self>>::push_back_copy(&raw mut dead_stack_wrappers, code);
            } else {
                vector::<*mut Self, allocator<*mut Self>>::push_back_copy(&raw mut dead_import_wrappers, code);
            }
        }
        if UnorderedMapWasmCode::empty(&raw const dead_code)
            && vector::<*mut Self, allocator<*mut Self>>::empty(&raw const dead_import_wrappers)
            && vector::<*mut Self, allocator<*mut Self>>::empty(&raw const dead_stack_wrappers)
        {
            return;
        }
        WasmEngine::free_dead_code(
            get_wasm_engine(),
            &raw const dead_code,
            &raw mut dead_import_wrappers,
            &raw mut dead_stack_wrappers,
        );
    }

    /// Returns the last source position before {offset}.
    pub unsafe fn get_source_position_before(this: *mut Self, code_offset: i32) -> SourcePosition {
        let mut position = SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED);
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct_with_bytes(
                    Self::source_positions(this),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(iterator)
                && SourcePositionTableIterator::code_offset(iterator) < code_offset
            {
                position = SourcePositionTableIterator::source_position(iterator);
                SourcePositionTableIterator::advance(iterator);
            }
        }
        position
    }

    pub unsafe fn get_source_offset_before(this: *mut Self, code_offset: i32) -> i32 {
        Self::get_source_position_before(this, code_offset).script_offset()
    }

    pub unsafe fn get_inlining_position(this: *const Self, inlining_id: i32) -> tuple<i32, bool, SourcePosition> {
        let elem_size: usize = size_of::<i32>() + size_of::<bool>() + size_of::<SourcePosition>();
        let start = Self::inlining_positions(this).begin().add(elem_size.wrapping_mul(inlining_id as usize));
        let mut result = tuple::<i32, bool, SourcePosition>::new_i32();
        *get_mut_0::<i32, bool, SourcePosition>(&raw mut result) = (start as *const i32).read_unaligned();
        rt::memcpy_inline(
            get_mut_1::<i32, bool, SourcePosition>(&raw mut result) as *mut rt::c_void,
            start.add(size_of::<i32>()) as *const rt::c_void,
            size_of::<bool>(),
        );
        rt::memcpy_inline(
            get_mut_2_2::<i32, bool, SourcePosition>(&raw mut result) as *mut rt::c_void,
            start.add(size_of::<i32>()).add(size_of::<bool>()) as *const rt::c_void,
            size_of::<SourcePosition>(),
        );
        result
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        // For meta_data.
        result = result.wrapping_add(
            (*this)
                .trapping_instructions_size
                .wrapping_add((*this).reloc_info_size)
                .wrapping_add((*this).source_positions_size)
                .wrapping_add((*this).inlining_positions_size)
                .wrapping_add((*this).deopt_data_size) as usize,
        );
        result
    }
}

impl WasmCodeAllocator {
    /// The passed {DelayedCounterUpdates} object must outlive the
    /// {WasmCodeAllocator}. It's typically a field in the class which also holds
    /// the code allocator.
    pub unsafe fn construct(this: *mut Self, counter_updates: *mut DelayedCounterUpdates) {
        DisjointAllocationPool::construct(&raw mut (*this).free_code_space);
        DisjointAllocationPool::construct(&raw mut (*this).freed_code_space);
        (*this).owned_code_space = vector::<VirtualMemory, allocator<VirtualMemory>>::new();
        (*this).committed_code_space = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).generated_code_size = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).freed_code_size = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).counter_updates = counter_updates;
        vector::<VirtualMemory, allocator<VirtualMemory>>::reserve_7(&raw mut (*this).owned_code_space, 4);
    }

    pub unsafe fn destroy(this: *mut Self) {
        WasmCodeManager::free_native_module(
            get_wasm_code_manager(),
            vector_of::<vector<VirtualMemory, allocator<VirtualMemory>>, VirtualMemory>(
                &raw mut (*this).owned_code_space,
            ),
            Self::committed_code_space(this),
        );
        vector::<VirtualMemory, allocator<VirtualMemory>>::destroy_2(&raw mut (*this).owned_code_space);
        DisjointAllocationPool::destroy(&raw mut (*this).freed_code_space);
        DisjointAllocationPool::destroy(&raw mut (*this).free_code_space);
    }

    /// Call before use, after the {NativeModule} / {WasmImportWrapperCache} is set
    /// up completely.
    pub unsafe fn init(this: *mut Self, code_space: *mut VirtualMemory) {
        if VirtualMemory::is_reserved(code_space) {
            DisjointAllocationPool::merge(&raw mut (*this).free_code_space, *VirtualMemory::region(code_space));
            vector::<VirtualMemory, allocator<VirtualMemory>>::emplace_back_move_3(
                &raw mut (*this).owned_code_space,
                code_space,
            );
        }
        DelayedCounterUpdates::add_sample(
            (*this).counter_updates,
            rt::MemberFn::new(Counters::wasm_module_num_code_spaces as unsafe fn(*mut Counters) -> *mut Histogram),
            if VirtualMemory::is_reserved(code_space) { 1 } else { 0 },
        );
    }
}

pub const NEEDS_TO_SPLIT_RANGE_BY_RESERVATIONS: bool = false;

pub unsafe fn split_range_by_reservations_if_needed(
    ret: *mut SmallVector<AddressRegion, 1>,
    range: AddressRegion,
    owned_code_space: *const vector<VirtualMemory, allocator<VirtualMemory>>,
) {
    if !NEEDS_TO_SPLIT_RANGE_BY_RESERVATIONS {
        <SmallVector<AddressRegion, 1>>::construct_with_init::<{ INLINE_SIZE_1 }>(
            ret,
            initializer_list::of(&[range]),
            rt::zeroed!(allocator<AddressRegion>),
        );
        return;
    }
    <SmallVector<AddressRegion, 1>>::construct::<{ INLINE_SIZE_1 }>(ret);
    let _split_ranges = rt::guard(ret);
    let mut missing_begin = range.begin();
    let mut missing_end = range.end();
    let range_2 = reversed::<
        *const vector<VirtualMemory, allocator<VirtualMemory>>,
        reverse_iterator<__wrap_iter<*const VirtualMemory>>,
        vector<VirtualMemory, allocator<VirtualMemory>>,
    >(owned_code_space);
    let mut begin = range_2.begin();
    let end = range_2.end();
    'outer: while ne_wrap_iter::<*const VirtualMemory>(begin, end) {
        'next: {
            let vmem = begin.deref();
            let mut overlap_begin = missing_begin.max(VirtualMemory::address(vmem));
            let overlap_end = missing_end.min(VirtualMemory::end(vmem));
            if overlap_begin >= overlap_end {
                break 'next;
            }
            <SmallVector<AddressRegion, 1>>::emplace_back_3::<*mut usize, usize, usize>(
                ret,
                &raw mut overlap_begin,
                &mut overlap_end.wrapping_sub(overlap_begin),
            );
            // Opportunistically reduce the missing range. This might terminate the loop
            // early.
            if missing_begin == overlap_begin {
                missing_begin = overlap_end;
            }
            if missing_end == overlap_end {
                missing_end = overlap_begin;
            }
            if missing_begin >= missing_end {
                break 'outer;
            }
        }
        reverse_iterator::<__wrap_iter<*const VirtualMemory>>::inc_2(&raw mut begin);
    }
    core::mem::forget(_split_ranges);
}

pub unsafe fn num_wasm_functions_in_far_jump_table(num_declared_functions: u32) -> i32 {
    if NativeModule::NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES { num_declared_functions as i32 } else { 0 }
}

/// Returns an overapproximation of the code size overhead per new code space
/// created by the jump tables.
pub unsafe fn overhead_per_code_space(num_declared_functions: u32) -> usize {
    // Overhead for the jump table.
    let mut overhead = round_up(JumpTableAssembler::size_for_number_of_slots(num_declared_functions)) as usize;
    // Overhead for the far jump table.
    overhead = overhead.wrapping_add(round_up(JumpTableAssembler::size_for_number_of_far_jump_slots(
        BuiltinLookup::builtin_count(),
        num_wasm_functions_in_far_jump_table(num_declared_functions),
    )) as usize);
    overhead
}

/// Returns an estimate how much code space should be reserved, taking overhead
/// per code space into account (for jump tables). This can be smaller than the
/// passed-in {needed_size}, see comments in the code.
pub unsafe fn reservation_size_for_wasm_code(
    needed_size: usize,
    num_declared_functions: i32,
    total_reserved_so_far: usize,
) -> usize {
    if needed_size == 0 {
        return 0;
    }
    let overhead = overhead_per_code_space(num_declared_functions as u32);
    // Reserve the maximum of
    //   a) needed size + overhead (this is the minimum needed)
    //   b) 2 * overhead (to not waste too much space by overhead)
    //   c) 1/4 of current total reservation size (to grow exponentially)
    // For the minimum size we only take the overhead into account and not the
    // code space estimate, for two reasons:
    //  - The code space estimate is only an estimate; we might actually need less
    //    space later.
    //  - When called at module construction time we pass the estimate for all
    //    code in the module; this can still be split up into multiple spaces
    //    later.
    let minimum_size: usize = 2usize.wrapping_mul(overhead);
    let suggested_size =
        macros::round_up::<64>(needed_size).wrapping_add(overhead).max(minimum_size).max(total_reserved_so_far / 4);
    let max_code_space_size = (V8_FLAGS.wasm_max_code_space_size_mb.to_u32() as usize).wrapping_mul(MB as usize);
    if minimum_size > max_code_space_size {
        let oom_detail = FormattedString::<TupleI8ArrayUsizeFormattedStringPartI8Array_4>::shl(
            &FormattedString::<TupleI8ArrayI8Usize_6>::shl::<usize>(
                &FormattedString::<TupleI8ArrayUsize_24>::shl::<37>(
                    &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 31]>>>::shl::<usize>(
                        &FormattedString::<tuple_0>::shl_i8::<31>(
                            &FormattedString::<tuple_0>::new(),
                            rt::literal(b"required reservation minimum (\0"),
                        ),
                        minimum_size,
                    ),
                    rt::literal(b") is bigger than supported maximum (\0"),
                ),
                max_code_space_size,
            ),
            rt::literal(b")\0"),
        );
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"Exceeding maximum wasm code space size".as_ptr(),
            &OOMDetails {
                is_heap_oom: false,
                detail: array::<i8, 108>::data_mut(&mut FormattedString::<
                    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
                >::print_to_array(&raw const oom_detail)),
            },
        );
    }
    // Limit by the maximum code space size.
    max_code_space_size.min(suggested_size)
}

/// Same as above, but for wrapper code space which does not have jump tables.
pub unsafe fn reservation_size_for_wrappers(mut needed_size: usize, total_reserved_so_far: usize) -> usize {
    needed_size = macros::round_up::<64>(needed_size);
    // Reserve the maximum of
    //   a) needed size
    //   c) 1/4 of current total reservation size (to grow exponentially)
    let suggested_size = needed_size.max(total_reserved_so_far / 4);
    let max_code_space_size = (V8_FLAGS.wasm_max_code_space_size_mb.to_u32() as usize).wrapping_mul(MB as usize);
    if needed_size > max_code_space_size {
        let oom_detail = FormattedString::<TupleI8ArrayUsizeFormattedStringPartI8Array_4>::shl(
            &FormattedString::<TupleI8ArrayI8Usize_6>::shl::<usize>(
                &FormattedString::<TupleI8ArrayUsize_24>::shl::<37>(
                    &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 31]>>>::shl::<usize>(
                        &FormattedString::<tuple_0>::shl_i8::<31>(
                            &FormattedString::<tuple_0>::new(),
                            rt::literal(b"required reservation minimum (\0"),
                        ),
                        needed_size,
                    ),
                    rt::literal(b") is bigger than supported maximum (\0"),
                ),
                max_code_space_size,
            ),
            rt::literal(b")\0"),
        );
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"Exceeding maximum wasm code space size".as_ptr(),
            &OOMDetails {
                is_heap_oom: false,
                detail: array::<i8, 108>::data_mut(&mut FormattedString::<
                    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
                >::print_to_array(&raw const oom_detail)),
            },
        );
    }
    // Limit by the maximum code space size.
    max_code_space_size.min(suggested_size)
}

/// Sentinel value to be used for {allocate_for_code_in_region} for specifying no
/// restriction on the region to allocate in.
pub const UNRESTRICTED_REGION: AddressRegion = AddressRegion { address: NULL_ADDRESS, size: usize::MAX };

impl WasmCodeAllocator {
    /// Call on newly allocated code ranges, to write platform-specific headers.
    pub unsafe fn initialize_code_range(this: *mut Self, native_module: *mut NativeModule, region: AddressRegion) {}

    /// Allocate code space. Returns a valid buffer or fails with OOM (crash).
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    pub unsafe fn allocate_for_code(this: *mut Self, native_module: *mut NativeModule, size: usize) -> Vector<u8> {
        Self::allocate_for_code_in_region(this, native_module, size, UNRESTRICTED_REGION)
    }

    /// Same, but for wrappers (which are shared across NativeModules).
    pub unsafe fn allocate_for_wrapper(this: *mut Self, size: usize) -> Vector<u8> {
        Self::allocate_for_code_in_region(this, std::ptr::null_mut::<NativeModule>(), size, UNRESTRICTED_REGION)
    }

    /// Allocate code space within a specific region. Returns a valid buffer or
    /// fails with OOM (crash).
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    /// {native_module} may be {nullptr} when allocating wrapper code.
    pub unsafe fn allocate_for_code_in_region(
        this: *mut Self,
        native_module: *mut NativeModule,
        mut size: usize,
        region: AddressRegion,
    ) -> Vector<u8> {
        let code_manager = get_wasm_code_manager();
        size = macros::round_up::<64>(size);
        let mut code_space = DisjointAllocationPool::allocate_in_region(&raw mut (*this).free_code_space, size, region);
        if code_space.is_empty() {
            // Only allocations without a specific region are allowed to fail. Otherwise
            // the region must have been allocated big enough to hold all initial
            // allocations (jump tables etc).
            let _cmp = cmp_eq_impl_address_region(UNRESTRICTED_REGION, region);
            rt::check!(_cmp, v8_fatal, c"kUnrestrictedRegion == region");
            let mut total_reserved: usize = 0;
            for vmem in rt::each(
                vector::<VirtualMemory, allocator<VirtualMemory>>::begin_mut(&raw mut (*this).owned_code_space).__i,
                vector::<VirtualMemory, allocator<VirtualMemory>>::end_mut(&raw mut (*this).owned_code_space).__i,
            ) {
                total_reserved = total_reserved.wrapping_add(VirtualMemory::size(vmem));
            }
            let reserve_size: usize = if !native_module.is_null() {
                reservation_size_for_wasm_code(
                    size,
                    (*NativeModule::module(native_module)).num_declared_functions as i32,
                    total_reserved,
                )
            } else {
                reservation_size_for_wrappers(size, total_reserved)
            };
            if reserve_size < size {
                let oom_detail = FormattedString::<TupleI8ArrayUsizeFormattedStringPartI8Array_3>::shl(
                    &FormattedString::<TupleI8ArrayI8Usize_5>::shl::<usize>(
                        &FormattedString::<TupleI8ArrayUsize_23>::shl::<44>(
                            &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 26]>>>::shl::<usize>(
                                &FormattedString::<tuple_0>::shl_i8::<26>(
                                    &FormattedString::<tuple_0>::new(),
                                    rt::literal(b"cannot reserve space for \0"),
                                ),
                                size,
                            ),
                            rt::literal(b"bytes of code (maximum reservation size is \0"),
                        ),
                        reserve_size,
                    ),
                    rt::literal(b")\0"),
                );
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Grow wasm code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: array::<i8, 110>::data_mut(&mut FormattedString::<
                            TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2,
                        >::print_to_array(
                            &raw const oom_detail
                        )),
                    },
                );
            }
            rt::object!(VirtualMemory, new_mem = WasmCodeManager::try_allocate(code_manager, reserve_size));
            if !VirtualMemory::is_reserved(new_mem) {
                let oom_detail = FormattedString::<TupleI8ArrayUsizeFormattedStringPartI8Array_5>::shl(
                    &FormattedString::<TupleI8ArrayI8Usize_7>::shl::<usize>(
                        &FormattedString::<TupleI8ArrayUsize_25>::shl::<19>(
                            &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 34]>>>::shl::<usize>(
                                &FormattedString::<tuple_0>::shl_i8::<34>(
                                    &FormattedString::<tuple_0>::new(),
                                    rt::literal(b"cannot allocate more code space (\0"),
                                ),
                                reserve_size,
                            ),
                            rt::literal(b" bytes, currently \0"),
                        ),
                        total_reserved,
                    ),
                    rt::literal(b")\0"),
                );
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Grow wasm code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: array::<i8, 93>::data_mut(&mut FormattedString::<
                            TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4,
                        >::print_to_array(
                            &raw const oom_detail
                        )),
                    },
                );
            }
            let new_region = *VirtualMemory::region(new_mem);
            DisjointAllocationPool::merge(&raw mut (*this).free_code_space, new_region);
            vector::<VirtualMemory, allocator<VirtualMemory>>::emplace_back_move_3(
                &raw mut (*this).owned_code_space,
                new_mem,
            );
            Self::initialize_code_range(this, native_module, new_region);
            if !native_module.is_null() {
                WasmCodeManager::assign_range(code_manager, new_region, native_module);
                NativeModule::add_code_space_locked(native_module, new_region);
                DelayedCounterUpdates::add_sample(
                    (*this).counter_updates,
                    rt::MemberFn::new(
                        Counters::wasm_module_num_code_spaces as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    vector::<VirtualMemory, allocator<VirtualMemory>>::size(&raw const (*this).owned_code_space) as i32,
                );
            }
            code_space = DisjointAllocationPool::allocate(&raw mut (*this).free_code_space, size);
            check!(!code_space.is_empty(), c"!code_space.is_empty()");
        }
        let commit_page_size = allocation::commit_page_size();
        let commit_start = round_up_usize(code_space.begin(), commit_page_size as isize);
        let commit_end = round_up_usize(code_space.end(), commit_page_size as isize);
        // {commit_start} will be either code_space.start or the start of the next
        // page. {commit_end} will be the start of the page after the one in which
        // the allocation ends.
        // We start from an aligned start, and we know we allocated vmem in
        // page multiples.
        // We just need to commit what's not committed. The page in which we
        // start is already committed (or we start at the beginning of a page).
        // The end needs to be committed all through the end of the page.
        if commit_start < commit_end {
            {
                rt::object!(SmallVector<AddressRegion, 1>, range = split_range_by_reservations_if_needed(AddressRegion::with_address(commit_start, commit_end.wrapping_sub(commit_start)), &raw const (*this).owned_code_space));
                for split_range in rt::values(
                    <SmallVector<AddressRegion, 1>>::begin_mut(range),
                    <SmallVector<AddressRegion, 1>>::end_mut(range),
                ) {
                    WasmCodeManager::commit(code_manager, split_range);
                }
            }
            AtomicBaseTrue::<usize>::fetch_add(
                &raw mut (*this).committed_code_space.base,
                commit_end.wrapping_sub(commit_start),
                MEMORY_ORDER_SEQ_CST,
            );
            // Committed code cannot grow bigger than maximum code space size.
        }
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).generated_code_size.base,
            code_space.size(),
            MEMORY_ORDER_RELAXED,
        );
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(c"Code alloc for %p: 0x%lx,+%zu\n".as_ptr(), rt::va!(this, code_space.begin(), size));
        }
        Vector::with_data(code_space.begin() as *mut u8, code_space.size())
    }

    /// Free memory pages of all given code objects. Used for wasm code GC.
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    pub unsafe fn free_code(this: *mut Self, codes: ConstVector<*mut WasmCode>) {
        // Zap code area and collect freed code regions.
        rt::object!(freed_regions = DisjointAllocationPool::construct());
        let mut code_size: usize = 0;
        for code in rt::values(codes.begin(), codes.end()) {
            code_size = code_size.wrapping_add(WasmCode::instructions(code).size());
            DisjointAllocationPool::merge(
                freed_regions,
                AddressRegion::with_address(WasmCode::instruction_start(code), WasmCode::instructions(code).size()),
            );
            ThreadIsolation::unregister_wasm_allocation(
                WasmCode::instruction_start(code),
                WasmCode::instructions(code).size(),
            );
        }
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).freed_code_size.base, code_size, MEMORY_ORDER_SEQ_CST);
        // Merge {freed_regions} into {freed_code_space} and put all ranges of full
        // pages to decommit into {regions_to_decommit} (decommitting is expensive,
        // so try to merge regions before decommitting).
        rt::object!(regions_to_decommit = DisjointAllocationPool::construct());
        let commit_page_size = allocation::commit_page_size();
        let range = DisjointAllocationPool::regions(freed_regions);
        let mut begin = SetAddressRegion::begin(range);
        let end = SetAddressRegion::end(range);
        while ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(begin, end) {
            'next: {
                let region =
                    *__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::deref::<
                        AddressRegion,
                    >(&raw const begin);
                let merged_region = DisjointAllocationPool::merge(&raw mut (*this).freed_code_space, region);
                let discard_start = round_up_usize(merged_region.begin(), commit_page_size as isize)
                    .max(round_down_usize(region.begin(), commit_page_size as isize));
                let discard_end = round_down_usize(merged_region.end(), commit_page_size as isize)
                    .min(round_up_usize(region.end(), commit_page_size as isize));
                if discard_start >= discard_end {
                    break 'next;
                }
                DisjointAllocationPool::merge(
                    regions_to_decommit,
                    AddressRegion::with_address(discard_start, discard_end.wrapping_sub(discard_start)),
                );
            }
            __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::inc(&raw mut begin);
        }
        let code_manager = get_wasm_code_manager();
        let range_2 = DisjointAllocationPool::regions(regions_to_decommit);
        let mut begin_2 = SetAddressRegion::begin(range_2);
        let end_2 = SetAddressRegion::end(range_2);
        while ne_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(begin_2, end_2) {
            let region = *__tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::deref::<
                AddressRegion,
            >(&raw const begin_2);
            AtomicBaseTrue::<usize>::fetch_sub(
                &raw mut (*this).committed_code_space.base,
                region.size(),
                MEMORY_ORDER_SEQ_CST,
            );
            {
                rt::object!(SmallVector<AddressRegion, 1>, range_3 = split_range_by_reservations_if_needed(region, &raw const (*this).owned_code_space));
                for split_range in rt::values(
                    <SmallVector<AddressRegion, 1>>::begin_mut(range_3),
                    <SmallVector<AddressRegion, 1>>::end_mut(range_3),
                ) {
                    WasmCodeManager::decommit(code_manager, split_range);
                }
            }
            __tree_const_iterator::<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>::inc(
                &raw mut begin_2,
            );
        }
    }

    /// Retrieve the number of separately reserved code spaces.
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    pub unsafe fn get_num_code_spaces(this: *const Self) -> usize {
        vector::<VirtualMemory, allocator<VirtualMemory>>::size(&raw const (*this).owned_code_space)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFileWriter {
    pub base: DisassemblyCollector,
    pub out: *mut ostream,
    pub offsets_map: *mut MapU32U32,
    pub current_line: u32,
}

impl CoverageFileWriter {
    #[inline]
    pub unsafe fn new(out: *mut ostream, bytecode_disasm_offsets: *mut MapU32U32) -> Self {
        let mut this =
            Self { base: DisassemblyCollector::new(), out, offsets_map: bytecode_disasm_offsets, current_line: 0 };
        this.base.vptr = rt::table!(COVERAGE_FILE_WRITER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn reserve_line_count(this: *mut Self, count: usize) {}

    #[inline]
    pub unsafe fn add_line(this: *mut Self, src: *const i8, length: usize, mut bytecode_offset: u32) {
        MapU32U32::emplace::<*mut u32, *mut u32, TreeNodeU32U32, *mut u32, u32, ()>(
            (*this).offsets_map,
            &raw mut bytecode_offset,
            &mut {
                let v = (*this).current_line;
                (*this).current_line = v.wrapping_add(1);
                v
            },
        );
        ostream::write((*this).out, src, length as isize);
        ostream::shl((*this).out, Some(endl));
    }

    #[inline]
    pub unsafe fn get_line_count(this: *const Self) -> u32 { (*this).current_line }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFileWriterVtable {
    pub reserve_line_count: unsafe fn(*mut CoverageFileWriter, usize),
    pub add_line: unsafe fn(*mut CoverageFileWriter, *const i8, usize, u32),
}

pub static COVERAGE_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<CoverageFileWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CoverageFileWriterVtable {
            reserve_line_count: CoverageFileWriter::reserve_line_count,
            add_line: CoverageFileWriter::add_line,
        },
    },));

impl NativeModule {
    /// Returns the number of lines generated in the disassembly of the whole
    /// module.
    /// {bytecode_disasm_offsets} maps the bytecode offset of a Wasm instruction
    /// into the corresponding line in the disassembler text output.
    pub unsafe fn disassemble_for_lcov(
        this: *mut Self,
        out: *mut ostream,
        function_body_offsets: *mut vector<i32, allocator<i32>>,
        bytecode_disasm_offsets: *mut MapU32U32,
    ) -> u32 {
        let mut coverage_file_writer = CoverageFileWriter::new(out, bytecode_disasm_offsets);
        disassemble(
            Self::wire_bytes(this),
            &raw mut coverage_file_writer as *mut DisassemblyCollector,
            function_body_offsets,
        );
        CoverageFileWriter::get_line_count(&raw const coverage_file_writer)
    }

    /// Private constructor, called via {WasmCodeManager::new_native_module()}.
    pub unsafe fn construct(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        code_space: *mut VirtualMemory,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        shared_this: *mut shared_ptr<Self>,
    ) {
        let _module = rt::guard(&raw mut module);
        OperationsBarrier::try_lock(
            &raw mut (*this).engine_scope,
            rt::scoped(WasmEngine::get_barrier_for_background_compile(get_wasm_engine())).0.arrow(),
        );
        (*this).enabled_features = enabled_features;
        CompileTimeImports::construct_move(&raw mut (*this).compile_imports, compile_imports);
        (*this).module = shared_ptr::<WasmModule, *const WasmModule>::new_move(&raw mut module);
        (*this).wire_bytes = <shared_ptr<UniqueArray<u8, *const u8>>>::new();
        (*this).main_jump_table = std::ptr::null_mut::<WasmCode>();
        (*this).main_far_jump_table = std::ptr::null_mut::<WasmCode>();
        (*this).lazy_compile_table = std::ptr::null_mut::<WasmCode>();
        (*this).compilation_state = unique_ptr::<CompilationState, default_delete<CompilationState>>::new();
        (*this).tiering_budgets = UniquePtrArrayU32::new();
        RecursiveMutex::construct(&raw mut (*this).allocation_mutex);
        MapWasmCodeUniquePtr::construct(&raw mut (*this).owned_code);
        (*this).new_owned_code = VectorWasmCode::new();
        (*this).code_table = UniquePtrArray_2::<[*mut WasmCode; 0], *mut *mut WasmCode>::new();
        (*this).code_pointer_handles = UniquePtrArray_2::<[WasmCodePointer; 0], *mut WasmCodePointer>::new();
        (*this).code_pointer_handles_size = 0;
        (*this).code_space_data = vector::<CodeSpaceData, allocator<CodeSpaceData>>::new();
        (*this).debug_info = unique_ptr::<DebugInfo, default_delete<DebugInfo>>::new();
        (*this).source_map = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::new();
        (*this).names_provider = unique_ptr::<NamesProvider, default_delete<NamesProvider>>::new();
        WasmCodeAllocator::construct(&raw mut (*this).code_allocator, &raw mut (*this).counter_updates);
        (*this).debug_state = DebugState::NotDebugging;
        (*this).lazy_compile_frozen = false;
        (*this).liftoff_bailout_count = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).should_pgo_data_be_written = AtomicBool::from_d(true);
        (*this).log_code = AtomicBool::from_d(false);
        let n = (*(*this).module.arrow()).num_imported_functions as usize;
        let p = rt::operator_new_array(rt::array_size::<FastApiData>(n, 0)) as *mut FastApiData;
        rt::construct_array(p, n, |e_3| *e_3 = FastApiData::new());
        (*this).fast_api_data = shared_ptr::<[FastApiData; 0], *mut FastApiData>::with_p::<
            unique_ptr<FastApiData, default_delete<FastApiData>>,
            FastApiData,
            SharedPtrSharedPtrDefaultDeleteArray,
        >(p);
        (*this).coverage_data = <shared_ptr<WasmModuleCoverageData>>::new();
        DelayedCounterUpdates::construct(&raw mut (*this).counter_updates);
        Mutex::construct(&raw mut (*this).stack_wrapper_mutex);
        (*this).stack_entry_wrappers = UnorderedSetWasmWrapperHandle::new();
        // We receive a pointer to an empty {std::shared_ptr}, and install ourselve
        // there.
        <shared_ptr<Self>>::reset_with_p(shared_this, this);
        unique_ptr::<CompilationState, default_delete<CompilationState>>::assign_move_unique_ptr_4::<CompilationState>(
            &raw mut (*this).compilation_state,
            &mut rt::scoped(CompilationState::make(shared_this, detected_features)).0,
        );
        CompilationState::init_compile_job((*this).compilation_state.arrow());
        if (*(*this).module.arrow()).num_declared_functions > 0 {
            UniquePtrArray_2::<[*mut WasmCode; 0], *mut *mut WasmCode>::assign_move(
                &raw mut (*this).code_table,
                &mut rt::scoped(make_unique_with_n::<*mut WasmCode>(
                    (*(*this).module.arrow()).num_declared_functions as usize,
                ))
                .0,
            );
            Self::initialize_code_pointer_table_handles(this, (*(*this).module.arrow()).num_declared_functions);
            UniquePtrArrayU32::assign_move(
                &raw mut (*this).tiering_budgets,
                &mut rt::scoped(make_unique_with_n_2::<atomic<u32, AtomicBaseTrue<u32>>>(
                    (*(*this).module.arrow()).num_declared_functions as usize,
                ))
                .0,
            );
            // The tiering budget is accessed directly from generated code.
            fill_n::<*mut atomic<u32, AtomicBaseTrue<u32>>, u32, FlagValue<i32>>(
                (*this).tiering_budgets.get(),
                (*(*this).module.arrow()).num_declared_functions,
                &raw const (*V8_FLAGS.p()).wasm_tiering_budget,
            );
        }
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        // Even though there cannot be another thread using this object (since we
        // are just constructing it), we need to hold the mutex to fulfill the
        // precondition of {WasmCodeAllocator::Init}, which calls
        // {NativeModule::add_code_space_locked}.
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        let initial_region = *VirtualMemory::region(code_space);
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), code_space);
            WasmCodeAllocator::init(&raw mut (*this).code_allocator, t.live());
        }
        let has_code_space = initial_region.size() > 0;
        if has_code_space {
            WasmCodeAllocator::initialize_code_range(&raw mut (*this).code_allocator, this, initial_region);
            Self::add_code_space_locked(this, initial_region);
        }
        if V8_FLAGS.wasm_code_coverage.to_bool() && (*this).module.to_bool() {
            <shared_ptr<WasmModuleCoverageData>>::assign_move(
                &raw mut (*this).coverage_data,
                &mut rt::scoped(make_shared::<u32, WasmModuleCoverageData, *const u32>(
                    (*(*this).module.arrow()).num_declared_functions,
                ))
                .0,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn try_load_source_map(this: *mut Self, isolate: *mut Isolate) {
        let load_wasm_source_map = Isolate::wasm_load_source_map_callback(isolate);
        if load_wasm_source_map.is_none() {
            return;
        }
        if !Self::get_wasm_source_map(this).is_null() {
            return;
        }
        let symbol = array::<WasmDebugSymbols, 3>::index(
            &raw const (*(*this).module.arrow()).debug_symbols,
            WasmDebugSymbolsType::SourceMap as usize,
        );
        if !matches!((*symbol).type_, WasmDebugSymbolsType::SourceMap) {
            return;
        }
        if (*symbol).external_url.is_empty() {
            return;
        }
        let wire_bytes = ModuleWireBytes::new(Self::wire_bytes(this));
        let external_url = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, (*symbol).external_url);
        rt::scoped!(
            string,
            external_url_string =
                string::with_s_and_n(external_url.data(), external_url.size(), rt::zeroed!(allocator<i8>))
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        let source_map_str: Local<String> =
            rt::known(load_wasm_source_map)(v8_isolate, string::c_str(&raw const external_url_string));
        if source_map_str.base.base.is_empty() {
            return;
        }
        Self::set_wasm_source_map_if_unset(this, make_unique_wasm_module_source_map(v8_isolate, source_map_str));
    }

    /// Log all owned code in the given isolate, using the given script as the
    /// containing script. Use this after transferring the module to a new isolate
    /// or when enabling a component that needs all code to be logged (profiler).
    pub unsafe fn log_wasm_codes(this: *mut Self, isolate: *mut Isolate, script: DirectHandle<Script>) {
        if !WasmCode::should_be_logged(isolate) {
            return;
        }
        Self::try_load_source_map(this, isolate);
        let url_obj = Script::name(script.arrow().arrow().arrow());
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, source_url = if is_string(url_obj) { crate::src::objects::string::String::to_c_string(cast::<TaggedObject, Tagged<crate::src::objects::string::String>, crate::src::objects::string::String, Object>(url_obj).arrow(), std::ptr::null_mut::<usize>()) } else {
            let p = rt::operator_new_array(size_of::<[i8; 1]>()) as *mut i8;
            *p = 0;
            UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(p)
        });
        // Log all owned code, not just the current entries in the code table. This
        // will also include import wrappers.
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        {
            rt::object!(vector<*mut WasmCode, allocator<*mut WasmCode>>, range = Self::snapshot_all_owned_code(this));
            for code in rt::each(
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::begin_mut(range).__i,
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(range).__i,
            ) {
                WasmCode::log_code(*code, isolate, source_url.get(), Script::id(script.arrow().arrow().arrow()));
            }
        }
    }

    /// Apply relocations to newly copied code in {dst_code_bytes}.
    /// {reserved_code} is the pre-allocated memory for the {WasmCode} object,
    /// needed for self-referential WASM_CODE_POINTER relocations. Does not require
    /// {allocation_mutex}.
    pub unsafe fn apply_relocations(
        this: *const Self,
        jit_allocation: *mut WritableJitAllocation,
        dst_code_bytes: Vector<u8>,
        reloc_info: ConstVector<u8>,
        desc: *const CodeDesc,
        jump_tables: *const JumpTablesRef,
        reserved_code: *mut WasmCode,
    ) {
        let delta: isize = rt::ptr_diff(dst_code_bytes.begin(), (*desc).buffer);
        let mode_mask = *APPLY_MASK.p()
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CALL)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_STUB_CALL)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CODE_POINTER);
        let code_start = dst_code_bytes.begin() as usize;
        let constant_pool_start = code_start.wrapping_add((*desc).constant_pool_offset as usize);
        {
            rt::local!(
                it = WritableRelocIterator::construct_with_instructions(
                    jit_allocation,
                    dst_code_bytes,
                    reloc_info,
                    constant_pool_start,
                    mode_mask
                )
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                let mode = RelocInfo::rmode(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                ) as *const RelocInfo);
                if RelocInfo::is_wasm_call(mode) {
                    let call_tag = RelocInfo::wasm_call_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    ) as *const RelocInfo);
                    let target = Self::get_near_call_target_for_function(this, call_tag, jump_tables);
                    WritableRelocInfo::set_wasm_call_address(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        target,
                    );
                } else if RelocInfo::is_wasm_stub_call(mode) {
                    let stub_call_tag = RelocInfo::wasm_call_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    ) as *const RelocInfo);
                    let builtin = stub_call_tag as Builtin;
                    let entry = Self::get_jump_table_entry_for_builtin(this, builtin, jump_tables);
                    WritableRelocInfo::set_wasm_stub_call_address(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        entry,
                    );
                } else if RelocInfo::is_wasm_code_pointer_table_entry(mode) {
                    let function_index = RelocInfo::wasm_code_pointer_table_entry(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *const RelocInfo,
                    )
                    .value();
                    let target = Self::get_code_pointer_handle(this, function_index as i32);
                    WritableRelocInfo::set_wasm_code_pointer_table_entry(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        target,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::is_wasm_code_pointer(mode) {
                    WritableRelocInfo::set_wasm_code_pointer(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        reserved_code as usize,
                    );
                } else {
                    WritableRelocInfo::apply(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        delta,
                    );
                }
                RelocIteratorBase::<WritableRelocInfo>::next(it as *mut RelocIteratorBase<WritableRelocInfo>);
            }
        }
    }

    /// Adds anonymous code for testing purposes. Requires an active
    /// {WasmCodeRefScope} and a successful {result} without assumptions.
    pub unsafe fn add_code_for_testing(
        this: *mut Self,
        result: *const WasmCompilationResult,
        signature_hash: usize,
    ) -> *mut WasmCode {
        let desc = &raw const (*result).code_desc;
        let reloc_info = ConstVector::<u8>::with_data(
            (*desc).buffer.offset((*desc).buffer_size as isize).offset(((*desc).reloc_size as isize).wrapping_neg()),
            (*desc).reloc_size as usize,
        );
        let safepoint_table_offset: i32 =
            if (*desc).safepoint_table_size == 0 { 0 } else { (*desc).safepoint_table_offset };
        let handler_table_offset = (*desc).handler_table_offset;
        let constant_pool_offset = (*desc).constant_pool_offset;
        let code_comments_offset = (*desc).code_comments_offset;
        let jump_table_info_offset = (*desc).jump_table_info_offset;
        let instr_size = (*desc).instr_size;
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        let dst_code_bytes =
            WasmCodeAllocator::allocate_for_code(&raw mut (*this).code_allocator, this, (*desc).instr_size as usize);
        // Reserve memory for WasmCode. We need the pointer for the reloc info.
        let reserved_code = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        let jump_tables = Self::find_jump_tables_for_region_locked(this, address_region_of(dst_code_bytes));
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::register_jit_allocation(
                    dst_code_bytes.begin() as usize,
                    dst_code_bytes.size(),
                    JitAllocationType::WasmCode,
                    true
                )
            );
            WritableJitAllocation::copy_code(jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            Self::apply_relocations(
                this,
                jit_allocation,
                dst_code_bytes,
                reloc_info,
                desc,
                &raw const jump_tables,
                reserved_code,
            );
        }
        // Flush the i-cache after relocation.
        flush_instruction_cache_void(dst_code_bytes.begin() as *mut rt::c_void, dst_code_bytes.size());
        WasmCode::construct(
            reserved_code,
            this,
            ANONYMOUS_FUNC_INDEX,
            dst_code_bytes,
            (*result).frame_slot_count as i32,
            (*result).ool_spill_count as i32,
            (*result).tagged_parameter_slots,
            safepoint_table_offset,
            handler_table_offset,
            constant_pool_offset,
            code_comments_offset,
            jump_table_info_offset,
            instr_size,
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).trapping_instructions_data)),
            reloc_info,
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).source_positions)),
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).inlining_positions)),
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).deopt_data)),
            get_code_kind(result),
            (*result).result_tier,
            (*result).for_debugging,
            signature_hash,
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).effect_handlers)),
            (*result).frame_has_feedback_slot,
        );
        rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_code = unique_ptr::<WasmCode, default_delete<WasmCode>>::with_p(reserved_code));
        WasmCode::maybe_print(unique_code.arrow());
        WasmCode::validate(unique_code.arrow());
        // Test code is anonymous and does not participate in assumption tracking.
        Self::publish_code_locked(
            this,
            unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut unique_code),
            *NO_ASSUMPTIONS.p(),
            false,
        )
    }

    /// Allocates and initializes the {lazy_compile_table} and initializes the
    /// first jump table with jumps to the {lazy_compile_table}.
    pub unsafe fn initialize_jump_table_for_lazy_compilation(this: *mut Self, num_wasm_functions: u32) {
        if num_wasm_functions == 0 {
            return;
        }
        (*this).lazy_compile_table = Self::create_empty_jump_table_locked(
            this,
            JumpTableAssembler::size_for_number_of_lazy_functions(num_wasm_functions) as i32,
            JumpTableType::LazyCompileTable,
        );
        let _cmp = cmp_eq_impl_i32_usize(
            1,
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::size(&raw const (*this).code_space_data),
        );
        rt::check!(_cmp, v8_fatal, c"1 == code_space_data_.size()");
        let code_space_data =
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::index_mut(&raw mut (*this).code_space_data, 0)
                as *const CodeSpaceData;
        let compile_lazy_address = WasmCode::instruction_start((*code_space_data).far_jump_table).wrapping_add(
            JumpTableAssembler::far_jump_slot_index_to_offset(BuiltinLookup::jumptable_index_for_builtin(
                builtin::WasmCompileLazy,
            ) as u32) as usize,
        );
        JumpTableAssembler::generate_lazy_compile_table(
            WasmCode::instruction_start((*this).lazy_compile_table),
            num_wasm_functions,
            (*(*this).module.arrow()).num_imported_functions,
            compile_lazy_address,
        );
        JumpTableAssembler::initialize_jumps_to_lazy_compile_table(
            WasmCode::instruction_start((*code_space_data).jump_table),
            num_wasm_functions,
            WasmCode::instruction_start((*this).lazy_compile_table),
        );
        let code_pointer_table = get_process_wide_wasm_code_pointer_table();
        rt::scoped!(
            RwxMemoryWriteScope,
            write_scope = RwxMemoryWriteScope::new(c"Initialize WasmCodePointerTable".as_ptr())
        );
        let type_canonicalizer = get_type_canonicalizer();
        for i in 0..num_wasm_functions {
            let signature_hash = WasmModule::signature_hash(
                (*this).module.arrow(),
                type_canonicalizer,
                (*(*this).module.arrow()).num_imported_functions.wrapping_add(i),
            );
            WasmCodePointerTable::set_entrypoint_with_write_scope(
                code_pointer_table,
                *(*this).code_pointer_handles.index(i as usize),
                WasmCode::instruction_start((*code_space_data).jump_table)
                    .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(i) as usize),
                signature_hash,
                &raw mut write_scope,
            );
        }
    }

    /// Use {use_lazy_stub_locked} to setup lazy compilation per function. It will use
    /// the existing {WasmCode::WasmCompileLazy} runtime stub and populate the
    /// jump table with trampolines accordingly.
    pub unsafe fn use_lazy_stub_locked(this: *mut Self, func_index: u32) {
        // Avoid opening a new write scope per function. The caller should hold the
        // scope instead.

        // Add jump table entry for jump to the lazy compile stub.
        let slot_index = declared_function_index(Self::module(this), func_index as i32) as u32;
        let jump_table_target = WasmCode::instruction_start((*this).main_jump_table)
            .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_index) as usize);
        let lazy_compile_target = WasmCode::instruction_start((*this).lazy_compile_table)
            .wrapping_add(JumpTableAssembler::lazy_compile_slot_index_to_offset(slot_index) as usize);
        let signature_hash = WasmModule::signature_hash((*this).module.arrow(), get_type_canonicalizer(), func_index);
        Self::patch_jump_tables_locked(this, slot_index, lazy_compile_target, jump_table_target, signature_hash);
    }

    pub unsafe fn free_code_pointer_table_handles(this: *mut Self) {
        let code_pointer_table = get_process_wide_wasm_code_pointer_table();
        let mut i: u32 = 0;
        while (i as usize) < (*this).code_pointer_handles_size {
            WasmCodePointerTable::free_entry(code_pointer_table, *(*this).code_pointer_handles.index(i as usize));
            i = i.wrapping_add(1);
        }
        UniquePtrArray_2::<[WasmCodePointer; 0], *mut WasmCodePointer>::reset(&raw mut (*this).code_pointer_handles);
        (*this).code_pointer_handles_size = 0;
    }

    /// Initialize/Free the code pointer table handles for declared functions.
    pub unsafe fn initialize_code_pointer_table_handles(this: *mut Self, num_wasm_functions: u32) {
        if (*this).code_pointer_handles_size != 0 {
            // During testing, we might already have code pointer handles allocated.
            Self::free_code_pointer_table_handles(this);
        }
        UniquePtrArray_2::<[WasmCodePointer; 0], *mut WasmCodePointer>::assign_move(
            &raw mut (*this).code_pointer_handles,
            &mut rt::scoped(make_unique_with_n_2::<WasmCodePointer>(num_wasm_functions as usize)).0,
        );
        (*this).code_pointer_handles_size = num_wasm_functions as usize;
        let code_pointer_table = get_process_wide_wasm_code_pointer_table();
        for i in 0..num_wasm_functions {
            *(*this).code_pointer_handles.index(i as usize) =
                WasmCodePointerTable::allocate_uninitialized_entry(code_pointer_table);
        }
    }

    pub unsafe fn add_code_with_code_space(
        this: *mut Self,
        index: i32,
        desc: *const CodeDesc,
        stack_slots: i32,
        ool_spill_count: i32,
        tagged_parameter_slots: u32,
        trapping_instructions_data: ConstVector<u8>,
        source_position_table: ConstVector<u8>,
        inlining_positions: ConstVector<u8>,
        deopt_data: ConstVector<u8>,
        kind: WasmCodeKind,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        effect_handlers: ConstVector<u8>,
        frame_has_feedback_slot: bool,
        dst_code_bytes: Vector<u8>,
        jump_tables: *const JumpTablesRef,
    ) -> unique_ptr<WasmCode, default_delete<WasmCode>> {
        let mut reloc_info = ConstVector::<u8>::with_data(
            (*desc).buffer.offset((*desc).buffer_size as isize).offset(((*desc).reloc_size as isize).wrapping_neg()),
            (*desc).reloc_size as usize,
        );
        // TODO(jgruber,v8:8758): Remove this translation. It exists only because
        // CodeDesc contains real offsets but WasmCode expects an offset of 0 to mean
        // 'empty'.
        let safepoint_table_offset: i32 =
            if (*desc).safepoint_table_size == 0 { 0 } else { (*desc).safepoint_table_offset };
        let handler_table_offset = (*desc).handler_table_offset;
        let constant_pool_offset = (*desc).constant_pool_offset;
        let code_comments_offset = (*desc).code_comments_offset;
        let jump_table_info_offset = (*desc).jump_table_info_offset;
        let instr_size = (*desc).instr_size;
        // Reserve memory for WasmCode. We need the pointer for the reloc info.
        let reserved_code = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::lookup_jit_allocation(
                    dst_code_bytes.begin() as usize,
                    dst_code_bytes.size(),
                    JitAllocationType::WasmCode,
                    true
                )
            );
            WritableJitAllocation::copy_code(jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            Self::apply_relocations(this, jit_allocation, dst_code_bytes, reloc_info, desc, jump_tables, reserved_code);
        }
        // Flush the i-cache after relocation.
        flush_instruction_cache_void(dst_code_bytes.begin() as *mut rt::c_void, dst_code_bytes.size());
        // Liftoff code will not be relocated or serialized, thus do not store any
        // relocation information.
        if matches!(tier, ExecutionTier::Liftoff) {
            reloc_info = ConstVector::<u8>::new();
        }
        let signature_hash = WasmModule::signature_hash((*this).module.arrow(), get_type_canonicalizer(), index as u32);
        WasmCode::construct(
            reserved_code,
            this,
            index,
            dst_code_bytes,
            stack_slots,
            ool_spill_count,
            tagged_parameter_slots,
            safepoint_table_offset,
            handler_table_offset,
            constant_pool_offset,
            code_comments_offset,
            jump_table_info_offset,
            instr_size,
            trapping_instructions_data,
            reloc_info,
            source_position_table,
            inlining_positions,
            deopt_data,
            kind,
            tier,
            for_debugging,
            signature_hash,
            effect_handlers,
            frame_has_feedback_slot,
        );
        let mut unique_code = unique_ptr::<WasmCode, default_delete<WasmCode>>::with_p(reserved_code);
        let _unique_code = rt::guard(&raw mut unique_code);
        WasmCode::maybe_print(unique_code.arrow());
        WasmCode::validate(unique_code.arrow());
        core::mem::forget(_unique_code);
        unique_code
    }

    /// {publish_code} makes the code available to the system by entering it into
    /// the code table and patching the jump table. It returns a raw pointer to the
    /// {WasmCode} object in the argument. Ownership is transferred to the
    /// {NativeModule}. Returns {nullptr} if the {AssumptionsJournal} in the
    /// argument is non-nullptr and contains invalid assumptions.
    pub unsafe fn publish_code(this: *mut Self, mut unpublished_code: UnpublishedWasmCode) -> *mut WasmCode {
        let _unpublished_code = rt::guard(&raw mut unpublished_code);
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        Self::publish_code_locked(
            this,
            unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut unpublished_code.code),
            unpublished_code.assumptions.get(),
            unpublished_code.for_deopt,
        )
    }

    pub unsafe fn publish_code_vector(
        ret: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
        this: *mut Self,
        unpublished_codes: Vector<UnpublishedWasmCode>,
    ) {
        *ret = vector::<*mut WasmCode, allocator<*mut WasmCode>>::new();
        let _published_code = rt::guard(ret);
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::reserve(ret, unpublished_codes.size());
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        // The published code is put into the top-most surrounding {WasmCodeRefScope}.
        for unpublished_code in rt::each(unpublished_codes.begin(), unpublished_codes.end()) {
            let code = Self::publish_code_locked(
                this,
                unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut (*unpublished_code).code),
                (*unpublished_code).assumptions.get(),
                (*unpublished_code).for_deopt,
            );
            if code.is_null() {
                // There were invalid assumptions in the code.
                continue;
            }
            vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(ret, code);
        }
        core::mem::forget(_published_code);
    }

    /// Clears outdated code as necessary when a new instantiation's imports
    /// conflict with previously seen well-known imports.
    pub unsafe fn update_well_known_imports(this: *mut Self, entries: Vector<WellKnownImport>) {
        // The {~WasmCodeRefScope} destructor must run after releasing the {lock},
        // to avoid lock order inversion.
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        let result = WellKnownImportsList::update(
            &raw mut (*((*this).module.arrow() as *mut WasmModule)).type_feedback.well_known_imports,
            entries,
        );
        if eq::<UpdateResultTag>(result, WellKnownImportsList::FOUND_INCOMPATIBILITY) {
            Self::remove_compiled_code(this, RemoveFilter::RemoveTurbofanCode);
        }
    }
}

pub unsafe fn get_code_kind(result: *const WasmCompilationResult) -> WasmCodeKind {
    match (*result).kind {
        WasmCompilationResultKind::WasmToJsWrapper => WasmCodeKind::WasmToJsWrapper,
        WasmCompilationResultKind::Function => WasmCodeKind::WasmFunction,
        WasmCompilationResultKind::StackEntryWrapper => WasmCodeKind::WasmStackEntryWrapper,
    }
}

impl NativeModule {
    /// Hold the {allocation_mutex} when calling {publish_code_locked}.
    /// This takes the code by value because ownership will be transferred to the
    /// {NativeModule}. The {AssumptionsJournal} (if provided) will be checked
    /// before publishing the code, but should only be deallocated by the caller
    /// after releasing the lock, to keep the critical section small.
    pub unsafe fn publish_code_locked(
        this: *mut Self,
        mut owned_code: unique_ptr<WasmCode, default_delete<WasmCode>>,
        assumptions: *mut AssumptionsJournal,
        for_deopt: bool,
    ) -> *mut WasmCode {
        let _owned_code = rt::guard(&raw mut owned_code);
        if !assumptions.is_null() {
            // We should not allocate an empty set to avoid unnecessary overhead.
            // Only Turbofan makes assumptions.
            // Assumptions are not used for imports.
            let current = &raw mut (*((*this).module.arrow() as *mut WasmModule)).type_feedback.well_known_imports;
            let range = AssumptionsJournal::import_statuses(assumptions);
            let mut begin = VectorU32PairWellKnownImport::begin(range);
            let end = VectorU32PairWellKnownImport::end(range);
            while !eq_wrap_iter_wrap_iter::<pair<u32, WellKnownImport>>(begin, end) {
                let pair { first: import_index, second: status } = *begin.deref();
                if (*current).get(import_index as i32) != status {
                    CompilationState::allow_another_top_tier_job(
                        (*this).compilation_state.arrow(),
                        WasmCode::index(owned_code.arrow()) as u32,
                    );
                    return std::ptr::null_mut::<WasmCode>();
                }
                __wrap_iter::<*const pair<u32, WellKnownImport>>::inc(&raw mut begin);
            }
        }
        let code = owned_code.get();
        // Establish a release-acquire relationship with find_wasmfx_handler_stack.
        // Although hardware synchronization is guaranteed transitively via the
        // instruction cache flushing barriers (or x64 TSO) when publishing JIT code,
        // C++ compilers and TSan do not understand this JIT-to-C++ data flow and
        // report a false positive data race.
        VectorWasmCode::emplace_back_10::<*mut unique_ptr<WasmCode, default_delete<WasmCode>>>(
            &raw mut (*this).new_owned_code,
            &raw mut owned_code,
        );
        // Add the code to the surrounding code ref scope, so the returned pointer is
        // guaranteed to stay valid.
        WasmCodeRefScope::add_ref(code);
        if WasmCode::index(code) < (*(*this).module.arrow()).num_imported_functions as i32 {
            return code;
        }
        WasmCode::register_trap_handler_data(code);
        // Assume an order of execution tiers that represents the quality of their
        // generated code.
        const {
            assert!(
                (ExecutionTier::None as i8) < ExecutionTier::Liftoff as i8
                    && (ExecutionTier::Liftoff as i8) < ExecutionTier::Turbofan as i8,
                "Assume an order on execution tiers"
            )
        };
        let slot_idx = declared_function_index(Self::module(this), WasmCode::index(code)) as u32;
        let prior_code = *(*this).code_table.index(slot_idx as usize);
        // If we are tiered down, install all debugging code (except for stepping
        // code, which is only used for a single frame and never installed in the
        // code table of jump table). Otherwise, install code if it was compiled
        // with a higher tier.
        const {
            assert!(
                ForDebugging::ForDebugging as i32 > ForDebugging::NotForDebugging as i32
                    && ForDebugging::WithBreakpoints as i32 > ForDebugging::ForDebugging as i32,
                "for_debugging is ordered"
            )
        };
        if Self::should_update_code_table(this, code, prior_code, for_deopt) {
            *(*this).code_table.index(slot_idx as usize) = code;
            if !prior_code.is_null() {
                // Code in the code table is always live, so `add_ref` can be used instead
                // of `add_ref_if_not_dying`.
                WasmCodeRefScope::add_ref(prior_code);
                // The code is added to the current {WasmCodeRefScope}, hence the ref
                // count cannot drop to zero here.
                WasmCode::dec_ref_on_live_code(prior_code);
            }
            Self::patch_jump_tables_locked(
                this,
                slot_idx,
                WasmCode::instruction_start(code),
                WasmCode::instruction_start(code),
                WasmCode::signature_hash(code),
            );
        } else {
            // The code tables does not hold a reference to the code, hence decrement
            // the initial ref count of 1. The code was added to the
            // {WasmCodeRefScope} though, so it cannot die here.
            WasmCode::dec_ref_on_live_code(code);
        }
        code
    }

    pub unsafe fn should_update_code_table(
        this: *const Self,
        new_code: *mut WasmCode,
        prior_code: *mut WasmCode,
        for_deopt: bool,
    ) -> bool {
        if matches!(WasmCode::for_debugging(new_code), ForDebugging::ForStepping) {
            // Never install stepping code.
            return false;
        }
        if matches!((*this).debug_state, DebugState::Debugging) {
            if matches!(WasmCode::for_debugging(new_code), ForDebugging::NotForDebugging) {
                // In debug state, only install debug code.
                return false;
            }
            if !prior_code.is_null()
                && WasmCode::for_debugging(prior_code) as i32 > WasmCode::for_debugging(new_code) as i32
            {
                // In debug state, install breakpoints over normal debug code.
                return false;
            }
        }
        // In kNoDebugging:
        // Install if the tier is higher than before or we replace debugging code with
        // non-debugging code. Also allow installing a lower tier if we are
        // deopting.
        if !prior_code.is_null()
            && matches!(WasmCode::for_debugging(prior_code), ForDebugging::NotForDebugging)
            && WasmCode::tier(prior_code) as i8 > WasmCode::tier(new_code) as i8
            && !for_deopt
        {
            return false;
        }
        true
    }

    /// reinstall_debug_code does a subset of publish_code: It installs the code in
    /// the code table and patches the jump table. The given code must be debug
    /// code (with breakpoints) and must be owned by this {NativeModule} already.
    /// This method is used to re-instantiate code that was removed from the code
    /// table and jump table via another {publish_code}.
    pub unsafe fn reinstall_debug_code(this: *mut Self, code: *mut WasmCode) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        // If the module is tiered up by now, do not reinstall debug code.
        if !matches!((*this).debug_state, DebugState::Debugging) {
            return;
        }
        let slot_idx = declared_function_index(Self::module(this), WasmCode::index(code)) as u32;
        let prior_code = *(*this).code_table.index(slot_idx as usize);
        if !prior_code.is_null() {
            // The code is added to the current {WasmCodeRefScope}, hence the ref
            // count cannot drop to zero here.
            WasmCodeRefScope::add_ref(prior_code);
            WasmCode::dec_ref_on_live_code(prior_code);
        }
        *(*this).code_table.index(slot_idx as usize) = code;
        WasmCode::inc_ref(code);
        Self::patch_jump_tables_locked(
            this,
            slot_idx,
            WasmCode::instruction_start(code),
            WasmCode::instruction_start(code),
            WasmCode::signature_hash(code),
        );
    }

    pub unsafe fn allocate_for_deserialized_code(
        this: *mut Self,
        total_code_size: usize,
    ) -> pair<Vector<u8>, JumpTablesRef> {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        let code_space = WasmCodeAllocator::allocate_for_code(&raw mut (*this).code_allocator, this, total_code_size);
        let jump_tables = Self::find_jump_tables_for_region_locked(this, address_region_of(code_space));
        pair::with_u1(code_space, jump_tables)
    }

    pub unsafe fn add_deserialized_code(
        this: *mut Self,
        index: i32,
        instructions: Vector<u8>,
        stack_slots: i32,
        ool_spills: i32,
        tagged_parameter_slots: u32,
        safepoint_table_offset: i32,
        handler_table_offset: i32,
        constant_pool_offset: i32,
        code_comments_offset: i32,
        jump_table_info_offset: i32,
        unpadded_binary_size: i32,
        trapping_instructions_data: ConstVector<u8>,
        reloc_info: ConstVector<u8>,
        source_position_table: ConstVector<u8>,
        inlining_positions: ConstVector<u8>,
        deopt_data: ConstVector<u8>,
        kind: WasmCodeKind,
        tier: ExecutionTier,
        effect_handlers: ConstVector<u8>,
    ) -> unique_ptr<WasmCode, default_delete<WasmCode>> {
        let signature_hash = WasmModule::signature_hash((*this).module.arrow(), get_type_canonicalizer(), index as u32);
        let p = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        WasmCode::construct(
            p,
            this,
            index,
            instructions,
            stack_slots,
            ool_spills,
            tagged_parameter_slots,
            safepoint_table_offset,
            handler_table_offset,
            constant_pool_offset,
            code_comments_offset,
            jump_table_info_offset,
            unpadded_binary_size,
            trapping_instructions_data,
            reloc_info,
            source_position_table,
            inlining_positions,
            deopt_data,
            kind,
            tier,
            ForDebugging::NotForDebugging,
            signature_hash,
            effect_handlers,
            false,
        );
        unique_ptr::with_p(p)
    }

    /// Creates a snapshot of the current state of the code table, along with the
    /// current import statuses that these code objects depend on. This is useful
    /// to get a consistent view of the table (e.g. used by the serializer).
    pub unsafe fn snapshot_code_table(ret: *mut PairWasmCodeVector, this: *const Self) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        let start = (*this).code_table.get();
        let end = start.offset((*(*this).module.arrow()).num_declared_functions as isize);
        let range =
            vector_of_with_size::<*mut *mut WasmCode, Vector<*mut WasmCode>>(start, rt::ptr_diff(end, start) as usize);
        for code in rt::values(range.begin(), range.end()) {
            // Code in the code table is always live, so `add_ref` can be used instead
            // of `add_ref_if_not_dying`.
            if !code.is_null() {
                WasmCodeRefScope::add_ref(code);
            }
        }
        rt::scoped!(vector<WellKnownImport, allocator<WellKnownImport>>, import_statuses = vector::<WellKnownImport, allocator<WellKnownImport>>::with_n_usize((*(*this).module.arrow()).num_imported_functions as usize));
        let mut i: u32 = 0;
        while i < (*(*this).module.arrow()).num_imported_functions {
            *vector::<WellKnownImport, allocator<WellKnownImport>>::index_mut(&raw mut import_statuses, i as usize) =
                (*((*this).module.arrow() as *mut WasmModule)).type_feedback.well_known_imports.get(i as i32);
            i += 1;
        }
        *ret = {
            PairWasmCodeVector::with_u1_move_3::<*mut vector<*mut WasmCode, allocator<*mut WasmCode>>>(
                &mut rt::scoped(vector::<*mut WasmCode, allocator<*mut WasmCode>>::with_first_first::<
                    *mut *mut WasmCode,
                    *mut *mut WasmCode,
                >(start, end))
                .0,
                &raw mut import_statuses,
            )
        };
    }

    /// Creates a snapshot of all {owned_code}, will transfer new code (if any) to
    /// {owned_code}.
    pub unsafe fn snapshot_all_owned_code(
        ret: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
        this: *const Self,
    ) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        if !VectorWasmCode::empty(&raw const (*(this as *mut Self)).new_owned_code) {
            Self::transfer_new_owned_code_locked(this);
        }
        *ret = vector::<*mut WasmCode, allocator<*mut WasmCode>>::new();
        let _all_code = rt::guard(ret);
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::reserve(
            ret,
            MapWasmCodeUniquePtr::size(&raw const (*(this as *mut Self)).owned_code),
        );
        let mut begin = MapWasmCodeUniquePtr::begin_mut(&raw mut (*(this as *mut Self)).owned_code);
        let end = MapWasmCodeUniquePtr::end_mut(&raw mut (*(this as *mut Self)).owned_code);
        while ne::<
            usize,
            unique_ptr<WasmCode, default_delete<WasmCode>>,
            __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>,
        >(begin, end)
        {
            'next: {
                let parts = MapIteratorWasmCodeUniquePtr::deref(&raw const begin);
                let unique_code_ptr = &raw mut (*parts).second;
                if WasmCodeRefScope::add_ref_if_not_dying((*unique_code_ptr).get()).is_null() {
                    break 'next;
                }
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_move(ret, (*unique_code_ptr).get());
            }
            MapIteratorWasmCodeUniquePtr::inc(&raw mut begin);
        }
        core::mem::forget(_all_code);
    }

    pub unsafe fn get_code(this: *const Self, index: u32) -> *mut WasmCode {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        let code = *(*this).code_table.index(declared_function_index(Self::module(this), index as i32) as usize);
        // Code in the code table is always live, so `add_ref` can be used instead of
        // `add_ref_if_not_dying`.
        if !code.is_null() {
            WasmCodeRefScope::add_ref(code);
        }
        code
    }

    pub unsafe fn has_code(this: *const Self, index: u32) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        !(*(*this).code_table.index(declared_function_index(Self::module(this), index as i32) as usize)).is_null()
    }

    pub unsafe fn has_code_with_tier(this: *const Self, index: u32, tier: ExecutionTier) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        !(*(*this).code_table.index(declared_function_index(Self::module(this), index as i32) as usize)).is_null()
            && WasmCode::tier(
                *(*this).code_table.index(declared_function_index(Self::module(this), index as i32) as usize),
            ) == tier
    }

    /// Protected by {allocation_mutex}.
    /// Does nothing if {source_map} is already populated.
    pub unsafe fn set_wasm_source_map_if_unset(
        this: *mut Self,
        mut source_map: unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>,
    ) {
        let _source_map = rt::guard(&raw mut source_map);
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        if (*this).source_map.to_bool() {
            return;
        }
        unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::assign_move_unique_ptr(
            &raw mut (*this).source_map,
            &raw mut source_map,
        );
    }

    pub unsafe fn get_wasm_source_map(this: *const Self) -> *mut WasmModuleSourceMap {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        (*this).source_map.get()
    }

    pub unsafe fn create_empty_jump_table_locked(
        this: *mut Self,
        jump_table_size: i32,
        type_: JumpTableType,
    ) -> *mut WasmCode {
        Self::create_empty_jump_table_in_region_locked(this, jump_table_size, UNRESTRICTED_REGION, type_)
    }
}

pub unsafe fn to_allocation_type(type_: JumpTableType) -> JitAllocationType {
    match type_ {
        JumpTableType::JumpTable => JitAllocationType::WasmJumpTable,
        JumpTableType::FarJumpTable => JitAllocationType::WasmFarJumpTable,
        JumpTableType::LazyCompileTable => JitAllocationType::WasmLazyCompileTable,
    }
}

impl NativeModule {
    pub unsafe fn create_empty_jump_table_in_region_locked(
        this: *mut Self,
        jump_table_size: i32,
        region: AddressRegion,
        type_: JumpTableType,
    ) -> *mut WasmCode {
        // Only call this if we really need a jump table.
        let code_space = WasmCodeAllocator::allocate_for_code_in_region(
            &raw mut (*this).code_allocator,
            this,
            jump_table_size as usize,
            region,
        );
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::register_jit_allocation(
                    code_space.begin() as usize,
                    code_space.size(),
                    to_allocation_type(type_),
                    false
                )
            );
            WritableJitAllocation::clear_bytes(jit_allocation, 0, code_space.size());
        }
        let p = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        WasmCode::construct(
            p,
            /* native_module */ this,
            /* index */ ANONYMOUS_FUNC_INDEX,
            /* instructions */ code_space,
            /* stack_slots */ 0,
            /* ool_spills */ 0,
            /* tagged_parameter_slots */ 0,
            /* safepoint_table_offset */ 0,
            /* handler_table_offset */ jump_table_size,
            /* constant_pool_offset */ jump_table_size,
            /* code_comments_offset */ jump_table_size,
            /* jump_table_info_offset */ jump_table_size,
            /* unpadded_binary_size */ jump_table_size,
            /* trapping_instructions */ ConstVector::<u8>::new(),
            /* reloc_info */ ConstVector::<u8>::new(),
            /* source_pos */ ConstVector::<u8>::new(),
            /* inlining pos */ ConstVector::<u8>::new(),
            /* deopt data */ ConstVector::<u8>::new(),
            /* kind */ WasmCodeKind::JumpTable,
            /* tier */ ExecutionTier::None,
            /* for_debugging */ ForDebugging::NotForDebugging,
            /* signature_hash */ 0,
            ConstVector::<u8>::new(),
            false,
        );
        rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, code = unique_ptr::<WasmCode, default_delete<WasmCode>>::with_p(p)); // effect handlers
        Self::publish_code_locked(
            this,
            unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut code),
            *NO_ASSUMPTIONS.p(),
            false,
        )
    }

    /// Hold the {allocation_mutex} when calling one of these methods.
    /// {slot_index} is the index in the declared functions, i.e. function index
    /// minus the number of imported functions.
    /// The {code_pointer_table_target} will be used to update the code pointer
    /// table. It should usually be the same as target, except for jump to the lazy
    /// compile table which doesn't have the bti instruction on ARM and is thus not
    /// a valid target for indirect branches.
    pub unsafe fn patch_jump_tables_locked(
        this: *mut Self,
        slot_index: u32,
        target: usize,
        code_pointer_table_target: usize,
        signature_hash: usize,
    ) {
        WasmCodePointerTable::set_entrypoint_and_signature(
            get_process_wide_wasm_code_pointer_table(),
            *(*this).code_pointer_handles.index(slot_index as usize),
            code_pointer_table_target,
            signature_hash,
        );
        for code_space_data in rt::each(
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::begin_mut(&raw mut (*this).code_space_data).__i,
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::end_mut(&raw mut (*this).code_space_data).__i,
        ) {
            // TODO(sroettger): need to unlock both jump tables together
            if (*code_space_data).jump_table.is_null() {
                continue;
            }
            rt::object!(
                WritableJumpTablePair,
                writable_jump_tables = ThreadIsolation::lookup_jump_table_allocations(
                    WasmCode::instruction_start((*code_space_data).jump_table),
                    (*(*code_space_data).jump_table).instructions_size as usize,
                    WasmCode::instruction_start((*code_space_data).far_jump_table),
                    (*(*code_space_data).far_jump_table).instructions_size as usize
                )
            );
            Self::patch_jump_table_locked(this, writable_jump_tables, code_space_data, slot_index, target);
        }
    }

    pub unsafe fn patch_jump_table_locked(
        this: *mut Self,
        jump_table_pair: *mut WritableJumpTablePair,
        code_space_data: *const CodeSpaceData,
        slot_index: u32,
        target: usize,
    ) {
        let jump_table_slot = WasmCode::instruction_start((*code_space_data).jump_table)
            .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_index) as usize);
        let far_jump_table_offset = JumpTableAssembler::far_jump_slot_index_to_offset(
            (BuiltinLookup::builtin_count() as u32).wrapping_add(slot_index),
        );
        // Only pass the far jump table start if the far jump table actually has a
        // slot for this function index (i.e. does not only contain runtime stubs).
        let has_far_jump_slot =
            (far_jump_table_offset as usize) < WasmCode::instructions((*code_space_data).far_jump_table).size();
        let far_jump_table_start = WasmCode::instruction_start((*code_space_data).far_jump_table);
        let far_jump_table_slot: usize = if has_far_jump_slot {
            far_jump_table_start.wrapping_add(far_jump_table_offset as usize)
        } else {
            NULL_ADDRESS
        };
        JumpTableAssembler::patch_jump_table_slot(jump_table_pair, jump_table_slot, far_jump_table_slot, target);
    }

    /// Called by the {WasmCodeAllocator} to register a new code space.
    pub unsafe fn add_code_space_locked(this: *mut Self, region: AddressRegion) {
        // We do not need a code space if the NativeModule does not hold any
        // functions (wrappers live in the wrapper cache).
        // Each code space must be at least twice as large as the overhead per code
        // space. Otherwise, we are wasting too much memory.
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let mut jump_table: *mut WasmCode = std::ptr::null_mut::<WasmCode>();
        let mut far_jump_table: *mut WasmCode = std::ptr::null_mut::<WasmCode>();
        let num_wasm_functions = (*(*this).module.arrow()).num_declared_functions;
        let is_first_code_space =
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::empty(&raw const (*this).code_space_data);
        // We always need a far jump table, because it contains the runtime stubs.
        let needs_far_jump_table = !Self::find_jump_tables_for_region_locked(this, region).is_valid();
        let needs_jump_table = num_wasm_functions > 0 && needs_far_jump_table;
        if needs_jump_table {
            // Allocate additional jump tables just as big as the first one.
            // This is in particular needed in cctests which add functions to the module
            // after the jump tables are already created (see
            // https://crbug.com/v8/14213).
            let jump_table_size = if is_first_code_space {
                JumpTableAssembler::size_for_number_of_slots(num_wasm_functions)
            } else {
                (*(*this).main_jump_table).instructions_size
            } as i32;
            jump_table =
                Self::create_empty_jump_table_in_region_locked(this, jump_table_size, region, JumpTableType::JumpTable);
            check!(
                region.contains(WasmCode::instruction_start(jump_table)),
                c"region.contains(jump_table->instruction_start())"
            );
        }
        if needs_far_jump_table {
            let num_function_slots = num_wasm_functions_in_far_jump_table(num_wasm_functions);
            // See comment above for the size computation.
            let far_jump_table_size = if is_first_code_space {
                JumpTableAssembler::size_for_number_of_far_jump_slots(
                    BuiltinLookup::builtin_count(),
                    num_function_slots,
                )
            } else {
                (*(*this).main_far_jump_table).instructions_size
            } as i32;
            far_jump_table = Self::create_empty_jump_table_in_region_locked(
                this,
                far_jump_table_size,
                region,
                JumpTableType::FarJumpTable,
            );
            check!(
                region.contains(WasmCode::instruction_start(far_jump_table)),
                c"region.contains(far_jump_table->instruction_start())"
            );
            let embedded_data = EmbeddedData::from_blob();
            const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
            rt::local!(builtin_addresses, [usize; BuiltinLookup::BUILTIN_COUNT as usize]);
            for i in 0..BuiltinLookup::builtin_count() {
                *(builtin_addresses as *mut usize).offset(i as isize) = EmbeddedData::instruction_start_of(
                    &raw const embedded_data,
                    BuiltinLookup::builtin_for_jumptable_index(i),
                );
            }
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::lookup_jit_allocation(
                    WasmCode::instruction_start(far_jump_table),
                    (*far_jump_table).instructions_size as usize,
                    JitAllocationType::WasmFarJumpTable,
                    false
                )
            );
            JumpTableAssembler::generate_far_jump_table(
                jit_allocation,
                WasmCode::instruction_start(far_jump_table),
                builtin_addresses as *mut usize,
                BuiltinLookup::builtin_count(),
                num_function_slots,
            );
        }
        if is_first_code_space {
            // This can be updated and accessed without locks, since the addition of the
            // first code space happens during initialization of the {NativeModule},
            // where no concurrent accesses are possible.
            (*this).main_jump_table = jump_table;
            (*this).main_far_jump_table = far_jump_table;
        }
        vector::<CodeSpaceData, allocator<CodeSpaceData>>::push_back_move_4(
            &raw mut (*this).code_space_data,
            &mut CodeSpaceData { region, jump_table, far_jump_table },
        );
        if is_first_code_space {
            Self::initialize_jump_table_for_lazy_compilation(this, num_wasm_functions);
        }
        if !jump_table.is_null() && !is_first_code_space {
            // Patch the new jump table(s) with existing functions. If this is the first
            // code space, there cannot be any functions that have been compiled yet.
            let new_code_space_data =
                vector::<CodeSpaceData, allocator<CodeSpaceData>>::back_mut(&raw mut (*this).code_space_data)
                    as *const CodeSpaceData;
            // TODO(sroettger): need to create two write scopes? Or have a write scope
            // for multiple allocations.
            rt::object!(
                WritableJumpTablePair,
                writable_jump_tables = ThreadIsolation::lookup_jump_table_allocations(
                    WasmCode::instruction_start((*new_code_space_data).jump_table),
                    (*(*new_code_space_data).jump_table).instructions_size as usize,
                    WasmCode::instruction_start((*new_code_space_data).far_jump_table),
                    (*(*new_code_space_data).far_jump_table).instructions_size as usize
                )
            );
            for slot_index in 0..num_wasm_functions {
                if !(*(*this).code_table.index(slot_index as usize)).is_null() {
                    Self::patch_jump_table_locked(
                        this,
                        writable_jump_tables,
                        new_code_space_data,
                        slot_index,
                        WasmCode::instruction_start(*(*this).code_table.index(slot_index as usize)),
                    );
                } else if !(*this).lazy_compile_table.is_null() {
                    // Use the main jump table as the target so that we don't have to add a
                    // landing pad instruction to the lazy compile table entries.
                    let main_jump_table_target = WasmCode::instruction_start((*this).main_jump_table)
                        .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_index) as usize);
                    Self::patch_jump_table_locked(
                        this,
                        writable_jump_tables,
                        new_code_space_data,
                        slot_index,
                        main_jump_table_target,
                    );
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleWireBytesStorage {
    pub base: WireBytesStorage,
    pub wire_bytes: shared_ptr<UniqueArray<u8, *const u8>>,
}

impl NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<UniqueArray<u8, *const u8>>>::destroy(&raw mut (*this).wire_bytes);
        WireBytesStorage::destroy(this as *mut WireBytesStorage);
    }
}

rt::forward!(NativeModuleWireBytesStorage as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn new(mut wire_bytes: shared_ptr<UniqueArray<u8, *const u8>>) -> Self {
        let _wire_bytes = rt::guard(&raw mut wire_bytes);
        let mut this = Self {
            base: WireBytesStorage::new(),
            wire_bytes: <shared_ptr<UniqueArray<u8, *const u8>>>::new_move(&raw mut wire_bytes),
        };
        this.base.vptr = rt::table!(NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_code(this: *const Self, ref_: WireBytesRef) -> ConstVector<u8> {
        ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::subspan(
            rt::scoped(atomic_load(&raw const (*this).wire_bytes)).0.arrow(),
            ref_.offset() as usize,
            ref_.length() as usize,
        ))
    }

    #[inline]
    pub unsafe fn get_module_bytes(this: *const Self) -> optional<ModuleWireBytes> {
        optional::<ModuleWireBytes>::with_v(UniqueArray::<u8, *const u8>::as_span(
            rt::scoped(atomic_load(&raw const (*this).wire_bytes)).0.arrow(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleWireBytesStorageVtable {
    pub destroy: unsafe fn(*mut NativeModuleWireBytesStorage),
    pub delete: unsafe fn(*mut NativeModuleWireBytesStorage),
    pub get_code: unsafe fn(*const NativeModuleWireBytesStorage, usize) -> ConstVector<u8>,
    pub get_module_bytes: unsafe fn(*const NativeModuleWireBytesStorage) -> optional<ModuleWireBytes>,
}

pub static NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(rt::VTable<NativeModuleWireBytesStorageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NativeModuleWireBytesStorageVtable {
            destroy: NativeModuleWireBytesStorage::destroy,
            delete: |p0| unsafe {
                NativeModuleWireBytesStorage::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_code: |p0, p1| unsafe { NativeModuleWireBytesStorage::get_code(p0, rt::same_bytes(p1)) },
            get_module_bytes: NativeModuleWireBytesStorage::get_module_bytes,
        },
    },));

impl NativeModule {
    pub unsafe fn set_wire_bytes(this: *mut Self, wire_bytes: *mut UniqueArray<u8, *const u8>) {
        rt::scoped!(
            shared_ptr<UniqueArray<u8, *const u8>>,
            shared_wire_bytes =
                make_shared::<*mut UniqueArray<u8, *const u8>, UniqueArray<u8, *const u8>, UniqueArray<u8, *const u8>>(
                    wire_bytes
                )
        );
        atomic_store(
            &raw mut (*this).wire_bytes,
            <shared_ptr<UniqueArray<u8, *const u8>>>::new_copy(shared_wire_bytes),
        );
        if !UniqueArray::<u8, *const u8>::empty(shared_wire_bytes.arrow()) {
            CompilationState::set_wire_bytes_storage(
                (*this).compilation_state.arrow(),
                <shared_ptr<WireBytesStorage>>::from_shared_ptr::<NativeModuleWireBytesStorage>(
                    &mut rt::scoped(make_shared::<
                        *mut shared_ptr<UniqueArray<u8, *const u8>>,
                        NativeModuleWireBytesStorage,
                        shared_ptr<UniqueArray<u8, *const u8>>,
                    >(&raw mut shared_wire_bytes))
                    .0,
                ),
            );
        }
    }

    /// Transfer owned code from {new_owned_code} to {owned_code}.
    pub unsafe fn transfer_new_owned_code_locked(this: *const Self) {
        // Sort the {new_owned_code} vector reversed, such that the position of the
        // previously inserted element can be used as a hint for the next element. If
        // elements in {new_owned_code} are adjacent, this will guarantee
        // constant-time insertion into the map.
        sort_with_comp_wasm_code(
            VectorWasmCode::begin_mut(&raw mut (*(this as *mut Self)).new_owned_code),
            VectorWasmCode::end_mut(&raw mut (*(this as *mut Self)).new_owned_code),
            |a: unique_ptr<WasmCode, default_delete<WasmCode>>, b: unique_ptr<WasmCode, default_delete<WasmCode>>| {
                WasmCode::instruction_start(a.arrow()) > WasmCode::instruction_start(b.arrow())
            },
        );
        let mut insertion_hint = MapWasmCodeUniquePtr::end_mut(&raw mut (*(this as *mut Self)).owned_code);
        for code in rt::each(
            VectorWasmCode::begin_mut(&raw mut (*(this as *mut Self)).new_owned_code).__i,
            VectorWasmCode::end_mut(&raw mut (*(this as *mut Self)).new_owned_code).__i,
        ) {
            // Check plausibility of the insertion hint.
            insertion_hint = MapWasmCodeUniquePtr::emplace_hint::<
                *mut usize,
                usize,
                unique_ptr<WasmCode, default_delete<WasmCode>>,
            >(
                &raw mut (*(this as *mut Self)).owned_code,
                MapConstIteratorWasmCodeUniquePtr::from___value_type_tree_iterator(insertion_hint),
                &mut WasmCode::instruction_start((*code).arrow()),
                code,
            );
        }
        VectorWasmCode::clear_3(&raw mut (*(this as *mut Self)).new_owned_code);
    }

    pub unsafe fn lookup(this: *const Self, pc: usize) -> *mut WasmCode {
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        if !VectorWasmCode::empty(&raw const (*(this as *mut Self)).new_owned_code) {
            Self::transfer_new_owned_code_locked(this);
        }
        let mut iter =
            MapWasmCodeUniquePtr::upper_bound_mut_usize_2(&raw mut (*(this as *mut Self)).owned_code, &raw const pc);
        if map::eq::<
            usize,
            unique_ptr<WasmCode, default_delete<WasmCode>>,
            __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>,
        >(iter, MapWasmCodeUniquePtr::begin_mut(&raw mut (*(this as *mut Self)).owned_code))
        {
            return std::ptr::null_mut::<WasmCode>();
        }
        MapIteratorWasmCodeUniquePtr::dec(&raw mut iter);
        let candidate = (*MapIteratorWasmCodeUniquePtr::arrow(&raw const iter)).second.get();
        if !WasmCode::contains(candidate, pc) {
            return std::ptr::null_mut::<WasmCode>();
        }
        // Code we lookup by address is expected to be live, so use `add_ref` instead
        // of `add_ref_if_not_dying`.
        WasmCodeRefScope::add_ref(candidate);
        candidate
    }

    /// Finds the jump tables that should be used for given code region. This
    /// information is then passed to {get_near_call_target_for_function} and
    /// {GetNearRuntimeStubEntry} to avoid the overhead of looking this information
    /// up there. Return an empty struct if no suitable jump tables exist.
    pub unsafe fn find_jump_tables_for_region_locked(this: *const Self, code_region: AddressRegion) -> JumpTablesRef {
        let jump_table_usable = move |jump_table: *const WasmCode| -> bool {
            // We only ever need to check for suitable jump tables if
            // {NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES} is true.
            let table_start = WasmCode::instruction_start(jump_table);
            let table_end = table_start.wrapping_add(WasmCode::instructions(jump_table).size());
            // Compute the maximum distance from anywhere in the code region to anywhere
            // in the jump table, avoiding any underflow.
            let max_distance: usize =
                (if code_region.end() > table_start { code_region.end().wrapping_sub(table_start) } else { 0usize })
                    .max(if table_end > code_region.begin() { table_end.wrapping_sub(code_region.begin()) } else { 0 });
            // DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB is <= the maximum near call distance on
            // the current platform.
            // We can allow a max_distance that is equal to
            // DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB, because every call or jump will target an
            // address *within* the region, but never exactly the end of the region. So
            // all occuring offsets are actually smaller than max_distance.
            max_distance <= (DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB * MB as u32) as usize
        };
        for code_space_data in rt::each(
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::begin(&raw const (*this).code_space_data).__i,
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::end(&raw const (*this).code_space_data).__i,
        ) {
            if (*code_space_data).far_jump_table.is_null() {
                continue;
            }
            // Only return these jump tables if they are reachable from the whole
            // {code_region}.
            if Self::NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES
                && (!jump_table_usable((*code_space_data).far_jump_table)
                    || (!(*code_space_data).jump_table.is_null() && !jump_table_usable((*code_space_data).jump_table)))
            {
                continue;
            }
            return JumpTablesRef {
                jump_table_start: if !(*code_space_data).jump_table.is_null() {
                    WasmCode::instruction_start((*code_space_data).jump_table)
                } else {
                    NULL_ADDRESS
                },
                far_jump_table_start: WasmCode::instruction_start((*code_space_data).far_jump_table),
            };
        }
        JumpTablesRef { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS }
    }

    /// Get the call target in the jump table previously looked up via
    /// {find_jump_tables_for_region_locked}.
    pub unsafe fn get_near_call_target_for_function(
        this: *const Self,
        func_index: u32,
        jump_tables: *const JumpTablesRef,
    ) -> usize {
        let slot_offset = jump_table_offset(Self::module(this), func_index as i32) as u32;
        (*jump_tables).jump_table_start.wrapping_add(slot_offset as usize)
    }

    /// Get the slot offset in the far jump table that jumps to the given builtin.
    pub unsafe fn get_jump_table_entry_for_builtin(
        this: *const Self,
        builtin: Builtin,
        jump_tables: *const JumpTablesRef,
    ) -> usize {
        let index = BuiltinLookup::jumptable_index_for_builtin(builtin);
        let offset = JumpTableAssembler::far_jump_slot_index_to_offset(index as u32);
        (*jump_tables).far_jump_table_start.wrapping_add(offset as usize)
    }

    /// Reverse lookup from a given call target (which must be a jump table slot)
    /// to a function index.
    pub unsafe fn get_function_index_from_jump_table_slot(this: *const Self, slot_address: usize) -> u32 {
        rt::object!(code_refs = WasmCodeRefScope::construct());
        let code = Self::lookup(this, slot_address);
        let slot_offset = slot_address.wrapping_sub(WasmCode::instruction_start(code)) as u32;
        let slot_idx = JumpTableAssembler::slot_offset_to_index(slot_offset);
        (*(*this).module.arrow()).num_imported_functions.wrapping_add(slot_idx)
    }

    pub unsafe fn create_indirect_call_target_to_function_index_map(
        ret: *mut FlatHashMapU32WasmCodePointer,
        this: *const Self,
    ) {
        *ret = FlatHashMapU32WasmCodePointer::new_2();
        let _lookup_map = rt::guard(ret);
        let mut func_index = Self::num_imported_functions(this);
        while func_index < Self::num_functions(this) {
            raw_hash_set_2::<FlatHashMapPolicy<WasmCodePointer, u32>>::emplace::<
                *mut WasmCodePointer,
                u32,
                WasmCodePointer,
                *mut u32,
                (),
            >(
                &raw mut (*ret).base.base,
                &mut Self::get_code_pointer_handle(this, func_index as i32),
                &raw mut func_index,
            );
            func_index = func_index.wrapping_add(1);
        }
        core::mem::forget(_lookup_map);
    }

    /// Returns the builtin that corresponds to the given address (which
    /// must be a far jump table slot). Returns {kNoBuiltinId} on failure.
    pub unsafe fn get_builtin_in_jumptable_slot(this: *const Self, target: usize) -> Builtin {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        for code_space_data in rt::each(
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::begin(&raw const (*this).code_space_data).__i,
            vector::<CodeSpaceData, allocator<CodeSpaceData>>::end(&raw const (*this).code_space_data).__i,
        ) {
            if !(*code_space_data).far_jump_table.is_null()
                && WasmCode::contains((*code_space_data).far_jump_table, target)
            {
                let offset = target.wrapping_sub(WasmCode::instruction_start((*code_space_data).far_jump_table)) as u32;
                let index = JumpTableAssembler::far_jump_slot_offset_to_index(offset);
                if index >= BuiltinLookup::builtin_count() as u32 {
                    continue;
                }
                if JumpTableAssembler::far_jump_slot_index_to_offset(index) != offset {
                    continue;
                }
                return BuiltinLookup::builtin_for_jumptable_index(index as i32);
            }
        }
        // Invalid address.
        builtin::NoBuiltinId
    }

    pub unsafe fn get_code_pointer_handle(this: *const Self, index: i32) -> WasmCodePointer {
        if index == ANONYMOUS_FUNC_INDEX || (index as u32) < (*(*this).module.arrow()).num_imported_functions {
            // TODO(sroettger): do ImportWrappers need a code pointer handle?
            return INVALID_WASM_CODE_POINTER;
        }
        *(*this).code_pointer_handles.index(declared_function_index((*this).module.get(), index) as usize)
    }

    pub unsafe fn destroy(this: *mut Self) {
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(c"Deleting native module: %p\n".as_ptr(), rt::va!(this));
        }
        // Ensure that {code_allocator} is declared after {owned_code} so that C++
        // destroys {code_allocator} (and removes the memory ranges from
        // {WasmCodeManager::lookup_map}) BEFORE {owned_code} is destroyed.
        const {
            assert!(
                offset_of!(Self, code_allocator) > offset_of!(Self, owned_code),
                "code_allocator_ must be declared after owned_code_"
            )
        };
        // Cancel all background compilation before resetting any field of the
        // NativeModule or freeing anything.
        CompilationState::cancel_compilation((*this).compilation_state.arrow());
        if V8_FLAGS.print_wasm_offheap_memory_size.to_bool() {
            // Print the current memory consumption of both this Module *and* the whole
            // engine before freeing this module. In a benchmark with a single module
            // this will probably be the high watermark of memory usage for the whole
            // engine.
            Self::print_current_memory_consumption_estimate(this);
            WasmEngine::print_current_memory_consumption_estimate(get_wasm_engine());
        }
        WasmEngine::free_native_module(get_wasm_engine(), this);
        // If experimental PGO support is enabled, serialize the PGO data now.
        if V8_FLAGS.wasm_pgo_to_file.to_bool() {
            dump_profile_to_file((*this).module.get(), Self::wire_bytes(this), (*this).tiering_budgets.get());
        }
        Self::free_code_pointer_table_handles(this);
        UnorderedSetWasmWrapperHandle::destroy_2(&raw mut (*this).stack_entry_wrappers);
        Mutex::destroy(&raw mut (*this).stack_wrapper_mutex);
        DelayedCounterUpdates::destroy(&raw mut (*this).counter_updates);
        <shared_ptr<WasmModuleCoverageData>>::destroy(&raw mut (*this).coverage_data);
        shared_ptr::<[FastApiData; 0], *mut FastApiData>::destroy(&raw mut (*this).fast_api_data);
        WasmCodeAllocator::destroy(&raw mut (*this).code_allocator);
        unique_ptr::<NamesProvider, default_delete<NamesProvider>>::destroy_2::<()>(&raw mut (*this).names_provider);
        unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::destroy_2::<()>(
            &raw mut (*this).source_map,
        );
        unique_ptr::<DebugInfo, default_delete<DebugInfo>>::destroy_2::<()>(&raw mut (*this).debug_info);
        vector::<CodeSpaceData, allocator<CodeSpaceData>>::destroy(&raw mut (*this).code_space_data);
        UniquePtrArray_2::<[WasmCodePointer; 0], *mut WasmCodePointer>::destroy(&raw mut (*this).code_pointer_handles);
        UniquePtrArray_2::<[*mut WasmCode; 0], *mut *mut WasmCode>::destroy(&raw mut (*this).code_table);
        VectorWasmCode::destroy_5(&raw mut (*this).new_owned_code);
        MapWasmCodeUniquePtr::destroy_8(&raw mut (*this).owned_code);
        RecursiveMutex::destroy(&raw mut (*this).allocation_mutex);
        UniquePtrArrayU32::destroy(&raw mut (*this).tiering_budgets);
        unique_ptr::<CompilationState, default_delete<CompilationState>>::destroy_6::<CompilationState>(
            &raw mut (*this).compilation_state,
        );
        <shared_ptr<UniqueArray<u8, *const u8>>>::destroy(&raw mut (*this).wire_bytes);
        shared_ptr::<WasmModule, *const WasmModule>::destroy(&raw mut (*this).module);
        CompileTimeImports::destroy(&raw mut (*this).compile_imports);
        OperationsBarrierToken::destroy(&raw mut (*this).engine_scope);
    }
}

rt::forward!(NativeModule as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub unsafe fn get_page_allocator() -> *mut PageAllocator { get_platform_page_allocator() }

impl WasmCodeManager {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self) {
        (*this).max_committed_code_space =
            V8_FLAGS.wasm_max_committed_code_mb.to_u32().wrapping_mul(MB as u32) as usize;
        (*this).total_committed_code_space = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).critical_committed_code_space =
            atomic::<usize, AtomicBaseTrue<usize>>::from_d((*this).max_committed_code_space / 2);
        Mutex::construct(&raw mut (*this).native_modules_mutex);
        MapUsizePairUsize::construct(&raw mut (*this).lookup_map);
        (*this).next_code_space_hint = atomic::<usize, AtomicBaseTrue<usize>>::from_d(
            PageAllocator::get_random_mmap_addr(get_platform_page_allocator()) as usize,
        );
        // Check that --wasm-max-code-space-size-mb is not set bigger than the default
        // value. Otherwise we run into DCHECKs or other crashes later.
        if !(DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB >= V8_FLAGS.wasm_max_code_space_size_mb.to_u32()) {
            fatal_no_security_impact(
                c"kDefaultMaxWasmCodeSpaceSizeMb >= v8_flags.wasm_max_code_space_size_mb".as_ptr(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        // No more committed code space.
        MapUsizePairUsize::destroy_2::<allocator<TreeNodeUsizePairUsize>>(&raw mut (*this).lookup_map);
        Mutex::destroy(&raw mut (*this).native_modules_mutex);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn commit(this: *mut Self, region: AddressRegion) {
        // Reserve the size. Use CAS loop to avoid overflow on
        // {total_committed_code_space}.
        let mut old_value = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).total_committed_code_space.base.base,
            MEMORY_ORDER_SEQ_CST,
        );
        loop {
            if region.size() > (*this).max_committed_code_space.wrapping_sub(old_value) {
                let oom_detail = FormattedString::<TupleI8ArrayI8Usize_4>::shl::<usize>(
                    &FormattedString::<TupleI8ArrayUsize_22>::shl::<21>(
                        &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 18]>>>::shl::<usize>(
                            &FormattedString::<tuple_0>::shl_i8::<18>(
                                &FormattedString::<tuple_0>::new(),
                                rt::literal(b"trying to commit \0"),
                            ),
                            region.size(),
                        ),
                        rt::literal(b", already committed \0"),
                    ),
                    old_value,
                );
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Exceeding maximum wasm committed code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: array::<i8, 78>::data_mut(&mut FormattedString::<
                            TupleI8ArrayUsizeFormattedStringPartI8Array_2,
                        >::print_to_array(
                            &raw const oom_detail
                        )),
                    },
                );
            }
            if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_weak(
                &raw mut (*this).total_committed_code_space.base.base,
                &raw mut old_value,
                old_value.wrapping_add(region.size()),
                MEMORY_ORDER_SEQ_CST,
            ) {
                break;
            }
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(c"Setting rwx permissions for 0x%lx:0x%lx\n".as_ptr(), rt::va!(region.begin(), region.end()));
        }
        let success = PageAllocator::dyn_recommit_pages(
            get_page_allocator(),
            region.begin() as *mut rt::c_void,
            region.size(),
            PageAllocatorPermission::ReadWriteExecute,
        );
        if !success {
            let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 14]>>>::shl::<usize>(
                &FormattedString::<tuple_0>::shl_i8::<14>(
                    &FormattedString::<tuple_0>::new(),
                    rt::literal(b"region size: \0"),
                ),
                region.size(),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Commit wasm code space".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 34>::data_mut(&mut FormattedString::<TupleI8ArrayUsize_21>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit(this: *mut Self, region: AddressRegion) {
        let allocator = get_page_allocator();
        AtomicBaseTrue::<usize>::fetch_sub(
            &raw mut (*this).total_committed_code_space.base,
            region.size(),
            MEMORY_ORDER_SEQ_CST,
        );
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(c"Decommitting system pages 0x%lx:0x%lx\n".as_ptr(), rt::va!(region.begin(), region.end()));
        }
        if !PageAllocator::decommit_pages(allocator, region.begin() as *mut rt::c_void, region.size()) {
            // Decommit can fail in near-OOM situations.
            let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 14]>>>::shl::<usize>(
                &FormattedString::<tuple_0>::shl_i8::<14>(
                    &FormattedString::<tuple_0>::new(),
                    rt::literal(b"region size: \0"),
                ),
                region.size(),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Decommit Wasm code space".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 34>::data_mut(&mut FormattedString::<TupleI8ArrayUsize_21>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
    }

    pub unsafe fn assign_range(this: *mut Self, region: AddressRegion, native_module: *mut NativeModule) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).native_modules_mutex));
        MapUsizePairUsize::insert_pair(
            &raw mut (*this).lookup_map,
            &mut make_pair::<usize, pair<usize, *mut NativeModule>>(
                region.begin(),
                make_pair::<usize, *mut NativeModule>(region.end(), native_module),
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn try_allocate(ret: *mut VirtualMemory, this: *mut Self, mut size: usize) {
        let page_allocator = get_page_allocator();
        let allocate_page_size = PageAllocator::allocate_page_size(page_allocator);
        size = round_up_usize(size, allocate_page_size as isize);
        let hint =
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).next_code_space_hint.base, size, MEMORY_ORDER_RELAXED);
        // When we start exposing Wasm in jitless mode, then the jitless flag
        // will have to determine whether we set MapAsJittable or not.
        rt::object!(
            mem = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                size,
                PageAllocatorAllocationHint::new().with_address(hint as *mut rt::c_void),
                allocate_page_size,
                PageAllocatorPermission::NoAccessWillJitLater
            )
        );
        if !VirtualMemory::is_reserved(mem) {
            // Try resetting {next_code_space_hint}, which might fail if another thread
            // bumped it in the meantime.
            let mut bumped_hint = hint.wrapping_add(size);
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_weak(
                &raw mut (*this).next_code_space_hint.base.base,
                &raw mut bumped_hint,
                hint,
                MEMORY_ORDER_RELAXED,
            );
            VirtualMemory::construct(ret);
            return;
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(
                c"VMem alloc: 0x%lx:0x%lx (%zu)\n".as_ptr(),
                rt::va!(VirtualMemory::address(mem), VirtualMemory::end(mem), VirtualMemory::size(mem)),
            );
        }
        if VirtualMemory::address(mem) != hint {
            // If the hint was ignored, just store the end of the new vmem area
            // unconditionally, potentially racing with other concurrent allocations (it
            // does not really matter which end pointer we keep in that case).
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                &raw mut (*this).next_code_space_hint.base.base,
                VirtualMemory::end(mem),
                MEMORY_ORDER_RELAXED,
            );
        }
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        let success: bool = if Self::memory_protection_keys_enabled() {
            if ThreadIsolation::enabled() {
                ThreadIsolation::make_executable(VirtualMemory::address(mem), VirtualMemory::size(mem))
            } else {
                MemoryProtectionKey::set_permissions_and_key(
                    *VirtualMemory::region(mem),
                    PagePermissions::ReadWriteExecute,
                    RwxMemoryWriteScope::memory_protection_key(),
                )
            }
        } else {
            set_permissions(
                get_page_allocator(),
                VirtualMemory::address(mem),
                VirtualMemory::size(mem),
                PageAllocatorPermission::ReadWriteExecute,
            )
        };
        if !success {
            let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 14]>>>::shl::<usize>(
                &FormattedString::<tuple_0>::shl_i8::<14>(
                    &FormattedString::<tuple_0>::new(),
                    rt::literal(b"region size: \0"),
                ),
                VirtualMemory::size(mem),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Make wasm code space executable".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 34>::data_mut(&mut FormattedString::<TupleI8ArrayUsize_21>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        PageAllocator::dyn_discard_system_pages(
            page_allocator,
            VirtualMemory::address(mem) as *mut rt::c_void,
            VirtualMemory::size(mem),
        );
        ThreadIsolation::register_jit_page(VirtualMemory::address(mem), VirtualMemory::size(mem));
        VirtualMemory::construct_move(ret, mem);
    }
}

// The numbers here are rough estimates, used to calculate the size of the
// initial code reservation and for estimating the amount of external memory
// reported to the GC.
// They do not need to be accurate. Choosing them too small will result in
// separate code spaces being allocated (compile time and runtime overhead),
// choosing them too large results in over-reservation (virtual address space
// only).
// In doubt, choose the numbers slightly too large on 64-bit systems (where
// {NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES} is {true}). Over-reservation is less
// critical in a 64-bit address space, but separate code spaces cause overhead.
// On 32-bit systems (where {NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES} is {false}), the
// opposite is true: Multiple code spaces are cheaper, and address space is
// scarce, hence choose numbers slightly too small.
//
// Numbers can be determined by running benchmarks with
// --trace-wasm-compilation-times, and piping the output through
// tools/wasm/code-size-factors.py.

pub const TURBOFAN_FUNCTION_OVERHEAD: usize = 24;

pub const TURBOFAN_CODE_SIZE_MULTIPLIER: usize = 3;

pub const LIFTOFF_FUNCTION_OVERHEAD: usize = 56;

pub const LIFTOFF_CODE_SIZE_MULTIPLIER: usize = 4;

impl WasmCodeManager {
    /// Estimate the needed code space for a Liftoff function based on the size of
    /// the function body (wasm byte code).
    pub unsafe fn estimate_liftoff_code_size(body_size: i32) -> usize {
        (LIFTOFF_FUNCTION_OVERHEAD + (CODE_ALIGNMENT / 2) as usize)
            .wrapping_add((body_size as usize).wrapping_mul(LIFTOFF_CODE_SIZE_MULTIPLIER))
    }

    /// Estimate the needed code space from a completely decoded module.
    pub unsafe fn estimate_native_module_code_size(module: *const WasmModule) -> usize {
        let mut code_section_length: i32 = 0;
        if (*module).num_declared_functions > 0 {
            let first_fn = vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*module).functions,
                (*module).num_imported_functions as usize,
            );
            let last_fn = vector::<WasmFunction, allocator<WasmFunction>>::back(&raw const (*module).functions);
            code_section_length = (*last_fn).code.end_offset().wrapping_sub((*first_fn).code.offset()) as i32;
        }
        Self::estimate_native_module_code_size_i32(
            (*module).num_declared_functions as i32,
            code_section_length as usize,
        )
    }

    /// Estimate the needed code space from the number of functions and total code
    /// section length.
    pub unsafe fn estimate_native_module_code_size_i32(num_functions: i32, code_section_length: usize) -> usize {
        // It can happen that even without any functions we still have a code section
        // of size 1, defining 0 function bodies. Still report 0 overall in this case.
        if num_functions == 0 {
            return 0;
        }
        // The size for the jump table and far jump table is added later, per code
        // space (see {overhead_per_code_space}). We still need to add the overhead for
        // the lazy compile table once, though. There are configurations where we do
        // not need it (no dynamic tiering and no lazy compilation), but we ignore
        // this here as most of the time we will need it.
        let lazy_compile_table_size =
            JumpTableAssembler::size_for_number_of_lazy_functions(num_functions as u32) as usize;
        let overhead_per_function_turbofan = TURBOFAN_FUNCTION_OVERHEAD + (CODE_ALIGNMENT / 2) as usize;
        let mut size_of_turbofan = overhead_per_function_turbofan
            .wrapping_mul(num_functions as usize)
            .wrapping_add(TURBOFAN_CODE_SIZE_MULTIPLIER.wrapping_mul(code_section_length));
        let overhead_per_function_liftoff = LIFTOFF_FUNCTION_OVERHEAD + (CODE_ALIGNMENT / 2) as usize;
        let mut size_of_liftoff: usize = if V8_FLAGS.liftoff.to_bool() {
            overhead_per_function_liftoff
                .wrapping_mul(num_functions as usize)
                .wrapping_add(LIFTOFF_CODE_SIZE_MULTIPLIER.wrapping_mul(code_section_length))
        } else {
            0
        };
        // Expect that typically not more than half of the functions are actually
        // compiled.
        if V8_FLAGS.wasm_lazy_compilation.to_bool() {
            size_of_liftoff /= 2;
        }
        // With dynamic tiering we don't expect to compile more than 25% with
        // TurboFan. If there is no liftoff though then all code will get generated
        // by TurboFan.
        if V8_FLAGS.liftoff.to_bool() && V8_FLAGS.wasm_dynamic_tiering.to_bool() {
            size_of_turbofan /= 4;
        }
        lazy_compile_table_size.wrapping_add(size_of_liftoff).wrapping_add(size_of_turbofan)
    }

    /// Estimate the size of metadata needed for the NativeModule, excluding
    /// generated code. This data is stored on the C++ heap.
    pub unsafe fn estimate_native_module_meta_data_size(module: *const WasmModule) -> usize {
        let wasm_module_estimate = WasmModule::estimate_stored_size(module);
        let num_wasm_functions = (*module).num_declared_functions;
        // TODO(wasm): Include wire bytes size.
        // NativeModule struct
        // code table size
        let native_module_estimate: usize = size_of::<NativeModule>()
            + size_of::<*mut WasmCode>() * num_wasm_functions as usize
            + size_of::<WasmCode>() * num_wasm_functions as usize; // code object size
        let jump_table_size = round_up(JumpTableAssembler::size_for_number_of_slots(num_wasm_functions)) as usize;
        let far_jump_table_size = round_up(JumpTableAssembler::size_for_number_of_far_jump_slots(
            BuiltinLookup::builtin_count(),
            num_wasm_functions_in_far_jump_table(num_wasm_functions),
        )) as usize;
        wasm_module_estimate
            .wrapping_add(native_module_estimate)
            .wrapping_add(jump_table_size)
            .wrapping_add(far_jump_table_size)
    }

    /// Returns true if there is hardware support for PKU. Use
    /// {memory_protection_keys_enabled} to also check if PKU usage is enabled via
    /// flags.
    pub unsafe fn has_memory_protection_key_support() -> bool { RwxMemoryWriteScope::is_supported() }

    /// Returns true if PKU should be used.
    pub unsafe fn memory_protection_keys_enabled() -> bool { Self::has_memory_protection_key_support() }

    /// Returns {true} if the memory protection key is write-enabled for the
    /// current thread.
    /// Can only be called if {has_memory_protection_key_support()} is {true}.
    pub unsafe fn memory_protection_key_writable() -> bool { RwxMemoryWriteScope::is_pku_writable() }
}

/// Get a pointer to the current isolate, to be used for running a GC.
/// TODO(clemensb): Introduce wasm-engine-wide GCs.
pub unsafe fn get_current_isolate_for_gc() -> *mut Isolate {
    // If we have entered an isolate, run GC in that isolate.
    let isolate = Isolate::try_get_current();
    if !isolate.is_null() {
        // Note: instead of failing, this CHECK could also crash if `isolate` was
        // deallocated in the meantime (and hence is *not* the current isolate).
        let _cmp = cmp_eq_impl_thread_id(Isolate::thread_id(isolate), ThreadId::current());
        rt::check!(_cmp, v8_fatal, c"isolate->thread_id() == base::ThreadId::Current()");
        return isolate;
    }
    std::ptr::null_mut::<Isolate>()
}

impl WasmCodeManager {
    pub unsafe fn new_native_module(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        code_size_estimate: usize,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
    ) -> shared_ptr<NativeModule> {
        let _module = rt::guard(&raw mut module);
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).total_committed_code_space.base.base,
            MEMORY_ORDER_SEQ_CST,
        ) > __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).critical_committed_code_space.base.base,
            MEMORY_ORDER_SEQ_CST,
        ) {
            // Flush Liftoff code and record the flushed code size.
            if V8_FLAGS.flush_liftoff_code.to_bool() {
                WasmEngine::flush_liftoff_code(get_wasm_engine());
            }
            let isolate = get_current_isolate_for_gc();
            if !isolate.is_null() {
                Heap::memory_pressure_notification(Isolate::heap_mut(isolate), MemoryPressureLevel::Critical, true);
            }
            let committed = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).total_committed_code_space.base.base,
                MEMORY_ORDER_SEQ_CST,
            );
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                &raw mut (*this).critical_committed_code_space.base.base,
                committed.wrapping_add((*this).max_committed_code_space.wrapping_sub(committed) / 2),
                MEMORY_ORDER_SEQ_CST,
            );
        }
        // On 32-bit platforms where no far jumps are needed between code spaces, use
        // a reduced code size estimate. This saves some precious address space at the
        // cost of needing more code spaces, but those are cheaper if they do not
        // result in more far jumps.
        // For now it is the case that far jumps are only needed on 64-bit platforms,
        // so those two conditions can be interchanged. Think about which logic to use
        // once those diverge.
        const {
            assert!(
                NativeModule::NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES as i32 == (SYSTEM_POINTER_SIZE == INT64_SIZE) as i32
            )
        };
        let mut code_vmem_size =
            reservation_size_for_wasm_code(code_size_estimate, (*module.arrow()).num_declared_functions as i32, 0);
        // The '--wasm-max-initial-code-space-reservation' testing flag can be used to
        // reduce the maximum size of the initial code space reservation (in MB).
        if V8_FLAGS.wasm_max_initial_code_space_reservation.to_i32() > 0
            && V8_FLAGS.wasm_max_initial_code_space_reservation.to_i32() as usize <= code_vmem_size / MB as usize
        {
            let flag_max_bytes =
                (V8_FLAGS.wasm_max_initial_code_space_reservation.to_i32() as usize).wrapping_mul(MB as usize);
            let min_bytes: usize =
                2usize.wrapping_mul(overhead_per_code_space((*module.arrow()).num_declared_functions));
            code_vmem_size = flag_max_bytes.max(min_bytes);
        }
        rt::object!(code_space = VirtualMemory::construct());
        let mut code_space_region = AddressRegion::new();
        if code_vmem_size != 0 {
            {
                rt::temp!(t, VirtualMemory);
                Self::try_allocate(t.p(), this, code_vmem_size);
                VirtualMemory::assign_move(code_space, t.live());
            }
            if !VirtualMemory::is_reserved(code_space) && !get_current_isolate_for_gc().is_null() {
                let isolate_for_gc = get_current_isolate_for_gc();
                HeapAllocator::retry_custom_allocate(
                    Heap::allocator(Isolate::heap_mut(isolate_for_gc)),
                    FunctionRef::<unsafe fn(usize) -> bool>::new::<NewNativeModuleClosure>(&NewNativeModuleClosure {
                        code_space,
                        this_: this,
                        code_vmem_size: &raw mut code_vmem_size,
                    }),
                    AllocationType::Old,
                    GarbageCollectionReason::AllocationFailure,
                );
            }
            if !VirtualMemory::is_reserved(code_space) {
                let oom_detail = FormattedString::<TupleI8ArrayUsize_26>::shl::<7>(
                    &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 47]>>>::shl::<usize>(
                        &FormattedString::<tuple_0>::shl_i8::<47>(
                            &FormattedString::<tuple_0>::new(),
                            rt::literal(b"NewNativeModule cannot allocate code space of \0"),
                        ),
                        code_vmem_size,
                    ),
                    rt::literal(b" bytes\0"),
                );
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Allocate initial wasm code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: array::<i8, 73>::data_mut(
                            &mut FormattedString::<TupleI8ArrayI8Usize_8>::print_to_array(&raw const oom_detail),
                        ),
                    },
                );
            }
            code_space_region = *VirtualMemory::region(code_space);
        }
        let mut ret_ = <shared_ptr<NativeModule>>::new();
        let _ret = rt::guard(&raw mut ret_);
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, VirtualMemory);
            let p = rt::operator_new(size_of::<NativeModule>()) as *mut NativeModule;
            CompileTimeImports::construct_move(t.p(), compile_imports);
            NativeModule::construct(
                p,
                enabled_features,
                detected_features,
                t.live(),
                {
                    VirtualMemory::construct_move(t_2.p(), code_space);
                    t_2.live()
                },
                shared_ptr::<WasmModule, *const WasmModule>::new_move(&raw mut module),
                &raw mut ret_,
            );
        }
        // The constructor initialized the shared_ptr.
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(
                c"New NativeModule %p: Mem: 0x%lx,+%zu\n".as_ptr(),
                rt::va!(ret_.get(), code_space_region.begin(), code_space_region.size()),
            );
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).native_modules_mutex));
        MapUsizePairUsize::insert_pair(
            &raw mut (*this).lookup_map,
            &mut make_pair::<usize, pair<usize, *mut NativeModule>>(
                code_space_region.begin(),
                make_pair::<usize, *mut NativeModule>(code_space_region.end(), ret_.get()),
            ),
        );
        core::mem::forget(_ret);
        ret_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewNativeModuleClosure {
    pub code_space: *mut VirtualMemory,
    pub this_: *mut WasmCodeManager,
    pub code_vmem_size: *mut usize,
}

impl NewNativeModuleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::assign_move((*this).code_space, {
                WasmCodeManager::try_allocate(t.p(), (*this).this_, *(*this).code_vmem_size);
                t.live()
            });
        }
        VirtualMemory::is_reserved((*this).code_space)
    }
}

rt::forward!(NewNativeModuleClosure as Call<*const NewNativeModuleClosure, bool>: call(this: *const Self) -> bool = Self::call);

impl NativeModule {
    /// Sample the current code size of this modules to the given counters.
    pub unsafe fn sample_code_size(this: *const Self, counters: *mut Counters) {
        let code_size = WasmCodeAllocator::committed_code_space(&raw const (*this).code_allocator);
        let code_size_mb = (code_size / MB as usize) as i32;
        Histogram::add_sample(Counters::wasm_module_code_size_mb(counters), code_size_mb);
        let code_size_kb = (code_size / KB as usize) as i32;
        Histogram::add_sample(Counters::wasm_module_code_size_kb(counters), code_size_kb);
        // Record the size of metadata.
        let metadata_histogram = Counters::wasm_module_metadata_size_kb(counters);
        if Histogram::enabled(metadata_histogram) {
            // TODO(349610478): estimate_current_memory_consumption() acquires a large
            // amount of locks per NativeModule. This estimation is run on every
            // mark-compact GC. Reconsider whether this should be run less frequently.
            // (Probably incomplete) list of locks acquired:
            // - TypeFeedbackStorage::mutex
            // - LazilyGeneratedNames::mutex
            // - CompilationStateImpl::mutex
            // - CompilationUnitQueues::queues_mutex
            //   - per queue: QueueImpl::mutex
            // - BigUnitsQueue::mutex
            // - WasmImportWrapperCache::mutex
            // - NativeModule::allocation_mutex
            // - LazilyGeneratedNames::mutex
            // - DebugInfoImpl::debug_side_tables_mutex
            // - DebugInfoImpl::mutex
            let metadata_size_kb = (Self::estimate_current_memory_consumption(this) / KB as usize) as i32;
            Histogram::add_sample(metadata_histogram, metadata_size_kb);
        }
        // If this is a wasm module of >= 2MB, also sample the freed code size,
        // absolute and relative. Small modules are unlikely to trigger GC anyway.
        let generated_size = WasmCodeAllocator::generated_code_size(&raw const (*this).code_allocator);
        if generated_size >= (2 * MB) as usize {
            let freed_size = WasmCodeAllocator::freed_code_size(&raw const (*this).code_allocator);
            let freed_percent = (100usize.wrapping_mul(freed_size) / generated_size) as i32;
            Histogram::add_sample(Counters::wasm_module_freed_code_size_percent(counters), freed_percent);
        }
    }

    pub unsafe fn add_compiled_code(this: *mut Self, result: *mut WasmCompilationResult) -> UnpublishedWasmCode {
        rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, code = Self::add_compiled_code_vector(this, Vector::<WasmCompilationResult>::with_data(result, 1)));
        UnpublishedWasmCode::new_move(vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::index_mut(code, 0))
    }

    pub unsafe fn add_compiled_code_vector(
        ret: *mut vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>,
        this: *mut Self,
        mut results: Vector<WasmCompilationResult>,
    ) {
        *ret = vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::new();
        let _generated_code = rt::guard(ret);
        vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::reserve_2(ret, results.size());
        // First, allocate code space for all the results.
        // Never add more than half of a code space at once. This leaves some space
        // for jump tables and other overhead. We could use {overhead_per_code_space},
        // but that's only an approximation, so we are conservative here and never use
        // more than half a code space.
        let max_code_batch_size = (V8_FLAGS.wasm_max_code_space_size_mb.to_u32().wrapping_mul(MB as u32) / 2) as usize;
        let mut total_code_space: usize = 0;
        for result in rt::each(results.begin(), results.end()) {
            let new_code_space = round_up_i32::<{ -64 }, 64>((*result).code_desc.instr_size) as usize;
            if total_code_space.wrapping_add(new_code_space) > max_code_batch_size {
                // Split off the first part of the {results} vector and process it
                // separately. This method then continues with the rest.
                let split_point = rt::ptr_diff(result, results.begin()) as usize;
                if split_point == 0 {
                    // Fuzzers sometimes hit this by reducing --wasm-max-code-sapce-size-mb
                    // to an unreasonably small value. Make this an OOM to avoid getting a
                    // CHECK failure in this case.
                    if V8_FLAGS.wasm_max_code_space_size_mb.to_u32() < DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB / 10 {
                        let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 28]>>>::shl::<u32>(
                            &FormattedString::<tuple_0>::shl_i8::<28>(
                                &FormattedString::<tuple_0>::new(),
                                rt::literal(b"--wasm-max-code-space-size=\0"),
                            ),
                            V8_FLAGS.wasm_max_code_space_size_mb.value(),
                        );
                        V8::fatal_process_out_of_memory(
                            std::ptr::null_mut::<Isolate>(),
                            c"A single code object needs more than half of the codespace size".as_ptr(),
                            &OOMDetails {
                                is_heap_oom: false,
                                detail: array::<i8, 38>::data_mut(
                                    &mut FormattedString::<TupleI8ArrayU32_2>::print_to_array(&raw const oom_detail),
                                ),
                            },
                        );
                    } else {
                        // Otherwise make this a CHECK failure so we see if this is happening
                        // in the wild or in tests.
                        fatal!(c"A single code object needs more than half of the code space size");
                    }
                }
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, first_results = Self::add_compiled_code_vector(this, results.sub_vector(0, split_point)));
                vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::insert_copy_with_last_move_iterator(
                    ret,
                    __wrap_iter::<*const UnpublishedWasmCode>::from_ptr(vector::<
                        UnpublishedWasmCode,
                        allocator<UnpublishedWasmCode>,
                    >::end_mut(ret)),
                    make_move_iterator::<UnpublishedWasmCode>(vector::<
                        UnpublishedWasmCode,
                        allocator<UnpublishedWasmCode>,
                    >::begin_mut(first_results)),
                    make_move_iterator::<UnpublishedWasmCode>(vector::<
                        UnpublishedWasmCode,
                        allocator<UnpublishedWasmCode>,
                    >::end_mut(first_results)),
                );
                // Continue processing the rest of the vector. This change to the
                // {results} vector does not invalidate iterators (which are just
                // pointers). In particular, the end pointer stays the same.
                Vector::<WasmCompilationResult>::add_assign(&raw mut results, split_point);
                total_code_space = 0;
            }
            total_code_space = total_code_space.wrapping_add(new_code_space);
        }
        let mut code_space: Vector<u8>;
        let jump_tables: JumpTablesRef;
        {
            let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
            code_space = WasmCodeAllocator::allocate_for_code(&raw mut (*this).code_allocator, this, total_code_space);
            // Lookup the jump tables to use once, then use for all code objects.
            jump_tables = Self::find_jump_tables_for_region_locked(this, address_region_of(code_space));
        }
        // If we happen to have a {total_code_space} which is bigger than
        // {kMaxCodeSpaceSize}, we would not find valid jump tables for the whole
        // region. If this ever happens, we need to handle this case (by splitting the
        // {results} vector in smaller chunks).
        check!(jump_tables.is_valid(), c"jump_tables.is_valid()");
        rt::scoped!(vector<usize, allocator<usize>>, sizes = vector::<usize, allocator<usize>>::new());
        for result in rt::each(results.begin(), results.end()) {
            vector::<usize, allocator<usize>>::emplace_back_i32(
                &raw mut sizes,
                round_up_i32::<{ -64 }, 64>((*result).code_desc.instr_size),
            );
        }
        ThreadIsolation::register_jit_allocations(
            code_space.begin() as usize,
            &raw const sizes,
            JitAllocationType::WasmCode,
        );
        // Now copy the generated code into the code space and relocate it.
        for result in rt::each(results.begin(), results.end()) {
            let code_size = round_up_i32::<{ -64 }, 64>((*result).code_desc.instr_size) as usize;
            let this_code_space = code_space.sub_vector(0, code_size);
            Vector::<u8>::add_assign(&raw mut code_space, code_size);
            vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::emplace_back_wasm_code(
                ret,
                &mut rt::scoped(Self::add_code_with_code_space(
                    this,
                    (*result).func_index,
                    &raw const (*result).code_desc,
                    (*result).frame_slot_count as i32,
                    (*result).ool_spill_count as i32,
                    (*result).tagged_parameter_slots,
                    ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(
                        &raw const (*result).trapping_instructions_data,
                    )),
                    ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).source_positions)),
                    ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).inlining_positions)),
                    ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).deopt_data)),
                    get_code_kind(result),
                    (*result).result_tier,
                    (*result).for_debugging,
                    ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).effect_handlers)),
                    (*result).frame_has_feedback_slot,
                    this_code_space,
                    &raw const jump_tables,
                ))
                .0,
                &raw mut (*result).assumptions,
            );
        }
        // Check that we added the expected amount of code objects, even if we split
        // the {results} vector.
        core::mem::forget(_generated_code);
    }

    /// Set a new debugging state, but don't trigger any recompilation;
    /// recompilation happens lazily.
    pub unsafe fn set_debug_state(this: *mut Self, new_debug_state: DebugState) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        (*this).debug_state = new_debug_state;
    }
}

pub unsafe fn should_remove_code(code: *mut WasmCode, filter: RemoveFilter) -> bool {
    if matches!(filter, RemoveFilter::RemoveDebugCode)
        && matches!(WasmCode::for_debugging(code), ForDebugging::NotForDebugging)
    {
        return false;
    }
    if matches!(filter, RemoveFilter::RemoveNonDebugCode)
        && !matches!(WasmCode::for_debugging(code), ForDebugging::NotForDebugging)
    {
        return false;
    }
    if matches!(filter, RemoveFilter::RemoveLiftoffCode) && !WasmCode::is_liftoff(code) {
        return false;
    }
    if matches!(filter, RemoveFilter::RemoveTurbofanCode) && !WasmCode::is_turbofan(code) {
        return false;
    }
    true
}

impl NativeModule {
    /// Remove all compiled code based on the `filter` from the {NativeModule} and
    /// replace it with {compile_lazy} builtins.
    pub unsafe fn remove_compiled_code(this: *mut Self, filter: RemoveFilter) {
        let num_imports = (*(*this).module.arrow()).num_imported_functions;
        let num_functions = (*(*this).module.arrow()).num_declared_functions;
        {
            let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
            for i in 0..num_functions {
                let code = *(*this).code_table.index(i as usize);
                if !code.is_null() && should_remove_code(code, filter) {
                    *(*this).code_table.index(i as usize) = std::ptr::null_mut::<WasmCode>();
                    // Add the code to the {WasmCodeRefScope}, so the ref count cannot drop
                    // to zero here. It might in the {WasmCodeRefScope} destructor, though.
                    WasmCodeRefScope::add_ref(code);
                    WasmCode::dec_ref_on_live_code(code);
                    let func_index = i.wrapping_add(num_imports);
                    Self::use_lazy_stub_locked(this, func_index);
                }
            }
            // To avoid lock order inversion, release the {allocation_mutex} before
            // acquiring the {type_feedback.mutex} inside {AllowAnother...} below.
        }
        // When resuming optimized execution after a debugging session ends, or when
        // discarding optimized code that made outdated assumptions, allow another
        // tier-up task to get scheduled.
        if matches!(filter, RemoveFilter::RemoveDebugCode | RemoveFilter::RemoveTurbofanCode) {
            CompilationState::allow_another_top_tier_job_for_all_functions((*this).compilation_state.arrow());
        }
    }

    /// Returns the code size of all Liftoff compiled functions.
    pub unsafe fn sum_liftoff_code_size_for_testing(this: *const Self) -> usize {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        let num_functions = (*(*this).module.arrow()).num_declared_functions;
        let mut codesize_liftoff: usize = 0;
        for i in 0..num_functions {
            let code = *(*this).code_table.index(i as usize);
            if !code.is_null() && WasmCode::is_liftoff(code) {
                codesize_liftoff = codesize_liftoff.wrapping_add(WasmCode::instructions_size(code));
            }
        }
        codesize_liftoff
    }

    /// Free a set of functions of this module. Uncommits whole pages if possible.
    /// The given vector must be ordered by the instruction start address, and all
    /// {WasmCode} objects must not be used any more.
    /// Should only be called via {WasmEngine::free_dead_code}, so the engine can do
    /// its accounting.
    pub unsafe fn free_code(this: *mut Self, codes: ConstVector<*mut WasmCode>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        // Free the code space.
        WasmCodeAllocator::free_code(&raw mut (*this).code_allocator, codes);
        if !VectorWasmCode::empty(&raw const (*this).new_owned_code) {
            Self::transfer_new_owned_code_locked(this);
        }
        let debug_info = (*this).debug_info.get();
        // Free the {WasmCode} objects. This will also unregister trap handler data.
        for code in rt::values(codes.begin(), codes.end()) {
            MapWasmCodeUniquePtr::erase_k_2(&raw mut (*this).owned_code, &WasmCode::instruction_start(code));
        }
        // Remove debug side tables for all removed code objects, after releasing our
        // lock. This is to avoid lock order inversion.
        if !debug_info.is_null() {
            DebugInfo::remove_debug_side_tables(debug_info, codes);
        }
    }

    /// Retrieve the number of separately reserved code spaces for this module.
    pub unsafe fn get_number_of_code_spaces_for_testing(this: *const Self) -> usize {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        WasmCodeAllocator::get_num_code_spaces(&raw const (*this).code_allocator)
    }

    /// Check whether there is DebugInfo for this NativeModule.
    pub unsafe fn has_debug_info(this: *const Self) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
        !eq_unique_ptr::<DebugInfo, default_delete<DebugInfo>>((*this).debug_info, std::ptr::null_mut::<rt::c_void>())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Get or create the debug info for this NativeModule.
    pub unsafe fn get_debug_info(this: *mut Self) -> *mut DebugInfo {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        if !(*this).debug_info.to_bool() {
            unique_ptr::<DebugInfo, default_delete<DebugInfo>>::assign_move_unique_ptr(
                &raw mut (*this).debug_info,
                &mut rt::scoped(make_unique_4::<*mut Self, DebugInfo>(this)).0,
            );
        }
        (*this).debug_info.get()
    }

    /// Get or create the NamesProvider. Requires {has_wire_bytes()}.
    pub unsafe fn get_names_provider(this: *mut Self) -> *mut NamesProvider {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        if !(*this).names_provider.to_bool() {
            unique_ptr::<NamesProvider, default_delete<NamesProvider>>::assign_move_unique_ptr(
                &raw mut (*this).names_provider,
                &mut rt::scoped(make_unique_names_provider((*this).module.get(), Self::wire_bytes(this))).0,
            );
        }
        (*this).names_provider.get()
    }

    /// Returns an approximation of current off-heap memory used by this module.
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        rt::scoped!(shared_ptr<UniqueArray<u8, *const u8>>, wire_bytes = atomic_load(&raw const (*this).wire_bytes));
        let wire_bytes_size: usize =
            if wire_bytes.to_bool() { UniqueArray::<u8, *const u8>::size(wire_bytes.arrow()) } else { 0 };
        // If wire bytes have not been set yet, a streaming decoder may still be
        // mutating {module}; wait until decoding finishes before reading it.
        if wire_bytes_size > 0 {
            result = result.wrapping_add(WasmModule::estimate_current_memory_consumption((*this).module.arrow()));
            result = result.wrapping_add(wire_bytes_size);
        }
        result = result
            .wrapping_add(CompilationState::estimate_current_memory_consumption((*this).compilation_state.arrow()));
        // For {tiering_budgets}.
        result = result.wrapping_add((*(*this).module.arrow()).num_declared_functions as usize * size_of::<u32>());
        let external_storage = string::capacity::<{ string::MIN_CAP }>(CompileTimeImports::constants_module(
            &raw const (*this).compile_imports,
        ));
        // This is an approximation: the actual number of inline-stored characters
        // is a little less than the result of `sizeof`.
        if external_storage > size_of::<string>() {
            result = result.wrapping_add(external_storage);
        }
        // For fast api call targets.
        result = result.wrapping_add(
            (*(*this).module.arrow()).num_imported_functions as usize
                * (size_of::<atomic<usize, AtomicBaseTrue<usize>>>() + size_of::<*mut CFunctionInfo>()),
        );
        let debug_info: *mut DebugInfo;
        {
            let _lock = rt::scoped(RecursiveMutexGuard::new(&raw mut (*(this as *mut Self)).allocation_mutex));
            result = result.wrapping_add(content_size_map::<usize, unique_ptr<WasmCode, default_delete<WasmCode>>>(
                &raw const (*(this as *mut Self)).owned_code,
            ));
            let mut begin = MapWasmCodeUniquePtr::begin_mut(&raw mut (*(this as *mut Self)).owned_code);
            let end = MapWasmCodeUniquePtr::end_mut(&raw mut (*(this as *mut Self)).owned_code);
            while ne::<
                usize,
                unique_ptr<WasmCode, default_delete<WasmCode>>,
                __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>,
            >(begin, end)
            {
                let parts = MapIteratorWasmCodeUniquePtr::deref(&raw const begin);
                let unique_code_ptr = &raw mut (*parts).second;
                result = result.wrapping_add(WasmCode::estimate_current_memory_consumption((*unique_code_ptr).arrow()));
                MapIteratorWasmCodeUniquePtr::inc(&raw mut begin);
            }
            result = result.wrapping_add(content_size::<unique_ptr<WasmCode, default_delete<WasmCode>>>(
                &raw const (*(this as *mut Self)).new_owned_code,
            ));
            for code in rt::each(
                VectorWasmCode::begin_mut(&raw mut (*(this as *mut Self)).new_owned_code).__i,
                VectorWasmCode::end_mut(&raw mut (*(this as *mut Self)).new_owned_code).__i,
            ) {
                result = result.wrapping_add(WasmCode::estimate_current_memory_consumption((*code).arrow()));
            }
            // For {code_table}.
            result = result
                .wrapping_add((*(*this).module.arrow()).num_declared_functions as usize * size_of::<*mut rt::c_void>());
            result = result.wrapping_add(content_size::<CodeSpaceData>(&raw const (*this).code_space_data));
            debug_info = (*this).debug_info.get();
            if (*this).source_map.to_bool() {
                result = result
                    .wrapping_add(WasmModuleSourceMap::estimate_current_memory_consumption((*this).source_map.arrow()));
            }
            if (*this).names_provider.to_bool() {
                result = result
                    .wrapping_add(NamesProvider::estimate_current_memory_consumption((*this).names_provider.arrow()));
            }
        }
        result = result.wrapping_add(
            DelayedCounterUpdates::estimate_current_memory_consumption(&raw const (*this).counter_updates)
                .wrapping_sub(size_of::<DelayedCounterUpdates>()),
        );
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).stack_wrapper_mutex));
            result = result.wrapping_add(content_size_unordered_set::<
                shared_ptr<WasmWrapperHandle>,
                HashSharedPtr<shared_ptr<WasmWrapperHandle>>,
            >(&raw const (*this).stack_entry_wrappers));
            let mut begin = UnorderedSetWasmWrapperHandle::begin(&raw const (*this).stack_entry_wrappers);
            let end = UnorderedSetWasmWrapperHandle::end(&raw const (*this).stack_entry_wrappers);
            while ne_hash_const_iterator::<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>(begin, end) {
                let wrapper = begin.deref();
                result = result.wrapping_add(WasmCode::estimate_current_memory_consumption(WasmWrapperHandle::code(
                    (*wrapper).arrow(),
                )));
                HashConstIteratorWasmWrapperHandle::inc(&raw mut begin);
            }
        }
        // We cannot hold the `allocation_mutex` while calling
        // `debug_info->estimate_current_memory_consumption`, as we would run into a
        // lock-order-inversion when acquiring the `mutex`. The reverse order happens
        // when calling `WasmScript::set_break_point_for_function`.
        if !debug_info.is_null() {
            result = result.wrapping_add(DebugInfo::estimate_current_memory_consumption(debug_info));
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_bool() {
            print_f(c"NativeModule wire bytes: %zu\n".as_ptr(), rt::va!(wire_bytes_size));
            print_f(c"NativeModule: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    /// Print the current memory consumption estimate to standard output.
    pub unsafe fn print_current_memory_consumption_estimate(this: *const Self) {
        print_f(
            c"Off-heap memory size of NativeModule: %zu\n".as_ptr(),
            rt::va!(Self::estimate_current_memory_consumption(this)),
        );
    }
}

impl WasmCodeManager {
    pub unsafe fn free_native_module(this: *mut Self, owned_code_space: Vector<VirtualMemory>, committed_size: usize) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).native_modules_mutex));
        for code_space in rt::each(owned_code_space.begin(), owned_code_space.end()) {
            if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
                print_f(
                    c"VMem Release: 0x%lx:0x%lx (%zu)\n".as_ptr(),
                    rt::va!(
                        VirtualMemory::address(code_space),
                        VirtualMemory::end(code_space),
                        VirtualMemory::size(code_space)
                    ),
                );
            }
            MapUsizePairUsize::erase_k::<allocator<TreeNodeUsizePairUsize>>(
                &raw mut (*this).lookup_map,
                &VirtualMemory::address(code_space),
            );
            ThreadIsolation::unregister_jit_page(VirtualMemory::address(code_space), VirtualMemory::size(code_space));
            VirtualMemory::free(code_space);
        }
        AtomicBaseTrue::<usize>::fetch_sub(
            &raw mut (*this).total_committed_code_space.base,
            committed_size,
            MEMORY_ORDER_SEQ_CST,
        );
    }

    /// Returns the NativeModule that contains the given address. Note that the
    /// returned pointer is borrowed and not reference-counted. Callers MUST ensure
    /// that the target NativeModule is kept alive (e.g. by an active call stack,
    /// owning pointer, or WasmCodeRefScope).
    pub unsafe fn lookup_native_module(this: *const Self, pc: usize) -> *mut NativeModule {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).native_modules_mutex));
        if MapUsizePairUsize::empty(&raw const (*this).lookup_map) {
            return std::ptr::null_mut::<NativeModule>();
        }
        let mut iter = MapUsizePairUsize::upper_bound_usize(&raw const (*this).lookup_map, &raw const pc);
        if map::eq_tree_const_iterator::<usize, pair<usize, *mut NativeModule>, TreeNodeUsizePairUsize>(
            iter,
            MapUsizePairUsize::begin(&raw const (*this).lookup_map),
        ) {
            return std::ptr::null_mut::<NativeModule>();
        }
        __map_const_iterator::<TreeConstIteratorUsizeValueType>::dec(&raw mut iter);
        let region_start = (*__map_const_iterator::<TreeConstIteratorUsizeValueType>::arrow(&raw const iter)).first;
        let region_end =
            (*__map_const_iterator::<TreeConstIteratorUsizeValueType>::arrow(&raw const iter)).second.first;
        let candidate =
            (*__map_const_iterator::<TreeConstIteratorUsizeValueType>::arrow(&raw const iter)).second.second;
        if region_start <= pc && pc < region_end { candidate } else { std::ptr::null_mut::<NativeModule>() }
    }

    /// Non-cached version of lookup_code for contexts where no Isolate is available
    /// (e.g., in the disassembler). The caller must have an active
    /// WasmCodeRefScope. Returns a borrowed pointer.
    pub unsafe fn lookup_code(this: *const Self, pc: usize) -> *mut WasmCode {
        let candidate = Self::lookup_native_module(this, pc);
        if !candidate.is_null() {
            return NativeModule::lookup(candidate, pc);
        }
        let import_wrapper = <WasmWrapperCache<ImportWrapperCacheKey>>::lookup(
            get_wasm_import_wrapper_cache() as *const WasmWrapperCache<ImportWrapperCacheKey>,
            pc,
        );
        if !import_wrapper.is_null() {
            return import_wrapper;
        }
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::lookup(
            get_wasm_stack_entry_wrapper_cache()
                as *const WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
            pc,
        )
    }

    /// Returns the Wasm code that contains the given address. The result is cached
    /// in the given isolate's lookup cache. Note that the returned pointer is
    /// borrowed and not reference-counted. The {isolate} must not be nullptr.
    pub unsafe fn lookup_code_isolate(this: *const Self, isolate: *mut Isolate, pc: usize) -> *mut WasmCode {
        // Since NULL_ADDRESS is used as a sentinel value, we should not try
        // to look it up in the cache.
        if pc == NULL_ADDRESS {
            return std::ptr::null_mut::<WasmCode>();
        }
        (*WasmCodeLookupCache::get_cache_entry(Isolate::wasm_code_look_up_cache(isolate), pc)).code
    }

    /// The referenced {SafepointEntry} is owned by the cache. The next call
    /// to this function must be assumed to invalidate the reference.
    pub unsafe fn lookup_code_and_safepoint(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
    ) -> pair<*mut WasmCode, *mut SafepointEntry> {
        let entry = WasmCodeLookupCache::get_cache_entry(Isolate::wasm_code_look_up_cache(isolate), pc);
        let code = (*entry).code;
        // For trapping instructions we usually do not emit a safepoint because the
        // frame will be unwound anyway. The exception is debugging code, where the
        // frame might be inspected if "pause on exception" is set.
        // For those instructions, we thus need to explicitly return an empty
        // safepoint; using any previously registered safepoint can lead to crashes
        // when we try to visit spill slots that do not hold tagged values at this
        // point.
        // Evaluate this condition only on demand (the fast path does not need it).
        let expect_safepoint = move || -> bool {
            let is_trapping_instruction = WasmCode::is_trapping_instruction(
                code,
                pc.wrapping_sub(WasmFrameConstants::TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET as usize),
            );
            !is_trapping_instruction || !matches!(WasmCode::for_debugging(code), ForDebugging::NotForDebugging)
        };
        if !(*entry).safepoint_entry.base.is_initialized() && expect_safepoint() {
            rt::object!(table = SafepointTable::construct(code));
            SafepointEntry::copy_from(&raw mut (*entry).safepoint_entry, SafepointTable::find_entry(table, pc));
        }
        pair::with_u1(code, &raw mut (*entry).safepoint_entry)
    }

    pub unsafe fn flush_code_lookup_cache(this: *mut Self, isolate: *mut Isolate) {
        WasmCodeLookupCache::flush(Isolate::wasm_code_look_up_cache(isolate));
    }
}

rt::thread_local! { pub static CURRENT_CODE_REFS_SCOPE: *mut WasmCodeRefScope; }

impl WasmCodeRefScope {
    pub unsafe fn construct(this: *mut Self) {
        (*this).previous_scope = *CURRENT_CODE_REFS_SCOPE.p();
        (*this).code_ptrs = vector::<*mut WasmCode, allocator<*mut WasmCode>>::new();
        *CURRENT_CODE_REFS_SCOPE.p() = this;
    }

    pub unsafe fn destroy(this: *mut Self) {
        *CURRENT_CODE_REFS_SCOPE.p() = (*this).previous_scope;
        WasmCode::decrement_ref_count(
            vector_of::<vector<*mut WasmCode, allocator<*mut WasmCode>>, *mut WasmCode>(&raw mut (*this).code_ptrs)
                .to_wasm_code_ptr_vector(),
        );
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::destroy(&raw mut (*this).code_ptrs);
    }

    /// Register a {WasmCode} reference in the current {WasmCodeRefScope}. Fails if
    /// there is no current scope.
    pub unsafe fn add_ref(code: *mut WasmCode) {
        let current_scope = *CURRENT_CODE_REFS_SCOPE.p();
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(&raw mut (*current_scope).code_ptrs, code);
        WasmCode::inc_ref(code);
    }

    /// Same, but conditional:
    /// - if the {code} is marked as dying, do nothing, return nullptr.
    /// - otherwise add a ref and return {code}.
    pub unsafe fn add_ref_if_not_dying(code: *mut WasmCode) -> *mut WasmCode {
        let current_scope = *CURRENT_CODE_REFS_SCOPE.p();
        if !WasmCode::inc_ref_if_not_dying(code) {
            return std::ptr::null_mut::<WasmCode>();
        }
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(&raw mut (*current_scope).code_ptrs, code);
        code
    }
}

impl WasmCodeLookupCache {
    pub unsafe fn flush(this: *mut Self) {
        for entry in rt::each_in(&raw mut (*this).cache) {
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                &raw mut (*entry).pc.base.base,
                NULL_ADDRESS,
                MEMORY_ORDER_RELEASE,
            );
        }
    }

    pub unsafe fn get_cache_entry(this: *mut Self, pc: usize) -> *mut CacheEntry {
        const {
            assert!(
                Self::WASM_CODE_LOOKUP_CACHE_SIZE > 0
                    && (Self::WASM_CODE_LOOKUP_CACHE_SIZE & (Self::WASM_CODE_LOOKUP_CACHE_SIZE - 1)) == 0
            )
        };
        let hash = compute_address_hash(pc);
        let index = hash & (Self::WASM_CODE_LOOKUP_CACHE_SIZE - 1) as u32;
        let entry = (&raw mut (*this).cache as *mut CacheEntry).offset(index as isize);
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*entry).pc.base.base,
            MEMORY_ORDER_ACQUIRE,
        ) != pc
        {
            // For WebAssembly frames we perform a lookup in the handler table.
            // This code ref scope is here to avoid a check failure when looking up
            // the code. It's not actually necessary to keep the code alive as it's
            // currently being executed.
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                &raw mut (*entry).pc.base.base,
                pc,
                MEMORY_ORDER_RELEASE,
            );
            (*entry).code = WasmCodeManager::lookup_code(get_wasm_code_manager(), pc);
            SafepointEntryBase::reset(&raw mut (*entry).safepoint_entry.base);
        }
        entry
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_code_manager.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
