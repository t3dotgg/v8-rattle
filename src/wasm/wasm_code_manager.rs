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
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PagePermissions};
use crate::include::v8_primitive::String;
use crate::lib::map;
use crate::lib::algorithm::{UnwrapIterImplWasmCode, fill_n, sort_with_comp_2};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin, end, eq_wrap_iter, make_move_iterator, ne_ptr___wrap_iter};
use crate::lib::map::{MapConstIteratorWasmCodeUniquePtr, MapU32U32, MapUsizePairUsize, MapWasmCodeUniquePtr, ne};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrArrayU32, allocator, default_delete, destroy, eq_unique_ptr,
    make_shared_with_arg, make_unique_with_n, make_unique_with_n_2, shared_ptr, unique_ptr,
};
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::SetAddressRegion;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeNodeU32U32, TreeNodeUsizePairUsize, __tree_node, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tuple::{
    TupleI8ArrayI8Usize_4, TupleI8ArrayI8Usize_5, TupleI8ArrayI8Usize_6, TupleI8ArrayI8Usize_7, TupleI8ArrayI8Usize_8,
    TupleI8ArrayU32_2, TupleI8ArrayUsizeFormattedStringPartI8Array_2, TupleI8ArrayUsizeFormattedStringPartI8Array_3,
    TupleI8ArrayUsizeFormattedStringPartI8Array_4, TupleI8ArrayUsizeFormattedStringPartI8Array_5,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4, TupleI8ArrayUsize_16, TupleI8ArrayUsize_17,
    TupleI8ArrayUsize_18, TupleI8ArrayUsize_19, TupleI8ArrayUsize_20, TupleI8ArrayUsize_21, get_mut_0, get_mut_1,
    get_mut_2_2, tuple, tuple_0,
};
use crate::lib::unordered_map::UnorderedMapWasmCode;
use crate::lib::unordered_set::UnorderedSetWasmWrapperHandle;
use crate::lib::utility::{PairUsizeConstWasmCode, PairWasmCodeVector, __integer_sequence_2, make_pair, pair};
use crate::lib::vector::{VectorWasmCode, vector};
use crate::opaque::ValueTypeWasmCode;
use crate::src::base::macros;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_7, BitField};
use crate::src::base::iterator::reversed_vector;
use crate::src::base::logging::{check, check_eq_2, check_le, fatal, fatal_no_security_impact, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_i32, round_up_usize};
use crate::src::base::platform::memory::free;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::string_format::FormattedString;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::eq;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of, vector_of_with_size};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, RelocInfoMode, WritableRelocIterator};
use crate::src::codegen::safepoint_table::{SafepointEntry, SafepointTable};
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
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_address_region, cmp_eq_impl_lhs_thread_id};
use crate::src::copies::base::macros::round_up;
use crate::src::copies::base::small_vector::INLINE_SIZE_1;
use crate::src::copies::lib::algorithm::binary_search;
use crate::src::copies::lib::memory::{
    SharedPtrSharedPtrDefaultDeleteArray, atomic_load, atomic_store, make_unique_debug_info,
    make_unique_names_provider, make_unique_wasm_module_source_map,
};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::debug::debug_interface::{DisassemblyCollector, disassemble};
use crate::src::execution::frame_constants::WasmFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::tasks::operations_barrier::OperationsBarrierToken;
use crate::src::trap_handler::handler_outside::{register_handler_data, release_handler_data};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation;
use crate::src::utils::allocation::{VirtualMemory, alloc_zero_filled, get_platform_page_allocator, set_permissions};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{compute_address_hash, printf};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::compilation_environment::{CompilationState, WireBytesStorage};
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationResult, WasmCompilationResultKind};
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::wasm::module_compiler::initial_tiering_budget;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::pgo::dump_profile_to_file;
use crate::src::wasm::std_object_sizes::{content_size, content_size_map, content_size_unordered_set};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{
    get_wasm_code_manager, get_wasm_engine, get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_FUNCTION_PARAMS;
use crate::src::wasm::wasm_module::{
    ModuleWireBytes, WasmDebugSymbolsType, WasmModule, WireBytesRef, declared_function_index, jump_table_offset,
};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapU32WasmCodePointer};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::address_region::StartAddressLess;
#[cfg(feature = "dchecks")]
use crate::{
    src::base::macros::is_aligned, src::copies::base::macros::is_aligned_usize_isize,
    src::objects::oddball_predicates::is_undefined_object, src::utils::allocation::commit_page_size,
};

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiData {
    pub target: atomic<usize, __atomic_base<usize>>,
    pub signature: AtomicPtr<Ptr<MachineSignature>>,
}

impl FastApiData {
    #[inline]
    pub unsafe fn new() -> Self { Self { target: atomic::new(), signature: AtomicPtr::new() } }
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
    pub unsafe fn destroy(&self) { self.regions.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) { self.regions.construct(); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_region(&self, region: AddressRegion) {
        self.regions.construct_with_il(initializer_list::of(&[region]), rt::zeroed!(StartAddressLess));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.regions.empty() }

    #[inline]
    pub unsafe fn regions(&self) -> Ptr<SetAddressRegion> { self.regions.p() }
}

impl rt::Destroy for DisjointAllocationPool {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisjointAllocationPool) { DisjointAllocationPool::destroy(&*this) }
}

pub const INVALID_WASM_CODE_POINTER: WasmCodePointer = WasmCodePointer { value: u32::MAX };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCode {
    pub native_module: Ptr<NativeModule>,
    pub instructions: Ptr<u8>,
    pub signature_hash: usize,
    /// {meta_data} contains several byte vectors concatenated into one:
    ///  - trapping instructions data of size {trapping_instructions_size}
    ///  - relocation info of size {reloc_info_size}
    ///  - source positions of size {source_positions_size}
    ///  - deopt data of size {deopt_data_size}
    /// Note that the trapping instructions come first to ensure alignment.
    pub meta_data: UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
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
    pub ref_count_bitfield: atomic<u32, __atomic_base<u32>>,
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
    pub unsafe fn instructions(&self) -> Vector<u8> {
        vector_of_with_size(self.instructions, self.instructions_size as usize)
    }

    #[inline]
    pub unsafe fn instruction_start(&self) -> usize { self.instructions.raw() as usize }

    #[inline]
    pub unsafe fn instructions_size(&self) -> usize { self.instructions_size as usize }

    #[inline]
    pub unsafe fn reloc_info(&self) -> Vector<u8> {
        Vector::with_data(self.trapping_instructions_data().end(), self.reloc_info_size as usize)
    }

    #[inline]
    pub unsafe fn source_positions(&self) -> Vector<u8> {
        Vector::with_data(self.reloc_info().end(), self.source_positions_size as usize)
    }

    #[inline]
    pub unsafe fn inlining_positions(&self) -> Vector<u8> {
        Vector::with_data(self.source_positions().end(), self.inlining_positions_size as usize)
    }

    #[inline]
    pub unsafe fn deopt_data(&self) -> Vector<u8> {
        Vector::with_data(self.inlining_positions().end(), self.deopt_data_size as usize)
    }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }

    /// Anonymous functions are functions that don't carry an index.
    #[inline]
    pub unsafe fn is_anonymous(&self) -> bool { self.index == ANONYMOUS_FUNC_INDEX }

    #[inline]
    pub unsafe fn kind(&self) -> WasmCodeKind { BitField::<WasmCodeKind, 0, 3, u8>::decode(self.flags) }

    #[inline]
    pub unsafe fn native_module(&self) -> Ptr<NativeModule> { self.native_module }

    #[inline]
    pub unsafe fn tier(&self) -> ExecutionTier {
        BitField::<ExecutionTier, 3, 2, u8>::decode::<
            { BitField::<ExecutionTier, 3, 2, u8>::MASK_EXECUTION_TIER },
            { BIT_FIELD_SHIFT_3 },
        >(self.flags)
    }

    #[inline]
    pub unsafe fn constant_pool_offset(&self) -> i32 { self.constant_pool_offset }

    #[inline]
    pub unsafe fn safepoint_table_offset(&self) -> i32 { self.safepoint_table_offset }

    #[inline]
    pub unsafe fn handler_table_offset(&self) -> i32 { self.handler_table_offset }

    #[inline]
    pub unsafe fn code_comments_offset(&self) -> i32 { self.code_comments_offset }

    #[inline]
    pub unsafe fn jump_table_info_offset(&self) -> i32 { self.jump_table_info_offset }

    #[inline]
    pub unsafe fn unpadded_binary_size(&self) -> i32 { self.unpadded_binary_size }

    #[inline]
    pub unsafe fn stack_slots(&self) -> i32 { self.stack_slots }

    #[inline]
    pub unsafe fn ool_spills(&self) -> i32 { self.ool_spills }

    #[inline]
    pub unsafe fn signature_hash(&self) -> usize { self.signature_hash }

    #[inline]
    pub unsafe fn first_tagged_parameter_slot(&self) -> u16 { (self.tagged_parameter_slots >> 16) as u16 }

    #[inline]
    pub unsafe fn num_tagged_parameter_slots(&self) -> u16 { (self.tagged_parameter_slots & 0xFFFF) as u16 }

    #[inline]
    pub unsafe fn raw_tagged_parameter_slots_for_serialization(&self) -> u32 { self.tagged_parameter_slots }

    #[inline]
    pub unsafe fn is_liftoff(&self) -> bool { matches!(self.tier(), ExecutionTier::Liftoff) }

    #[inline]
    pub unsafe fn is_turbofan(&self) -> bool { matches!(self.tier(), ExecutionTier::Turbofan) }

    #[inline]
    pub unsafe fn contains(&self, pc: usize) -> bool {
        self.instructions.raw() as usize <= pc
            && pc < self.instructions.offset(self.instructions_size as isize).raw() as usize
    }

    /// Only Liftoff code that was generated for debugging can be inspected
    /// (otherwise debug side table positions would not match up).
    #[inline]
    pub unsafe fn is_inspectable(&self) -> bool {
        self.is_liftoff() && !matches!(self.for_debugging(), ForDebugging::NotForDebugging)
    }

    #[inline]
    pub unsafe fn trapping_instructions_data(&self) -> Vector<u8> {
        Vector::with_data(self.meta_data.get(), self.trapping_instructions_size as usize)
    }

    #[inline]
    pub unsafe fn trapping_instructions(&self) -> Vector<TrappingInstructionData> {
        Vector::cast_const(self.trapping_instructions_data())
    }

    #[inline]
    pub unsafe fn effect_handlers(&self) -> Vector<u8> {
        Vector::with_data(self.deopt_data().end(), self.effect_handlers_size as usize)
    }

    #[inline]
    pub unsafe fn inc_ref(&self) {
        self.ref_count_bitfield.fetch_add(1, MEMORY_ORDER_ACQ_REL);
        // DCHECK_LE(1, refcount(old_field));
        // DCHECK_GT(MAX_INT, refcount(old_field));
    }

    /// Returns true if the refcount was incremented, false if {this->is_dying()}.
    #[inline]
    pub unsafe fn inc_ref_if_not_dying(&self) -> bool {
        let mut old_field = self.ref_count_bitfield.load(MEMORY_ORDER_ACQUIRE);
        loop {
            if Self::is_dying_with_bit_field_value(old_field) {
                return false;
            }
            if self.ref_count_bitfield.compare_exchange_weak(
                old_field.p(),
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
    pub unsafe fn dec_ref(&self) -> bool {
        let mut old_field = self.ref_count_bitfield.load(MEMORY_ORDER_ACQUIRE);
        loop {
            rt::dcheck!(1 <= Self::refcount(old_field));
            if Self::refcount(old_field) == 1 {
                if Self::is_dying_with_bit_field_value(old_field) {
                    // The code was already on the path to deletion, only temporary
                    // C++ references to it are left. Decrement the refcount, and
                    // return true if it drops to zero.
                    return self.dec_ref_on_dead_code();
                }
                // Otherwise, the code enters the path to destruction now.
                if self.ref_count_bitfield.compare_exchange_weak(
                    old_field.p(),
                    old_field | Self::IS_DYING_MASK,
                    MEMORY_ORDER_ACQ_REL,
                ) {
                    // No other thread got in the way. Commit to the decision.
                    self.dec_ref_on_potentially_dead_code();
                    return false;
                }
                // Another thread interfered. Re-evaluate what to do.
                continue;
            }
            rt::dcheck!(1 < Self::refcount(old_field));
            if self.ref_count_bitfield.compare_exchange_weak(
                old_field.p(),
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
    pub unsafe fn dec_ref_on_live_code(&self) {
        self.ref_count_bitfield.fetch_sub(1, MEMORY_ORDER_ACQ_REL);
        // DCHECK_LE(2, refcount(old_bitfield_value));
    }

    /// Decrement the ref count on code that is known to be dead, even though there
    /// might still be C++ references. Returns whether this drops the last
    /// reference and the code needs to be freed.
    #[inline]
    pub unsafe fn dec_ref_on_dead_code(&self) -> bool {
        let old_bitfield_value = self.ref_count_bitfield.fetch_sub(1, MEMORY_ORDER_ACQ_REL);
        Self::refcount(old_bitfield_value) == 1
    }

    /// Returns whether this code was generated for debugging. If this returns
    /// {ForDebugging}, but {tier()} is not {kLiftoff}, then Liftoff compilation
    /// bailed out.
    #[inline]
    pub unsafe fn for_debugging(&self) -> ForDebugging { BitField::<ForDebugging, 5, 2, u8>::decode(self.flags) }

    #[inline]
    pub unsafe fn is_dying(&self) -> bool {
        Self::is_dying_with_bit_field_value(self.ref_count_bitfield.load(MEMORY_ORDER_ACQUIRE))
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
    pub unsafe fn frame_has_feedback_slot(&self) -> bool {
        BitField::<bool, 7, 1, u8>::decode::<{ BitField::<bool, 7, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        native_module: Ptr<NativeModule>,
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
        trapping_instructions_data: Vector<u8>,
        reloc_info: Vector<u8>,
        source_position_table: Vector<u8>,
        inlining_positions: Vector<u8>,
        deopt_data: Vector<u8>,
        kind: WasmCodeKind,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        signature_hash: usize,
        effect_handlers: Vector<u8>,
        frame_has_feedback_slot: bool,
    ) {
        self.m().native_module = native_module;
        self.m().instructions = instructions.begin();
        self.m().signature_hash = signature_hash;
        self.m().meta_data = self.concatenate_bytes(initializer_list::of(&[
            trapping_instructions_data,
            reloc_info,
            source_position_table,
            inlining_positions,
            deopt_data,
            effect_handlers,
        ]));
        self.m().instructions_size = instructions.size() as u32;
        self.m().reloc_info_size = reloc_info.size() as u32;
        self.m().source_positions_size = source_position_table.size() as u32;
        self.m().inlining_positions_size = inlining_positions.size() as u32;
        self.m().deopt_data_size = deopt_data.size() as u32;
        self.m().trapping_instructions_size = trapping_instructions_data.size() as u32;
        self.m().index = index;
        self.m().constant_pool_offset = constant_pool_offset;
        self.m().stack_slots = stack_slots;
        self.m().ool_spills = ool_spills;
        self.m().tagged_parameter_slots = tagged_parameter_slots;
        self.m().safepoint_table_offset = safepoint_table_offset;
        self.m().handler_table_offset = handler_table_offset;
        self.m().code_comments_offset = code_comments_offset;
        self.m().jump_table_info_offset = jump_table_info_offset;
        self.m().unpadded_binary_size = unpadded_binary_size;
        self.m().trap_handler_index = -1;
        self.m().effect_handlers_size = effect_handlers.size() as u32;
        self.m().flags = BitField::<WasmCodeKind, 0, 3, u8>::encode(kind)
            | BitField::<ExecutionTier, 3, 2, u8>::encode::<{ BIT_FIELD_SHIFT_3 }>(tier)
            | BitField::<ForDebugging, 5, 2, u8>::encode(for_debugging)
            | BitField::<bool, 7, 1, u8>::encode::<{ BIT_FIELD_SHIFT_7 }>(frame_has_feedback_slot);
        self.m().ref_count_bitfield = atomic::<u32, __atomic_base<u32>>::from_value(1);
        rt::dcheck!(safepoint_table_offset <= unpadded_binary_size);
        rt::dcheck!(handler_table_offset <= unpadded_binary_size);
        rt::dcheck!(code_comments_offset <= unpadded_binary_size);
        rt::dcheck!(constant_pool_offset <= unpadded_binary_size);
        rt::dcheck!(jump_table_info_offset <= unpadded_binary_size);
    }

    /// Code objects that have been registered with the global trap
    /// handler within this process, will have a {trap_handler_index} associated
    /// with them.
    #[inline]
    pub unsafe fn trap_handler_index(&self) -> i32 {
        check!(self.has_trap_handler_index(), c"has_trap_handler_index()");
        self.trap_handler_index
    }

    #[inline]
    pub unsafe fn set_trap_handler_index(&self, value: i32) {
        check!(!self.has_trap_handler_index(), c"!has_trap_handler_index()");
        self.m().trap_handler_index = value;
    }

    #[inline]
    pub unsafe fn has_trap_handler_index(&self) -> bool { self.trap_handler_index >= 0 }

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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            code: unique_ptr::new_move(other.code.p()),
            assumptions: unique_ptr::new_move(other.assumptions.p()),
            for_deopt: other.for_deopt,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.code.assign_move::<(), (), ()>(other.code.p());
        self.assumptions.assign_move::<(), (), ()>(other.assumptions.p());
        self.m().for_deopt = other.for_deopt;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.assumptions.destroy::<(), (), (), ()>();
        self.code.destroy::<(), (), (), ()>();
    }
}

rt::forward!(UnpublishedWasmCode as NewWithZone<Ptr<UnpublishedWasmCode>, false, (), (), (), false>: new(other: Ptr<UnpublishedWasmCode>) -> Self = Self::new_move);

pub static NO_ASSUMPTIONS: rt::Const<Ptr<AssumptionsJournal>> = rt::Const::new(Ptr::null());

impl rt::Destroy for UnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnpublishedWasmCode) { UnpublishedWasmCode::destroy(&*this) }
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
    pub committed_code_space: atomic<usize, __atomic_base<usize>>,
    pub generated_code_size: atomic<usize, __atomic_base<usize>>,
    pub freed_code_size: atomic<usize, __atomic_base<usize>>,
    pub counter_updates: Ptr<DelayedCounterUpdates>,
}

impl WasmCodeAllocator {
    #[inline]
    pub unsafe fn committed_code_space(&self) -> usize { self.committed_code_space.load(MEMORY_ORDER_ACQUIRE) }

    #[inline]
    pub unsafe fn generated_code_size(&self) -> usize { self.generated_code_size.load(MEMORY_ORDER_ACQUIRE) }

    #[inline]
    pub unsafe fn freed_code_size(&self) -> usize { self.freed_code_size.load(MEMORY_ORDER_ACQUIRE) }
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
    pub module: shared_ptr<WasmModule>,
    /// Wire bytes, held in a shared_ptr so they can be kept alive by the
    /// {WireBytesStorage}, held by background compile tasks.
    pub wire_bytes: shared_ptr<UniqueArray<u8>>,
    /// The first allocated jump table. Always used by external calls (from JS).
    /// Wasm calls might use one of the other jump tables stored in
    /// {code_space_data}.
    pub main_jump_table: Ptr<WasmCode>,
    /// The first allocated far jump table.
    pub main_far_jump_table: Ptr<WasmCode>,
    /// Lazy compile stub table, containing entries to jump to the
    /// {WasmCompileLazy} builtin, passing the function index.
    pub lazy_compile_table: Ptr<WasmCode>,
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
    pub code_table: UniquePtrArray<DefaultDeleteArray<[Ptr<WasmCode>; 0]>, Ptr<WasmCode>>,
    /// CodePointerTable handles for all declared functions. The entries are
    /// initialized to point to the lazy compile table and will later be updated to
    /// point to the compiled code.
    pub code_pointer_handles: UniquePtrArray<DefaultDeleteArray<[WasmCodePointer; 0]>, WasmCodePointer>,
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
    pub liftoff_bailout_count: atomic<usize, __atomic_base<usize>>,
    /// Whether the next instantiation should trigger repeated output of PGO data
    /// (if --wasm-pgo-to-file is enabled).
    pub should_pgo_data_be_written: AtomicBool,
    /// A lock-free quick-access flag to indicate whether code for this
    /// NativeModule might need to be logged in any isolate. This is updated by the
    /// {WasmEngine}, which keeps the source of truth. After checking this flag,
    /// you would typically call into {WasmEngine::log_code} which then checks
    /// (under a mutex) which isolate needs logging.
    pub log_code: AtomicBool,
    pub fast_api_data: shared_ptr<[FastApiData; 0], FastApiData>,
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
    pub jump_table: Ptr<WasmCode>,
    pub far_jump_table: Ptr<WasmCode>,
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
    pub unsafe fn jump_table_start(&self) -> usize {
        if !self.main_jump_table.is_null() { self.main_jump_table.instruction_start() } else { NULL_ADDRESS }
    }

    #[inline]
    pub unsafe fn compilation_state(&self) -> Ptr<CompilationState> { self.compilation_state.get() }

    #[inline]
    pub unsafe fn num_functions(&self) -> u32 {
        self.module.num_declared_functions.wrapping_add(self.module.num_imported_functions)
    }

    #[inline]
    pub unsafe fn num_imported_functions(&self) -> u32 { self.module.num_imported_functions }

    #[inline]
    pub unsafe fn num_declared_functions(&self) -> u32 { self.module.num_declared_functions }

    #[inline]
    pub unsafe fn set_lazy_compile_frozen(&self, frozen: bool) { self.m().lazy_compile_frozen = frozen; }

    #[inline]
    pub unsafe fn wire_bytes(&self) -> Vector<u8> {
        Vector::from_span(rt::scoped(atomic_load(self.wire_bytes.p())).0.as_span())
    }

    #[inline]
    pub unsafe fn module(&self) -> Ptr<WasmModule> { self.module.get() }

    #[inline]
    pub unsafe fn shared_module(&self) -> shared_ptr<WasmModule> { shared_ptr::new_copy(self.module) }

    #[inline]
    pub unsafe fn committed_code_space(&self) -> usize { self.code_allocator.committed_code_space() }

    #[inline]
    pub unsafe fn generated_code_size(&self) -> usize { self.code_allocator.generated_code_size() }

    #[inline]
    pub unsafe fn liftoff_bailout_count(&self) -> usize { self.liftoff_bailout_count.load(MEMORY_ORDER_RELAXED) }

    /// Scheduling a repeated task to write out PGO data is only
    /// needed once per module, not per instantiation.
    #[inline]
    pub unsafe fn should_pgo_data_be_written(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &self.should_pgo_data_be_written,
            false,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn has_wire_bytes(&self) -> bool {
        rt::scoped!(shared_ptr<UniqueArray<u8>>, wire_bytes = atomic_load(self.wire_bytes.p()));
        wire_bytes.to_bool() && !wire_bytes.empty()
    }

    #[inline]
    pub unsafe fn add_liftoff_bailout(&self) { self.liftoff_bailout_count.fetch_add(1, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn enabled_features(&self) -> WasmEnabledFeatures { self.enabled_features }

    #[inline]
    pub unsafe fn compile_imports(&self) -> Ptr<CompileTimeImports> { self.compile_imports.p() }

    /// Check whether this modules is in debug state.
    #[inline]
    pub unsafe fn is_in_debug_state(&self) -> DebugState {
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        self.debug_state
    }

    #[inline]
    pub unsafe fn tiering_budget_array(&self) -> Ptr<atomic<u32, __atomic_base<u32>>> { self.tiering_budgets.get() }

    #[inline]
    pub unsafe fn log_code(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.log_code, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn enable_code_logging(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.log_code, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn disable_code_logging(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.log_code, false, MEMORY_ORDER_RELAXED);
    }

    /// This function tries to set the fast API call target of function import
    /// `index`. If the call target has been set before with a different value,
    /// then this function returns false, and this import will be marked as not
    /// suitable for well-known imports, i.e. all existing compiled code of the
    /// module gets flushed, and future calls to this import will not use fast API
    /// calls.
    #[inline]
    pub unsafe fn try_set_fast_api_call_target(&self, func_index: i32, target: usize) -> bool {
        let mut old_val = self.fast_api_data.index(func_index as isize).target.load(MEMORY_ORDER_RELAXED);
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
        if self.fast_api_data.index(func_index as isize).target.compare_exchange_strong(
            old_val.p(),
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
    pub unsafe fn fast_api_data(&self) -> Ptr<shared_ptr<[FastApiData; 0], FastApiData>> { self.fast_api_data.p() }

    /// Stores the signature of the C++ call target of an imported web API
    /// function. The signature got copied from the `FunctionTemplateInfo` object
    /// of the web API function into the `signature_storage` of the `WasmModule` so
    /// that it stays alive as long as the `WasmModule` exists.
    #[inline]
    pub unsafe fn set_fast_api_signature(&self, func_index: i32, sig: Ptr<MachineSignature>) {
        self.fast_api_data.index(func_index as isize).signature.assign(sig);
    }

    #[inline]
    pub unsafe fn has_fast_api_signature(&self, index: i32) -> bool {
        !self.fast_api_data.index(index as isize).signature.to_value().is_null()
    }

    #[inline]
    pub unsafe fn coverage_data(&self) -> Ptr<shared_ptr<WasmModuleCoverageData>> { self.coverage_data.p() }

    #[inline]
    pub unsafe fn counter_updates(&self) -> Ptr<DelayedCounterUpdates> { self.counter_updates.p() }

    #[inline]
    pub unsafe fn register_stack_entry_wrapper(&self, mut wrapper: shared_ptr<WasmWrapperHandle>) {
        let _wrapper = rt::guard(wrapper.p());
        let _guard = rt::scoped(MutexGuard::from_mutex(self.stack_wrapper_mutex.p()));
        self.stack_entry_wrappers.insert_3(wrapper.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeManager {
    pub max_committed_code_space: usize,
    pub total_committed_code_space: atomic<usize, __atomic_base<usize>>,
    /// If the committed code space exceeds {critical_committed_code_space}, then
    /// we trigger a GC before creating the next module. This value is set to the
    /// currently committed space plus 50% of the available code space on creation
    /// and updated after each GC.
    pub critical_committed_code_space: atomic<usize, __atomic_base<usize>>,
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
    pub next_code_space_hint: atomic<usize, __atomic_base<usize>>,
}

impl WasmCodeManager {
    #[inline]
    pub unsafe fn committed_code_space(&self) -> usize { self.total_committed_code_space.load(MEMORY_ORDER_SEQ_CST) }
}

/// {WasmCodeRefScope}s form a perfect stack. New {WasmCode} pointers generated
/// by e.g. creating new code or looking up code by its address are added to the
/// top-most {WasmCodeRefScope}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeRefScope {
    pub previous_scope: Ptr<WasmCodeRefScope>,
    pub code_ptrs: vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
}

impl rt::Destroy for WasmCodeRefScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeRefScope) { WasmCodeRefScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeLookupCache {
    /// Whether any entry was ever filled. flush() is also called by the threads of
    /// other isolates, when a NativeModule dies.
    pub was_used: AtomicBool,
    pub cache: [CacheEntry; WasmCodeLookupCache::WASM_CODE_LOOKUP_CACHE_SIZE as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheEntry {
    pub pc: atomic<usize, __atomic_base<usize>>,
    pub code: Ptr<WasmCode>,
    pub safepoint_entry: SafepointEntry,
}

impl WasmCodeLookupCache {
    /// The memory is zero-filled for cache.
    #[inline]
    pub unsafe fn operator_new(size: usize) -> Ptr<rt::c_void> { alloc_zero_filled(size) }

    #[inline]
    pub unsafe fn operator_delete(memory: Ptr<rt::c_void>) { free(memory); }

    #[inline]
    pub unsafe fn construct(&self) { self.m().was_used = AtomicBool::from_value(false); }

    #[inline]
    pub unsafe fn destroy(&self) {
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.was_used, MEMORY_ORDER_RELAXED) {
            destroy(begin(self.cache.p()), end(self.cache.p()));
        }
    }
}

impl CacheEntry {
    #[inline]
    pub unsafe fn destroy(&self) { self.safepoint_entry.destroy(); }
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
    pub unsafe fn merge(&self, new_region: AddressRegion) -> AddressRegion {
        // Find the possible insertion position by identifying the first region whose
        // start address is not less than that of {new_region}. Since there cannot be
        // any overlap between regions, this also means that the start of {above} is
        // bigger or equal than the *end* of {new_region}.
        let above = self.regions.lower_bound(new_region.p());
        // DCHECK(above == regions.end() || above->begin() >= new_region.end());
        // Check whether to merge with {above}.
        if ne_tree_const_iterator(above, self.regions.end_mut()) && new_region.end() == above.begin() {
            let mut merged_region =
                AddressRegion::with_address(new_region.begin(), new_region.size().wrapping_add(above.size()));
            // DCHECK_EQ(merged_region.end(), above->end());
            // Check whether to also merge with the region below.
            if ne_tree_const_iterator(above, self.regions.begin_mut()) {
                let below = above;
                below.dec();
                if below.end() == new_region.begin() {
                    merged_region =
                        AddressRegion::with_address(below.begin(), below.size().wrapping_add(merged_region.size()));
                    self.regions.erase(below);
                }
            }
            let insert_pos = self.regions.erase(above);
            self.regions.insert_tree_const_iterator_copy(insert_pos, merged_region.p());
            return merged_region;
        }
        // No element below, and not adjavent to {above}: insert and done.
        if eq_tree_const_iterator(above, self.regions.begin_mut()) {
            self.regions.insert_tree_const_iterator_copy(above, new_region.p());
            return new_region;
        }
        let below = above;
        below.dec();
        // Consistency check:
        // DCHECK(above == regions.end() || below->end() < above->begin());
        // Adjacent to {below}: merge and done.
        if below.end() == new_region.begin() {
            let mut merged_region =
                AddressRegion::with_address(below.begin(), below.size().wrapping_add(new_region.size()));
            rt::dcheck!(merged_region.end() == new_region.end());
            self.regions.erase(below);
            self.regions.insert_tree_const_iterator_copy(above, merged_region.p());
            return merged_region;
        }
        // Not adjacent to any existing region: insert between {below} and {above}.
        // DCHECK_LT(below->end(), new_region.begin());
        self.regions.insert_tree_const_iterator_copy(above, new_region.p());
        new_region
    }

    /// Allocate a contiguous region of size {size}. Return an empty region on
    /// failure.
    pub unsafe fn allocate(&self, size: usize) -> AddressRegion {
        self.allocate_in_region(size, AddressRegion::with_address(NULL_ADDRESS, usize::MAX))
    }

    /// Allocate a contiguous region of size {size} within {region}. Return an
    /// empty region on failure.
    pub unsafe fn allocate_in_region(&self, size: usize, region: AddressRegion) -> AddressRegion {
        // Get an iterator to the first contained region whose start address is not
        // smaller than the start address of {region}. Start the search from the
        // region one before that (the last one whose start address is smaller).
        let it = self.regions.lower_bound(region.p());
        if ne_tree_const_iterator(it, self.regions.begin_mut()) {
            it.dec();
        }
        let end = self.regions.end_mut();
        while ne_tree_const_iterator(it, end) {
            'next: {
                let overlap = it.get_overlap(region);
                if size > overlap.size() {
                    break 'next;
                }
                let ret_ = AddressRegion::with_address(overlap.begin(), size);
                let old = *it.deref();
                let insert_pos = self.regions.erase(it);
                if size == old.size() {
                    // We use the full region --> nothing to add back.
                } else if ret_.begin() == old.begin() {
                    // We return a region at the start --> shrink old region from front.
                    self.regions.insert_tree_const_iterator(
                        insert_pos,
                        Ptr::to(&mut AddressRegion::with_address(
                            old.begin().wrapping_add(size),
                            old.size().wrapping_sub(size),
                        )),
                    );
                } else if ret_.end() == old.end() {
                    // We return a region at the end --> shrink remaining region.
                    self.regions.insert_tree_const_iterator(
                        insert_pos,
                        Ptr::to(&mut AddressRegion::with_address(old.begin(), old.size().wrapping_sub(size))),
                    );
                } else {
                    // We return something in the middle --> split the remaining region
                    // (insert the region with smaller address first).
                    self.regions.insert_tree_const_iterator(
                        insert_pos,
                        Ptr::to(&mut AddressRegion::with_address(old.begin(), ret_.begin().wrapping_sub(old.begin()))),
                    );
                    self.regions.insert_tree_const_iterator(
                        insert_pos,
                        Ptr::to(&mut AddressRegion::with_address(ret_.end(), old.end().wrapping_sub(ret_.end()))),
                    );
                }
                return ret_;
            }
            it.inc();
        }
        AddressRegion::new()
    }
}

impl WasmCode {
    pub unsafe fn constant_pool(&self) -> usize { NULL_ADDRESS }

    pub unsafe fn handler_table(&self) -> usize {
        self.instruction_start().wrapping_add(self.handler_table_offset as usize)
    }

    // DCHECK_GE(constant_pool_offset, handler_table_offset);
    pub unsafe fn handler_table_size(&self) -> i32 { self.constant_pool_offset.wrapping_sub(self.handler_table_offset) }

    pub unsafe fn code_comments(&self) -> usize {
        self.instruction_start().wrapping_add(self.code_comments_offset as usize)
    }

    // DCHECK_GE(jump_table_info_offset, code_comments_offset);
    pub unsafe fn code_comments_size(&self) -> i32 {
        self.jump_table_info_offset.wrapping_sub(self.code_comments_offset)
    }

    pub unsafe fn jump_table_info(&self) -> usize {
        self.instruction_start().wrapping_add(self.jump_table_info_offset as usize)
    }

    // DCHECK_GE(unpadded_binary_size, jump_table_info_offset);
    pub unsafe fn jump_table_info_size(&self) -> i32 {
        self.unpadded_binary_size.wrapping_sub(self.jump_table_info_offset)
    }

    pub unsafe fn concatenate_bytes(
        &self,
        vectors: initializer_list<Vector<u8>>,
    ) -> UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8> {
        let mut total_size: usize = 0;
        for vec in rt::each(vectors.begin(), vectors.end()) {
            total_size = total_size.wrapping_add(vec.size());
        }
        // Use default-initialization (== no initialization).
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            result = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(rt::array_size::<u8>(total_size, 0)).cast()
            )
        );
        let mut ptr = result.get();
        for vec in rt::each(vectors.begin(), vectors.end()) {
            if vec.empty() {
                // Avoid nullptr in {memcpy}.
                continue;
            }
            rt::memcpy(ptr.cast::<rt::c_void>(), vec.begin().cast::<rt::c_void>(), vec.size());
            ptr = ptr.add(vec.size());
        }
        UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::from_u8(result.p())
    }

    /// Register trapping instruction information with the trap handler. Sets
    /// trap_handler_index.
    pub unsafe fn register_trap_handler_data(&self) {
        rt::dcheck!(!self.has_trap_handler_index());
        if !matches!(self.kind(), WasmCodeKind::WasmFunction) {
            return;
        }
        if self.trapping_instructions_size == 0 {
            return;
        }
        let base = self.instruction_start();
        let size = self.instructions().size();
        let protected_instruction_data = self.trapping_instructions();
        let index =
            register_handler_data(base, size, protected_instruction_data.size(), protected_instruction_data.begin());
        // TODO(eholk): if index is negative, fail.
        check_le!(0, index, c"0 <= index");
        self.set_trap_handler_index(index);
        rt::dcheck!(self.has_trap_handler_index());
    }

    pub unsafe fn should_be_logged(isolate: Ptr<Isolate>) -> bool {
        // The return value is cached in {WasmEngine::IsolateData::log_codes}. Ensure
        // to call {WasmEngine::enable_code_logging} if this return value would change
        // for any isolate. Otherwise we might lose code events.
        isolate.is_logging_code_creation()
    }

    /// Tries to get a reasonable name. Lazily looks up the name section, and falls
    /// back to the function index. Return value is guaranteed to not be empty.
    pub unsafe fn debug_name(&self, ret: Ptr<string>) {
        match self.kind() {
            WasmCodeKind::WasmToCapiWrapper => {
                *ret.m() = string::with_value(c"wasm-to-c".p(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::JumpTable => {
                *ret.m() = string::with_value(c"jump-table".p(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::WasmToJsWrapper => {
                *ret.m() = string::with_value(c"wasm-to-js".p(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::WasmStackEntryWrapper => {
                *ret.m() = string::with_value(c"wasm-stack-entry".p(), rt::zeroed!(allocator<i8>));
                return;
            }
            WasmCodeKind::WasmFunction => {
                // Gets handled below
            }
        }
        let wire_bytes = ModuleWireBytes::new(self.native_module().wire_bytes());
        let module = self.native_module().module();
        let name_ref = module.lazily_generated_names.lookup_function_name(wire_bytes, self.index() as u32);
        let name = wire_bytes.get_name_or_null(name_ref);
        *ret.m() = string::new();
        let _name_buffer = rt::guard(ret);
        if name.empty() {
            ret.resize(32);
            ret.resize(snprintf(
                span::from_value(vector_of_with_size(ret.front_mut(), ret.size())),
                c"wasm-function[%d]".p(),
                rt::va!(self.index()),
            ) as usize);
        } else {
            ret.append_with_last_str(name.begin(), name.end());
        }
        core::mem::forget(_name_buffer);
    }

    pub unsafe fn log_code(&self, isolate: Ptr<Isolate>, source_url: Ptr<i8>, script_id: i32) {
        rt::dcheck!(Self::should_be_logged(isolate));
        if self.is_anonymous() && !matches!(self.kind(), WasmCodeKind::WasmToJsWrapper) {
            return;
        }
        rt::object!(string, fn_name = self.debug_name());
        let name = vector_of::<_, i8, string>(fn_name).to_vector();
        // Record source positions before adding code, otherwise when code is added,
        // there are no source positions to associate with the added code.
        if !self.source_positions().empty() {
            let logger = isolate.v8_file_logger();
            if logger.is_listening_to_code_events() {
                logger.wasm_code_line_pos_info_record_event(self.instruction_start(), self.source_positions());
            }
        }
        let mut code_offset: i32 = 0;
        if !self.is_anonymous() {
            code_offset = self.native_module.module().functions.index(self.index as usize).code.offset() as i32;
        }
        isolate.logger().code_create_event_wasm_code(
            CodeTag::Function,
            self.p(),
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
    pub unsafe fn is_trapping_instruction(&self, pc: usize) -> bool {
        let instructions = self.trapping_instructions();
        let offset = TrappingInstructionData { instr_offset: pc.wrapping_sub(self.instruction_start()) as u32 };
        binary_search(
            instructions.begin(),
            instructions.end(),
            offset.p(),
            Some(trapping_instruction_data_compare_plain),
        )
    }

    pub unsafe fn validate(&self) {
        // The packing strategy for {tagged_parameter_slots} only works if both the
        // max number of parameters and their max combined stack slot usage fits into
        // their respective half of the result value.
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS < u16::MAX as usize) };
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS * 4 < u16::MAX as usize) };
    }

    pub unsafe fn maybe_print(&self) {
        // Determines whether flags want this code to be printed.
        let function_index_matches =
            !self.is_anonymous() && V8_FLAGS.print_wasm_code_function_index.to_value() == self.index();
        if FlagValues::PRINT_CODE.to_value()
            || if matches!(self.kind(), WasmCodeKind::WasmFunction) {
                V8_FLAGS.print_wasm_code.to_value() || function_index_matches
            } else {
                V8_FLAGS.print_wasm_stub_code.value()
            }
        {
            rt::object!(string, name = self.debug_name());
            self.print(name.c_str());
        }
    }

    pub unsafe fn print(&self, name: Ptr<i8>) {
        rt::object!(os = StdoutStream::construct());
        print_str(os.cast(), c"--- WebAssembly code ---\n".p());
        self.disassemble(name, os.cast(), NULL_ADDRESS);
        if !self.native_module.is_null() && self.native_module.has_debug_info() {
            let debug_side_table = self.native_module.get_debug_info().get_debug_side_table_if_exists(self.p());
            if !debug_side_table.is_null() {
                debug_side_table.print(os.cast());
            }
        }
        print_str(os.cast(), c"--- End code ---\n".p());
    }

    pub unsafe fn disassemble(&self, name: Ptr<i8>, os: Ptr<ostream>, current_pc: usize) {
        if !name.is_null() {
            print_str(print_str(print_str(os, c"name: ".p()), name), c"\n".p());
        }
        if !self.is_anonymous() {
            print_str(print_str(os, c"index: ".p()).shl_i32(self.index()), c"\n".p());
        }
        print_str(print_str(print_str(os, c"kind: ".p()), get_wasm_code_kind_as_string(self.kind())), c"\n".p());
        if matches!(self.kind(), WasmCodeKind::WasmFunction) {
            rt::dcheck!(self.is_liftoff() || matches!(self.tier(), ExecutionTier::Turbofan));
            let compiler: Ptr<i8> = if self.is_liftoff() {
                if !matches!(self.for_debugging(), ForDebugging::NotForDebugging) {
                    c"Liftoff (debug)".p()
                } else {
                    c"Liftoff".p()
                }
            } else {
                c"TurboFan".p()
            };
            print_str(print_str(print_str(os, c"compiler: ".p()), compiler), c"\n".p());
        }
        let padding = self.instructions().size().wrapping_sub(self.unpadded_binary_size as usize);
        print_str(
            print_str(
                print_str(print_str(os, c"Body (size = ".p()).shl_usize(self.instructions().size()), c" = ".p())
                    .shl_i32(self.unpadded_binary_size),
                c" + ".p(),
            )
            .shl_usize(padding),
            c" padding)\n".p(),
        );
        let mut instruction_size = self.unpadded_binary_size;
        if self.constant_pool_offset < instruction_size {
            instruction_size = self.constant_pool_offset;
        }
        if self.safepoint_table_offset != 0 && self.safepoint_table_offset < instruction_size {
            instruction_size = self.safepoint_table_offset;
        }
        if self.handler_table_offset < instruction_size {
            instruction_size = self.handler_table_offset;
        }
        rt::dcheck!(0 < instruction_size);
        print_str(
            print_str(
                print_str(print_str(os, c"Instructions (size = ".p()).shl_i32(instruction_size), c", ".p())
                    .shl_void(self.instructions().begin().cast()),
                c"-".p(),
            )
            .shl_void(self.instructions().begin().offset(instruction_size as isize).cast()),
            c")\n".p(),
        );
    }
}

/// Return a textual description of the kind.
pub unsafe fn get_wasm_code_kind_as_string(kind: WasmCodeKind) -> Ptr<i8> {
    match kind {
        WasmCodeKind::WasmFunction => c"wasm function".p(),
        WasmCodeKind::WasmToCapiWrapper => c"wasm-to-capi".p(),
        WasmCodeKind::WasmToJsWrapper => c"wasm-to-js".p(),
        WasmCodeKind::WasmStackEntryWrapper => c"wasm-stack-entry".p(),
        WasmCodeKind::JumpTable => c"jump table".p(),
    }
}

impl WasmCode {
    pub unsafe fn destroy(&self) {
        if self.has_trap_handler_index() {
            release_handler_data(self.trap_handler_index());
        }
        self.meta_data.destroy();
    }

    /// Slow path for {dec_ref}: The code becomes potentially dead. Schedule it
    /// for consideration in the next Code GC cycle.
    #[inline(never)]
    pub unsafe fn dec_ref_on_potentially_dead_code(&self) { get_wasm_engine().add_potentially_dead_code(self.p()); }

    /// Decrement the ref count on a set of {WasmCode} objects, potentially
    /// belonging to different {NativeModule}s. Dead code will be deleted.
    pub unsafe fn decrement_ref_count(code_vec: Vector<Ptr<Self>>) {
        // Decrement the ref counter of all given code objects. Keep the ones whose
        // ref count drops to zero.
        rt::scoped!(UnorderedMapWasmCode, dead_code = UnorderedMapWasmCode::new());
        rt::scoped!(
            vector<Ptr<Self>, allocator<Ptr<Self>>>,
            dead_import_wrappers = vector::<Ptr<Self>, allocator<Ptr<Self>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Self>, allocator<Ptr<Self>>>,
            dead_stack_wrappers = vector::<Ptr<Self>, allocator<Ptr<Self>>>::new()
        );
        for code in rt::values(code_vec.begin(), code_vec.end()) {
            if !code.dec_ref() {
                // Remaining references.
                continue;
            }
            let native_module = code.native_module();
            if !native_module.is_null() {
                dead_code.index_copy(native_module.p()).push_back_copy(code);
            } else if matches!(code.kind(), WasmCodeKind::WasmStackEntryWrapper) {
                dead_stack_wrappers.push_back_copy(code);
            } else {
                dead_import_wrappers.push_back_copy(code);
            }
        }
        if dead_code.empty() && dead_import_wrappers.empty() && dead_stack_wrappers.empty() {
            return;
        }
        get_wasm_engine().free_dead_code(dead_code.p(), dead_import_wrappers.p(), dead_stack_wrappers.p());
    }

    /// Returns the last source position before {offset}.
    pub unsafe fn get_source_position_before(&self, code_offset: i32) -> SourcePosition {
        let mut position = SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED);
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct_with_bytes(
                    self.source_positions(),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !iterator.done() && iterator.code_offset() < code_offset {
                position = iterator.source_position();
                iterator.advance();
            }
        }
        position
    }

    pub unsafe fn get_source_offset_before(&self, code_offset: i32) -> i32 {
        self.get_source_position_before(code_offset).script_offset()
    }

    pub unsafe fn get_inlining_position(&self, inlining_id: i32) -> tuple<i32, bool, SourcePosition> {
        let elem_size: usize = size_of::<i32>() + size_of::<bool>() + size_of::<SourcePosition>();
        let start = self.inlining_positions().begin().add(elem_size.wrapping_mul(inlining_id as usize));
        // DCHECK_LE(start, inlining_positions().end());
        let mut result = tuple::<i32, bool, SourcePosition>::new();
        *get_mut_0(result.p()).m() = start.cast::<i32>().read_unaligned();
        rt::memcpy_inline(
            get_mut_1(result.p()).cast::<rt::c_void>(),
            start.add(size_of::<i32>()).cast::<rt::c_void>(),
            size_of::<bool>(),
        );
        rt::memcpy_inline(
            get_mut_2_2(result.p()).cast::<rt::c_void>(),
            start.add(size_of::<i32>()).add(size_of::<bool>()).cast::<rt::c_void>(),
            size_of::<SourcePosition>(),
        );
        result
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>();
        // For meta_data.
        result = result.wrapping_add(
            self.trapping_instructions_size
                .wrapping_add(self.reloc_info_size)
                .wrapping_add(self.source_positions_size)
                .wrapping_add(self.inlining_positions_size)
                .wrapping_add(self.deopt_data_size) as usize,
        );
        result
    }
}

impl WasmCodeAllocator {
    /// The passed {DelayedCounterUpdates} object must outlive the
    /// {WasmCodeAllocator}. It's typically a field in the class which also holds
    /// the code allocator.
    pub unsafe fn construct(&self, counter_updates: Ptr<DelayedCounterUpdates>) {
        self.free_code_space.construct();
        self.freed_code_space.construct();
        self.m().owned_code_space = vector::<VirtualMemory, allocator<VirtualMemory>>::new();
        self.m().committed_code_space = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().generated_code_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().freed_code_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().counter_updates = counter_updates;
        self.owned_code_space.reserve_2(4);
    }

    pub unsafe fn destroy(&self) {
        get_wasm_code_manager().free_native_module(vector_of(self.owned_code_space.p()), self.committed_code_space());
        self.owned_code_space.destroy_2();
        self.freed_code_space.destroy();
        self.free_code_space.destroy();
    }

    /// Call before use, after the {NativeModule} / {WasmImportWrapperCache} is set
    /// up completely.
    pub unsafe fn init(&self, code_space: Ptr<VirtualMemory>) {
        // DCHECK(owned_code_space.empty());
        // DCHECK(free_code_space.is_empty());
        if code_space.is_reserved() {
            self.free_code_space.merge(*code_space.region());
            self.owned_code_space.emplace_back_with_arg_2::<VirtualMemory, VirtualMemory>(code_space);
        }
        self.counter_updates.add_sample(
            rt::MemberFn::new(
                Counters::wasm_module_num_code_spaces_plain as unsafe fn(*mut Counters) -> *mut Histogram,
            ),
            if code_space.is_reserved() { 1 } else { 0 },
        );
    }
}

pub const NEEDS_TO_SPLIT_RANGE_BY_RESERVATIONS: bool = false;

pub unsafe fn split_range_by_reservations_if_needed(
    ret: Ptr<SmallVector<AddressRegion, 1>>,
    range: AddressRegion,
    owned_code_space: Ptr<vector<VirtualMemory, allocator<VirtualMemory>>>,
) {
    if !NEEDS_TO_SPLIT_RANGE_BY_RESERVATIONS {
        ret.construct_with_init::<{ INLINE_SIZE_1 }>(
            initializer_list::of(&[range]),
            rt::zeroed!(allocator<AddressRegion>),
        );
        return;
    }
    ret.construct();
    let _split_ranges = rt::guard(ret);
    let mut missing_begin = range.begin();
    let mut missing_end = range.end();
    let range_2 = reversed_vector(owned_code_space);
    let begin = range_2.begin_2();
    let end = range_2.end_2();
    'outer: while ne_ptr___wrap_iter(begin, end) {
        'next: {
            let vmem = begin.deref();
            let mut overlap_begin = missing_begin.max(vmem.address());
            let overlap_end = missing_end.min(vmem.end());
            if overlap_begin >= overlap_end {
                break 'next;
            }
            ret.emplace_back_3::<usize, _, _>(overlap_begin.p(), Ptr::to(&mut overlap_end.wrapping_sub(overlap_begin)));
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
        begin.inc();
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
    rt::dcheck!((needed_size == 0) == (num_declared_functions == 0));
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
    let max_code_space_size = (V8_FLAGS.wasm_max_code_space_size_mb.to_value() as usize).wrapping_mul(MB as usize);
    if minimum_size > max_code_space_size {
        let oom_detail = FormattedString::<tuple_0>::new()
            .shl_i8_2::<31>(Ptr::new(rt::literal(b"required reservation minimum (\0")))
            .shl::<_, TupleI8ArrayUsize_19, ()>(minimum_size)
            .shl_i8::<37, TupleI8ArrayI8Usize_6, __integer_sequence_2>(Ptr::new(rt::literal(
                b") is bigger than supported maximum (\0",
            )))
            .shl::<_, TupleI8ArrayUsizeFormattedStringPartI8Array_4, ()>(max_code_space_size)
            .shl_i8::<2, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3, ()>(Ptr::new(rt::literal(
                b")\0",
            )));
        V8::fatal_process_out_of_memory(
            Ptr::null(),
            c"Exceeding maximum wasm code space size".p(),
            Ptr::to(&mut OOMDetails {
                is_heap_oom: false,
                detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
            }),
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
    let max_code_space_size = (V8_FLAGS.wasm_max_code_space_size_mb.to_value() as usize).wrapping_mul(MB as usize);
    if needed_size > max_code_space_size {
        let oom_detail = FormattedString::<tuple_0>::new()
            .shl_i8_2::<31>(Ptr::new(rt::literal(b"required reservation minimum (\0")))
            .shl::<_, TupleI8ArrayUsize_19, ()>(needed_size)
            .shl_i8::<37, TupleI8ArrayI8Usize_6, __integer_sequence_2>(Ptr::new(rt::literal(
                b") is bigger than supported maximum (\0",
            )))
            .shl::<_, TupleI8ArrayUsizeFormattedStringPartI8Array_4, ()>(max_code_space_size)
            .shl_i8::<2, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3, ()>(Ptr::new(rt::literal(
                b")\0",
            )));
        V8::fatal_process_out_of_memory(
            Ptr::null(),
            c"Exceeding maximum wasm code space size".p(),
            Ptr::to(&mut OOMDetails {
                is_heap_oom: false,
                detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
            }),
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
    pub unsafe fn initialize_code_range(&self, native_module: Ptr<NativeModule>, region: AddressRegion) {}

    /// Allocate code space. Returns a valid buffer or fails with OOM (crash).
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    pub unsafe fn allocate_for_code(&self, native_module: Ptr<NativeModule>, size: usize) -> Vector<u8> {
        self.allocate_for_code_in_region(native_module, size, UNRESTRICTED_REGION)
    }

    /// Same, but for wrappers (which are shared across NativeModules).
    pub unsafe fn allocate_for_wrapper(&self, size: usize) -> Vector<u8> {
        self.allocate_for_code_in_region(Ptr::null(), size, UNRESTRICTED_REGION)
    }

    /// Allocate code space within a specific region. Returns a valid buffer or
    /// fails with OOM (crash).
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    /// {native_module} may be {nullptr} when allocating wrapper code.
    pub unsafe fn allocate_for_code_in_region(
        &self,
        native_module: Ptr<NativeModule>,
        mut size: usize,
        region: AddressRegion,
    ) -> Vector<u8> {
        rt::dcheck!(0 < size);
        let code_manager = get_wasm_code_manager();
        size = macros::round_up::<64>(size);
        let mut code_space = self.free_code_space.allocate_in_region(size, region);
        if code_space.is_empty() {
            // Only allocations without a specific region are allowed to fail. Otherwise
            // the region must have been allocated big enough to hold all initial
            // allocations (jump tables etc).
            let _cmp = cmp_eq_impl_lhs_address_region(UNRESTRICTED_REGION, region);
            rt::check!(_cmp, v8_fatal, c"kUnrestrictedRegion == region");
            let mut total_reserved: usize = 0;
            for vmem in rt::each(self.owned_code_space.begin_mut().__i, self.owned_code_space.end_mut().__i) {
                total_reserved = total_reserved.wrapping_add(vmem.size());
            }
            let reserve_size: usize = if !native_module.is_null() {
                reservation_size_for_wasm_code(
                    size,
                    native_module.module().num_declared_functions as i32,
                    total_reserved,
                )
            } else {
                reservation_size_for_wrappers(size, total_reserved)
            };
            if reserve_size < size {
                let oom_detail = FormattedString::<tuple_0>::new()
                    .shl_i8_2::<26>(Ptr::new(rt::literal(b"cannot reserve space for \0")))
                    .shl::<_, TupleI8ArrayUsize_18, ()>(size)
                    .shl_i8::<44, TupleI8ArrayI8Usize_5, __integer_sequence_2>(Ptr::new(rt::literal(
                        b"bytes of code (maximum reservation size is \0",
                    )))
                    .shl::<_, TupleI8ArrayUsizeFormattedStringPartI8Array_3, ()>(reserve_size)
                    .shl_i8::<2, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2, ()>(Ptr::new(
                        rt::literal(b")\0"),
                    ));
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"Grow wasm code space".p(),
                    Ptr::to(&mut OOMDetails {
                        is_heap_oom: false,
                        detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                    }),
                );
            }
            rt::object!(VirtualMemory, new_mem = code_manager.try_allocate(reserve_size));
            if !new_mem.is_reserved() {
                let oom_detail = FormattedString::<tuple_0>::new()
                    .shl_i8_2::<34>(Ptr::new(rt::literal(b"cannot allocate more code space (\0")))
                    .shl::<_, TupleI8ArrayUsize_20, ()>(reserve_size)
                    .shl_i8::<19, TupleI8ArrayI8Usize_7, __integer_sequence_2>(Ptr::new(rt::literal(
                        b" bytes, currently \0",
                    )))
                    .shl::<_, TupleI8ArrayUsizeFormattedStringPartI8Array_5, ()>(total_reserved)
                    .shl_i8::<2, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4, ()>(Ptr::new(
                        rt::literal(b")\0"),
                    ));
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"Grow wasm code space".p(),
                    Ptr::to(&mut OOMDetails {
                        is_heap_oom: false,
                        detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                    }),
                );
            }
            let new_region = *new_mem.region();
            self.free_code_space.merge(new_region);
            self.owned_code_space.emplace_back_with_arg_2::<VirtualMemory, VirtualMemory>(new_mem);
            self.initialize_code_range(native_module, new_region);
            if !native_module.is_null() {
                code_manager.assign_range(new_region, native_module);
                native_module.add_code_space_locked(new_region);
                self.counter_updates.add_sample(
                    rt::MemberFn::new(
                        Counters::wasm_module_num_code_spaces_plain as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    self.owned_code_space.size() as i32,
                );
            }
            code_space = self.free_code_space.allocate(size);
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
                rt::object!(SmallVector<AddressRegion, 1>, range = split_range_by_reservations_if_needed(AddressRegion::with_address(commit_start, commit_end.wrapping_sub(commit_start)), self.owned_code_space.p()));
                for split_range in rt::values(range.begin_mut(), range.end_mut()) {
                    code_manager.commit(split_range);
                }
            }
            self.committed_code_space.fetch_add(commit_end.wrapping_sub(commit_start), MEMORY_ORDER_SEQ_CST);
            // Committed code cannot grow bigger than maximum code space size.
            // DCHECK_LE(committed_code_space.load(), v8_flags.wasm_max_committed_code_mb * MB);
        }
        rt::dcheck!(is_aligned_usize_isize(code_space.begin(), CODE_ALIGNMENT));
        self.generated_code_size.fetch_add(code_space.size(), MEMORY_ORDER_RELAXED);
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"Code alloc for %p: 0x%lx,+%zu\n".p(), rt::va!(self.p(), code_space.begin(), size));
        }
        Vector::with_data(Ptr::new(code_space.begin() as *mut u8), code_space.size())
    }

    /// Free memory pages of all given code objects. Used for wasm code GC.
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    pub unsafe fn free_code(&self, codes: Vector<Ptr<WasmCode>>) {
        // Zap code area and collect freed code regions.
        rt::object!(freed_regions = DisjointAllocationPool::construct());
        let mut code_size: usize = 0;
        for code in rt::values(codes.begin(), codes.end()) {
            code_size = code_size.wrapping_add(code.instructions().size());
            freed_regions.merge(AddressRegion::with_address(code.instruction_start(), code.instructions().size()));
            ThreadIsolation::unregister_wasm_allocation(code.instruction_start(), code.instructions().size());
        }
        self.freed_code_size.fetch_add(code_size, MEMORY_ORDER_SEQ_CST);
        // Merge {freed_regions} into {freed_code_space} and put all ranges of full
        // pages to decommit into {regions_to_decommit} (decommitting is expensive,
        // so try to merge regions before decommitting).
        rt::object!(regions_to_decommit = DisjointAllocationPool::construct());
        let commit_page_size = allocation::commit_page_size();
        let range = freed_regions.regions();
        let begin = range.begin();
        let end = range.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let region = *begin.deref();
                let merged_region = self.freed_code_space.merge(region);
                let discard_start = round_up_usize(merged_region.begin(), commit_page_size as isize)
                    .max(round_down_usize(region.begin(), commit_page_size as isize));
                let discard_end = round_down_usize(merged_region.end(), commit_page_size as isize)
                    .min(round_up_usize(region.end(), commit_page_size as isize));
                if discard_start >= discard_end {
                    break 'next;
                }
                regions_to_decommit
                    .merge(AddressRegion::with_address(discard_start, discard_end.wrapping_sub(discard_start)));
            }
            begin.inc();
        }
        let code_manager = get_wasm_code_manager();
        let range_2 = regions_to_decommit.regions();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while ne_tree_const_iterator(begin_2, end_2) {
            {
                let region = *begin_2.deref();
                self.committed_code_space.fetch_sub(region.size(), MEMORY_ORDER_SEQ_CST);
                // DCHECK_GE(old_committed, region.size());
                rt::object!(SmallVector<AddressRegion, 1>, range_3 = split_range_by_reservations_if_needed(region, self.owned_code_space.p()));
                for split_range in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                    code_manager.decommit(split_range);
                }
            }
            begin_2.inc();
        }
    }

    /// Retrieve the number of separately reserved code spaces.
    /// Hold the {NativeModule}'s {allocation_mutex} when calling this method.
    pub unsafe fn get_num_code_spaces(&self) -> usize { self.owned_code_space.size() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFileWriter {
    pub base: DisassemblyCollector,
    pub out: Ptr<ostream>,
    pub offsets_map: Ptr<MapU32U32>,
    pub current_line: u32,
}

rt::derives!(CoverageFileWriter, base: DisassemblyCollector);

impl CoverageFileWriter {
    #[inline]
    pub unsafe fn new(out: Ptr<ostream>, bytecode_disasm_offsets: Ptr<MapU32U32>) -> Self {
        let mut this =
            Self { base: DisassemblyCollector::new(), out, offsets_map: bytecode_disasm_offsets, current_line: 0 };
        this.vptr = Ptr::new(rt::table!(COVERAGE_FILE_WRITER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reserve_line_count(&self, count: usize) {}

    #[inline]
    pub unsafe fn add_line(&self, src: Ptr<i8>, length: usize, mut bytecode_offset: u32) {
        self.offsets_map.emplace::<Ptr<u32>, u32, u32, TreeNodeU32U32, ()>(
            bytecode_offset.p(),
            Ptr::to(&mut {
                let v = self.current_line;
                self.m().current_line = v.wrapping_add(1);
                v
            }),
        );
        self.out.write(src, length as isize);
        self.out.shl(Some(endl_plain));
    }

    #[inline]
    pub unsafe fn get_line_count(&self) -> u32 { self.current_line }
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
        type_info: ptr::null(),
        slots: CoverageFileWriterVtable {
            reserve_line_count: |p0, p1| unsafe { (*p0).reserve_line_count(p1) },
            add_line: |p0, p1, p2, p3| unsafe { (*p0).add_line(Ptr::new(p1), p2, p3) },
        },
    },));

impl NativeModule {
    /// Returns the number of lines generated in the disassembly of the whole
    /// module.
    /// {bytecode_disasm_offsets} maps the bytecode offset of a Wasm instruction
    /// into the corresponding line in the disassembler text output.
    pub unsafe fn disassemble_for_lcov(
        &self,
        out: Ptr<ostream>,
        function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
        bytecode_disasm_offsets: Ptr<MapU32U32>,
    ) -> u32 {
        let mut coverage_file_writer = CoverageFileWriter::new(out, bytecode_disasm_offsets);
        disassemble(self.wire_bytes(), coverage_file_writer.p().cast(), function_body_offsets);
        coverage_file_writer.get_line_count()
    }

    /// Private constructor, called via {WasmCodeManager::new_native_module()}.
    pub unsafe fn construct(
        &self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        code_space: Ptr<VirtualMemory>,
        mut module: shared_ptr<WasmModule>,
        shared_this: Ptr<shared_ptr<Self>>,
    ) {
        let _module = rt::guard(module.p());
        rt::scoped(get_wasm_engine().get_barrier_for_background_compile()).0.try_lock(self.engine_scope.p());
        self.m().enabled_features = enabled_features;
        self.compile_imports.construct_move(compile_imports);
        self.m().module = shared_ptr::new_move(module.p());
        self.m().wire_bytes = <shared_ptr<UniqueArray<u8>>>::new();
        self.m().main_jump_table = Ptr::null();
        self.m().main_far_jump_table = Ptr::null();
        self.m().lazy_compile_table = Ptr::null();
        self.m().compilation_state = unique_ptr::<CompilationState, default_delete<CompilationState>>::new();
        self.m().tiering_budgets = UniquePtrArrayU32::new();
        self.allocation_mutex.construct();
        self.owned_code.construct();
        self.m().new_owned_code = VectorWasmCode::new();
        self.m().code_table = UniquePtrArray::<DefaultDeleteArray<[Ptr<WasmCode>; 0]>, Ptr<WasmCode>>::new();
        self.m().code_pointer_handles =
            UniquePtrArray::<DefaultDeleteArray<[WasmCodePointer; 0]>, WasmCodePointer>::new();
        self.m().code_pointer_handles_size = 0;
        self.m().code_space_data = vector::<CodeSpaceData, allocator<CodeSpaceData>>::new();
        self.m().debug_info = unique_ptr::<DebugInfo, default_delete<DebugInfo>>::new();
        self.m().source_map = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::new();
        self.m().names_provider = unique_ptr::<NamesProvider, default_delete<NamesProvider>>::new();
        self.code_allocator.construct(self.counter_updates.p());
        self.m().debug_state = DebugState::NotDebugging;
        self.m().lazy_compile_frozen = false;
        self.m().liftoff_bailout_count = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().should_pgo_data_be_written = AtomicBool::from_value(true);
        self.m().log_code = AtomicBool::from_value(false);
        let n = self.module.num_imported_functions as usize;
        let p = rt::operator_new_array(rt::array_size::<FastApiData>(n, 0)).cast::<FastApiData>();
        rt::construct_array(p, n, |e_3| *e_3.m() = FastApiData::new());
        self.m().fast_api_data =
            shared_ptr::<[FastApiData; 0], FastApiData>::with_ptr::<SharedPtrSharedPtrDefaultDeleteArray>(p);
        self.m().coverage_data = <shared_ptr<WasmModuleCoverageData>>::new();
        self.counter_updates.construct();
        self.stack_wrapper_mutex.construct();
        self.m().stack_entry_wrappers = UnorderedSetWasmWrapperHandle::new();
        rt::dcheck!(self.engine_scope.to_bool());
        // We receive a pointer to an empty {std::shared_ptr}, and install ourselve
        // there.
        rt::dcheck!(!shared_this.is_null());
        // DCHECK_NULL(*shared_this);
        shared_this.reset_with_ptr(self.p());
        self.compilation_state.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(CompilationState::make(shared_this, detected_features)).0,
        ));
        self.compilation_state.init_compile_job();
        // DCHECK_NOT_NULL(module);
        if self.module.num_declared_functions > 0 {
            self.code_table.assign_move(Ptr::to(
                &mut rt::scoped(make_unique_with_n::<Ptr<WasmCode>>(self.module.num_declared_functions as usize)).0,
            ));
            self.initialize_code_pointer_table_handles(self.module.num_declared_functions);
            self.tiering_budgets.assign_move(Ptr::to(
                &mut rt::scoped(make_unique_with_n_2::<atomic<u32, __atomic_base<u32>>>(
                    self.module.num_declared_functions as usize,
                ))
                .0,
            ));
            // The tiering budget is accessed directly from generated code.
            fill_n(
                self.tiering_budgets.get(),
                self.module.num_declared_functions,
                V8_FLAGS.p().wasm_tiering_budget.p(),
            );
            // Streaming compilation does not know the functions' sizes yet, and stores
            // the budgets later.
            let mut declared_index: usize = 0;
            let range = self.module.declared_functions();
            for function in rt::each(range.begin(), range.end()) {
                self.tiering_budgets
                    .index(declared_index)
                    .store(initial_tiering_budget(function), MEMORY_ORDER_RELAXED);
                declared_index = declared_index.wrapping_add(1);
            }
        }
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        // Even though there cannot be another thread using this object (since we
        // are just constructing it), we need to hold the mutex to fulfill the
        // precondition of {WasmCodeAllocator::Init}, which calls
        // {NativeModule::add_code_space_locked}.
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let initial_region = *code_space.region();
        {
            rt::object!(t = VirtualMemory::construct_move(code_space));
            self.code_allocator.init(t);
        }
        let has_code_space = initial_region.size() > 0;
        // DCHECK_EQ(has_code_space, module->num_declared_functions != 0);
        if has_code_space {
            self.code_allocator.initialize_code_range(self.p(), initial_region);
            self.add_code_space_locked(initial_region);
        }
        if V8_FLAGS.wasm_code_coverage.to_value() && self.module.to_bool() {
            self.coverage_data.assign_move(Ptr::to(
                &mut rt::scoped(make_shared_with_arg::<WasmModuleCoverageData, _, _>(
                    self.module.num_declared_functions,
                ))
                .0,
            ));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn try_load_source_map(&self, isolate: Ptr<Isolate>) {
        let load_wasm_source_map = isolate.wasm_load_source_map_callback();
        if load_wasm_source_map.is_none() {
            return;
        }
        if !self.get_wasm_source_map().is_null() {
            return;
        }
        let symbol = self.module.debug_symbols.index(WasmDebugSymbolsType::SourceMap as usize);
        if !matches!(symbol.type_, WasmDebugSymbolsType::SourceMap) {
            return;
        }
        if symbol.external_url.is_empty() {
            return;
        }
        let wire_bytes = ModuleWireBytes::new(self.wire_bytes());
        let external_url = wire_bytes.get_name_or_null(symbol.external_url);
        rt::scoped!(
            string,
            external_url_string =
                string::with_value_and_n(external_url.data(), external_url.size(), rt::zeroed!(allocator<i8>))
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        let source_map_str: Local<String> =
            rt::known(load_wasm_source_map)(v8_isolate.raw(), external_url_string.c_str().raw());
        if source_map_str.base.is_empty() {
            return;
        }
        self.set_wasm_source_map_if_unset(make_unique_wasm_module_source_map(v8_isolate, source_map_str));
    }

    /// Log all owned code in the given isolate, using the given script as the
    /// containing script. Use this after transferring the module to a new isolate
    /// or when enabling a component that needs all code to be logged (profiler).
    pub unsafe fn log_wasm_codes(&self, isolate: Ptr<Isolate>, script: DirectHandle<Script>) {
        if !WasmCode::should_be_logged(isolate) {
            return;
        }
        self.try_load_source_map(isolate);
        let url_obj = script.name();
        rt::dcheck!(is_string(url_obj) || is_undefined_object(url_obj));
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            source_url = if is_string(url_obj) {
                cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(
                    url_obj,
                )
                .to_c_string(Ptr::null())
            } else {
                let p = rt::operator_new_array(size_of::<[i8; 1]>()).cast::<i8>();
                *p.m() = 0;
                UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(p)
            }
        );
        // Log all owned code, not just the current entries in the code table. This
        // will also include import wrappers.
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>, range = self.snapshot_all_owned_code());
        for code in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            (*code).log_code(isolate, source_url.get(), script.id());
        }
    }

    /// Apply relocations to newly copied code in {dst_code_bytes}.
    /// {reserved_code} is the pre-allocated memory for the {WasmCode} object,
    /// needed for self-referential WASM_CODE_POINTER relocations. Does not require
    /// {allocation_mutex}.
    pub unsafe fn apply_relocations(
        &self,
        jit_allocation: Ptr<WritableJitAllocation>,
        dst_code_bytes: Vector<u8>,
        reloc_info: Vector<u8>,
        desc: Ptr<CodeDesc>,
        jump_tables: Ptr<JumpTablesRef>,
        reserved_code: Ptr<WasmCode>,
    ) {
        let delta: isize = rt::ptr_diff(dst_code_bytes.begin(), desc.buffer);
        let mode_mask = *APPLY_MASK.p()
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CALL)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_STUB_CALL)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CODE_POINTER);
        let code_start = dst_code_bytes.begin().raw() as usize;
        let constant_pool_start = code_start.wrapping_add(desc.constant_pool_offset as usize);
        rt::local!(
            it = WritableRelocIterator::construct_with_instructions(
                jit_allocation,
                dst_code_bytes,
                reloc_info,
                constant_pool_start,
                mode_mask
            )
        );
        while !it.done() {
            let mode = it.rinfo().rmode();
            if RelocInfo::is_wasm_call(mode) {
                let call_tag = it.rinfo().wasm_call_tag();
                let target = self.get_near_call_target_for_function(call_tag, jump_tables);
                it.rinfo().set_wasm_call_address(target);
            } else if RelocInfo::is_wasm_stub_call(mode) {
                let stub_call_tag = it.rinfo().wasm_call_tag();
                rt::dcheck!(stub_call_tag < builtin::FirstBytecodeHandler as u32);
                let builtin = stub_call_tag as Builtin;
                let entry = self.get_jump_table_entry_for_builtin(builtin, jump_tables);
                it.rinfo().set_wasm_stub_call_address(entry);
            } else if RelocInfo::is_wasm_code_pointer_table_entry(mode) {
                let function_index = it.rinfo().wasm_code_pointer_table_entry().value();
                let target = self.get_code_pointer_handle(function_index as i32);
                it.rinfo().set_wasm_code_pointer_table_entry(target, ICacheFlushMode::SKIP_ICACHE_FLUSH);
            } else if RelocInfo::is_wasm_code_pointer(mode) {
                it.rinfo().set_wasm_code_pointer(reserved_code.raw() as usize);
            } else {
                it.rinfo().apply(delta);
            }
            it.next();
        }
    }

    /// Adds anonymous code for testing purposes. Requires an active
    /// {WasmCodeRefScope} and a successful {result} without assumptions.
    pub unsafe fn add_code_for_testing(
        &self,
        result: Ptr<WasmCompilationResult>,
        signature_hash: usize,
    ) -> Ptr<WasmCode> {
        rt::dcheck!(result.succeeded());
        let desc = result.code_desc.p();
        let reloc_info = Vector::with_data(
            desc.buffer.offset(desc.buffer_size as isize).offset((desc.reloc_size as isize).wrapping_neg()),
            desc.reloc_size as usize,
        );
        let safepoint_table_offset: i32 = if desc.safepoint_table_size == 0 { 0 } else { desc.safepoint_table_offset };
        let handler_table_offset = desc.handler_table_offset;
        let constant_pool_offset = desc.constant_pool_offset;
        let code_comments_offset = desc.code_comments_offset;
        let jump_table_info_offset = desc.jump_table_info_offset;
        let instr_size = desc.instr_size;
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let dst_code_bytes = self.code_allocator.allocate_for_code(self.p(), desc.instr_size as usize);
        // Reserve memory for WasmCode. We need the pointer for the reloc info.
        let reserved_code = rt::operator_new(size_of::<WasmCode>()).cast::<WasmCode>();
        let jump_tables = self.find_jump_tables_for_region_locked(address_region_of(dst_code_bytes));
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::register_jit_allocation(
                    dst_code_bytes.begin().raw() as usize,
                    dst_code_bytes.size(),
                    JitAllocationType::WasmCode,
                    true
                )
            );
            jit_allocation.copy_code(0, desc.buffer, desc.instr_size as usize);
            self.apply_relocations(jit_allocation, dst_code_bytes, reloc_info, desc, jump_tables.p(), reserved_code);
        }
        // Flush the i-cache after relocation.
        flush_instruction_cache_void(dst_code_bytes.begin().cast(), dst_code_bytes.size());
        reserved_code.construct(
            self.p(),
            ANONYMOUS_FUNC_INDEX,
            dst_code_bytes,
            result.frame_slot_count as i32,
            result.ool_spill_count as i32,
            result.tagged_parameter_slots,
            safepoint_table_offset,
            handler_table_offset,
            constant_pool_offset,
            code_comments_offset,
            jump_table_info_offset,
            instr_size,
            Vector::from_span_2(result.trapping_instructions_data.as_span()),
            reloc_info,
            Vector::from_span_2(result.source_positions.as_span()),
            Vector::from_span_2(result.inlining_positions.as_span()),
            Vector::from_span_2(result.deopt_data.as_span()),
            get_code_kind(result),
            result.result_tier,
            result.for_debugging,
            signature_hash,
            Vector::from_span_2(result.effect_handlers.as_span()),
            result.frame_has_feedback_slot,
        );
        rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_code = unique_ptr::<WasmCode, default_delete<WasmCode>>::with_ptr(reserved_code));
        unique_code.maybe_print();
        unique_code.validate();
        // Test code is anonymous and does not participate in assumption tracking.
        // DCHECK_NULL(result.assumptions);
        self.publish_code_locked(unique_ptr::new_move(unique_code.p()), *NO_ASSUMPTIONS.p(), false)
    }

    /// Allocates and initializes the {lazy_compile_table} and initializes the
    /// first jump table with jumps to the {lazy_compile_table}.
    pub unsafe fn initialize_jump_table_for_lazy_compilation(&self, num_wasm_functions: u32) {
        if num_wasm_functions == 0 {
            return;
        }
        rt::dcheck!(self.lazy_compile_table.is_null());
        self.m().lazy_compile_table = self.create_empty_jump_table_locked(
            JumpTableAssembler::size_for_number_of_lazy_functions(num_wasm_functions) as i32,
            JumpTableType::LazyCompileTable,
        );
        check_eq_2!(1, self.code_space_data.size(), c"1 == code_space_data_.size()");
        let code_space_data = self.code_space_data.index_mut(0);
        rt::dcheck!(!code_space_data.jump_table.is_null());
        rt::dcheck!(!code_space_data.far_jump_table.is_null());
        let compile_lazy_address = code_space_data.far_jump_table.instruction_start().wrapping_add(
            JumpTableAssembler::far_jump_slot_index_to_offset(BuiltinLookup::jumptable_index_for_builtin(
                builtin::WasmCompileLazy,
            ) as u32) as usize,
        );
        JumpTableAssembler::generate_lazy_compile_table(
            self.lazy_compile_table.instruction_start(),
            num_wasm_functions,
            self.module.num_imported_functions,
            compile_lazy_address,
        );
        JumpTableAssembler::initialize_jumps_to_lazy_compile_table(
            code_space_data.jump_table.instruction_start(),
            num_wasm_functions,
            self.lazy_compile_table.instruction_start(),
        );
        let code_pointer_table = get_process_wide_wasm_code_pointer_table();
        rt::scoped!(
            RwxMemoryWriteScope,
            write_scope = RwxMemoryWriteScope::new(c"Initialize WasmCodePointerTable".p())
        );
        rt::dcheck!(num_wasm_functions as usize <= self.code_pointer_handles_size);
        let type_canonicalizer = get_type_canonicalizer();
        for i in 0..num_wasm_functions {
            let signature_hash =
                self.module.signature_hash(type_canonicalizer, self.module.num_imported_functions.wrapping_add(i));
            code_pointer_table.set_entrypoint_with_write_scope(
                *self.code_pointer_handles.index(i as usize),
                code_space_data
                    .jump_table
                    .instruction_start()
                    .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(i) as usize),
                signature_hash,
                write_scope.p(),
            );
        }
    }

    /// Use {use_lazy_stub_locked} to setup lazy compilation per function. It will use
    /// the existing {WasmCode::WasmCompileLazy} runtime stub and populate the
    /// jump table with trampolines accordingly.
    pub unsafe fn use_lazy_stub_locked(&self, func_index: u32) {
        // DCHECK_LE(module->num_imported_functions, func_index);
        // DCHECK_LT(func_index, module->num_imported_functions + module->num_declared_functions);
        // Avoid opening a new write scope per function. The caller should hold the
        // scope instead.

        rt::dcheck!(!self.lazy_compile_table.is_null());
        // Add jump table entry for jump to the lazy compile stub.
        let slot_index = declared_function_index(self.module(), func_index as i32) as u32;
        // DCHECK_NULL(code_table[slot_index]);
        let jump_table_target = self
            .main_jump_table
            .instruction_start()
            .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_index) as usize);
        let lazy_compile_target = self
            .lazy_compile_table
            .instruction_start()
            .wrapping_add(JumpTableAssembler::lazy_compile_slot_index_to_offset(slot_index) as usize);
        let signature_hash = self.module.signature_hash(get_type_canonicalizer(), func_index);
        self.patch_jump_tables_locked(slot_index, lazy_compile_target, jump_table_target, signature_hash);
    }

    pub unsafe fn free_code_pointer_table_handles(&self) {
        let code_pointer_table = get_process_wide_wasm_code_pointer_table();
        let mut i: u32 = 0;
        while (i as usize) < self.code_pointer_handles_size {
            code_pointer_table.free_entry(*self.code_pointer_handles.index(i as usize));
            i = i.wrapping_add(1);
        }
        self.code_pointer_handles.reset();
        self.m().code_pointer_handles_size = 0;
    }

    /// Initialize/Free the code pointer table handles for declared functions.
    pub unsafe fn initialize_code_pointer_table_handles(&self, num_wasm_functions: u32) {
        if self.code_pointer_handles_size != 0 {
            // During testing, we might already have code pointer handles allocated.
            self.free_code_pointer_table_handles();
        }
        self.code_pointer_handles.assign_move(Ptr::to(
            &mut rt::scoped(make_unique_with_n_2::<WasmCodePointer>(num_wasm_functions as usize)).0,
        ));
        self.m().code_pointer_handles_size = num_wasm_functions as usize;
        let code_pointer_table = get_process_wide_wasm_code_pointer_table();
        for i in 0..num_wasm_functions {
            *self.code_pointer_handles.index(i as usize).m() = code_pointer_table.allocate_uninitialized_entry();
        }
    }

    pub unsafe fn add_code_with_code_space(
        &self,
        index: i32,
        desc: Ptr<CodeDesc>,
        stack_slots: i32,
        ool_spill_count: i32,
        tagged_parameter_slots: u32,
        trapping_instructions_data: Vector<u8>,
        source_position_table: Vector<u8>,
        inlining_positions: Vector<u8>,
        deopt_data: Vector<u8>,
        kind: WasmCodeKind,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        effect_handlers: Vector<u8>,
        frame_has_feedback_slot: bool,
        dst_code_bytes: Vector<u8>,
        jump_tables: Ptr<JumpTablesRef>,
    ) -> unique_ptr<WasmCode, default_delete<WasmCode>> {
        let mut reloc_info = Vector::with_data(
            desc.buffer.offset(desc.buffer_size as isize).offset((desc.reloc_size as isize).wrapping_neg()),
            desc.reloc_size as usize,
        );
        // TODO(jgruber,v8:8758): Remove this translation. It exists only because
        // CodeDesc contains real offsets but WasmCode expects an offset of 0 to mean
        // 'empty'.
        let safepoint_table_offset: i32 = if desc.safepoint_table_size == 0 { 0 } else { desc.safepoint_table_offset };
        let handler_table_offset = desc.handler_table_offset;
        let constant_pool_offset = desc.constant_pool_offset;
        let code_comments_offset = desc.code_comments_offset;
        let jump_table_info_offset = desc.jump_table_info_offset;
        let instr_size = desc.instr_size;
        // Reserve memory for WasmCode. We need the pointer for the reloc info.
        let reserved_code = rt::operator_new(size_of::<WasmCode>()).cast::<WasmCode>();
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::lookup_jit_allocation(
                    dst_code_bytes.begin().raw() as usize,
                    dst_code_bytes.size(),
                    JitAllocationType::WasmCode,
                    true
                )
            );
            jit_allocation.copy_code(0, desc.buffer, desc.instr_size as usize);
            self.apply_relocations(jit_allocation, dst_code_bytes, reloc_info, desc, jump_tables, reserved_code);
        }
        // Flush the i-cache after relocation.
        flush_instruction_cache_void(dst_code_bytes.begin().cast(), dst_code_bytes.size());
        // Liftoff code will not be relocated or serialized, thus do not store any
        // relocation information.
        if matches!(tier, ExecutionTier::Liftoff) {
            reloc_info = Vector::<u8>::new();
        }
        let signature_hash = self.module.signature_hash(get_type_canonicalizer(), index as u32);
        reserved_code.construct(
            self.p(),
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
        let mut unique_code = unique_ptr::<WasmCode, default_delete<WasmCode>>::with_ptr(reserved_code);
        let _unique_code = rt::guard(unique_code.p());
        unique_code.maybe_print();
        unique_code.validate();
        core::mem::forget(_unique_code);
        unique_code
    }

    /// {publish_code} makes the code available to the system by entering it into
    /// the code table and patching the jump table. It returns a raw pointer to the
    /// {WasmCode} object in the argument. Ownership is transferred to the
    /// {NativeModule}. Returns {nullptr} if the {AssumptionsJournal} in the
    /// argument is non-nullptr and contains invalid assumptions.
    pub unsafe fn publish_code(&self, mut unpublished_code: UnpublishedWasmCode) -> Ptr<WasmCode> {
        let _unpublished_code = rt::guard(unpublished_code.p());
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        self.publish_code_locked(
            unique_ptr::new_move(unpublished_code.code.p()),
            unpublished_code.assumptions.get(),
            unpublished_code.for_deopt,
        )
    }

    pub unsafe fn publish_code_vector(
        &self,
        ret: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
        unpublished_codes: Vector<UnpublishedWasmCode>,
    ) {
        *ret.m() = vector::new();
        let _published_code = rt::guard(ret);
        ret.reserve(unpublished_codes.size());
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        // The published code is put into the top-most surrounding {WasmCodeRefScope}.
        for unpublished_code in rt::each(unpublished_codes.begin(), unpublished_codes.end()) {
            let code = self.publish_code_locked(
                unique_ptr::new_move(unpublished_code.code.p()),
                unpublished_code.assumptions.get(),
                unpublished_code.for_deopt,
            );
            if code.is_null() {
                // There were invalid assumptions in the code.
                // DCHECK_NOT_NULL(unpublished_code.assumptions);
                continue;
            }
            ret.push_back_copy(code);
        }
        core::mem::forget(_published_code);
    }

    /// Clears outdated code as necessary when a new instantiation's imports
    /// conflict with previously seen well-known imports.
    pub unsafe fn update_well_known_imports(&self, entries: Vector<WellKnownImport>) {
        // The {~WasmCodeRefScope} destructor must run after releasing the {lock},
        // to avoid lock order inversion.
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let result = self.module.type_feedback.well_known_imports.update(entries);
        if eq(result, WellKnownImportsList::FOUND_INCOMPATIBILITY) {
            self.remove_compiled_code(RemoveFilter::RemoveTurbofanCode);
        }
    }
}

pub unsafe fn get_code_kind(result: Ptr<WasmCompilationResult>) -> WasmCodeKind {
    match result.kind {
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
        &self,
        mut owned_code: unique_ptr<WasmCode, default_delete<WasmCode>>,
        assumptions: Ptr<AssumptionsJournal>,
        for_deopt: bool,
    ) -> Ptr<WasmCode> {
        let _owned_code = rt::guard(owned_code.p());
        // DCHECK_LT(owned_code->index(), num_functions());
        if !assumptions.is_null() {
            // We should not allocate an empty set to avoid unnecessary overhead.
            // DCHECK(!assumptions->empty());
            // Only Turbofan makes assumptions.
            // DCHECK_EQ(ExecutionTier::Turbofan, owned_code->tier());
            // Assumptions are not used for imports.
            // DCHECK_GE(owned_code->index(), static_cast<int>(module->num_imported_functions));
            let current = self.module.type_feedback.well_known_imports.p();
            let range = assumptions.import_statuses();
            let begin = range.begin();
            let end = range.end();
            while !eq_wrap_iter(begin, end) {
                let pair { first: import_index, second: status } = *begin.deref();
                if current.get(import_index as i32) != status {
                    self.compilation_state.allow_another_top_tier_job(owned_code.index() as u32);
                    return Ptr::null();
                }
                begin.inc();
            }
        }
        let code = owned_code.get();
        // Establish a release-acquire relationship with find_wasmfx_handler_stack.
        // Although hardware synchronization is guaranteed transitively via the
        // instruction cache flushing barriers (or x64 TSO) when publishing JIT code,
        // C++ compilers and TSan do not understand this JIT-to-C++ data flow and
        // report a false positive data race.
        self.new_owned_code.emplace_back_with_arg::<unique_ptr<WasmCode, default_delete<WasmCode>>, _>(owned_code.p());
        // DCHECK_NULL(owned_code);
        // Add the code to the surrounding code ref scope, so the returned pointer is
        // guaranteed to stay valid.
        WasmCodeRefScope::add_ref(code);
        if code.index() < self.module.num_imported_functions as i32 {
            return code;
        }
        code.register_trap_handler_data();
        // Assume an order of execution tiers that represents the quality of their
        // generated code.
        const {
            assert!(
                (ExecutionTier::None as i8) < ExecutionTier::Liftoff as i8
                    && (ExecutionTier::Liftoff as i8) < ExecutionTier::Turbofan as i8,
                "Assume an order on execution tiers"
            )
        };
        let slot_idx = declared_function_index(self.module(), code.index()) as u32;
        let prior_code = *self.code_table.index(slot_idx as usize);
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
        if self.should_update_code_table(code, prior_code, for_deopt) {
            *self.code_table.index(slot_idx as usize).m() = code;
            if !prior_code.is_null() {
                // Code in the code table is always live, so `add_ref` can be used instead
                // of `add_ref_if_not_dying`.
                WasmCodeRefScope::add_ref(prior_code);
                // The code is added to the current {WasmCodeRefScope}, hence the ref
                // count cannot drop to zero here.
                prior_code.dec_ref_on_live_code();
            }
            self.patch_jump_tables_locked(
                slot_idx,
                code.instruction_start(),
                code.instruction_start(),
                code.signature_hash(),
            );
        } else {
            // The code tables does not hold a reference to the code, hence decrement
            // the initial ref count of 1. The code was added to the
            // {WasmCodeRefScope} though, so it cannot die here.
            code.dec_ref_on_live_code();
        }
        code
    }

    pub unsafe fn should_update_code_table(
        &self,
        new_code: Ptr<WasmCode>,
        prior_code: Ptr<WasmCode>,
        for_deopt: bool,
    ) -> bool {
        // DCHECK_IMPLIES(for_deopt, v8_flags.wasm_deopt && new_code->is_liftoff());
        if matches!(new_code.for_debugging(), ForDebugging::ForStepping) {
            // Never install stepping code.
            return false;
        }
        if matches!(self.debug_state, DebugState::Debugging) {
            if matches!(new_code.for_debugging(), ForDebugging::NotForDebugging) {
                // In debug state, only install debug code.
                return false;
            }
            if !prior_code.is_null() && prior_code.for_debugging() as i32 > new_code.for_debugging() as i32 {
                // In debug state, install breakpoints over normal debug code.
                return false;
            }
        }
        // In kNoDebugging:
        // Install if the tier is higher than before or we replace debugging code with
        // non-debugging code. Also allow installing a lower tier if we are
        // deopting.
        if !prior_code.is_null()
            && matches!(prior_code.for_debugging(), ForDebugging::NotForDebugging)
            && prior_code.tier() as i8 > new_code.tier() as i8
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
    pub unsafe fn reinstall_debug_code(&self, code: Ptr<WasmCode>) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        rt::dcheck!(self.p() == code.native_module());
        rt::dcheck!(matches!(code.for_debugging(), ForDebugging::WithBreakpoints));
        rt::dcheck!(!code.is_anonymous());
        // DCHECK_LE(module->num_imported_functions, code->index());
        rt::dcheck!((code.index() as i128) < self.num_functions() as i128);
        // If the module is tiered up by now, do not reinstall debug code.
        if !matches!(self.debug_state, DebugState::Debugging) {
            return;
        }
        let slot_idx = declared_function_index(self.module(), code.index()) as u32;
        let prior_code = *self.code_table.index(slot_idx as usize);
        if !prior_code.is_null() {
            // The code is added to the current {WasmCodeRefScope}, hence the ref
            // count cannot drop to zero here.
            WasmCodeRefScope::add_ref(prior_code);
            prior_code.dec_ref_on_live_code();
        }
        *self.code_table.index(slot_idx as usize).m() = code;
        code.inc_ref();
        self.patch_jump_tables_locked(
            slot_idx,
            code.instruction_start(),
            code.instruction_start(),
            code.signature_hash(),
        );
    }

    pub unsafe fn allocate_for_deserialized_code(&self, total_code_size: usize) -> pair<Vector<u8>, JumpTablesRef> {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let code_space = self.code_allocator.allocate_for_code(self.p(), total_code_size);
        let jump_tables = self.find_jump_tables_for_region_locked(address_region_of(code_space));
        pair::with_u1(code_space, jump_tables)
    }

    pub unsafe fn add_deserialized_code(
        &self,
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
        trapping_instructions_data: Vector<u8>,
        reloc_info: Vector<u8>,
        source_position_table: Vector<u8>,
        inlining_positions: Vector<u8>,
        deopt_data: Vector<u8>,
        kind: WasmCodeKind,
        tier: ExecutionTier,
        effect_handlers: Vector<u8>,
    ) -> unique_ptr<WasmCode, default_delete<WasmCode>> {
        let signature_hash = self.module.signature_hash(get_type_canonicalizer(), index as u32);
        let p = rt::operator_new(size_of::<WasmCode>()).cast::<WasmCode>();
        p.construct(
            self.p(),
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
        unique_ptr::with_ptr(p)
    }

    /// Creates a snapshot of the current state of the code table, along with the
    /// current import statuses that these code objects depend on. This is useful
    /// to get a consistent view of the table (e.g. used by the serializer).
    pub unsafe fn snapshot_code_table(&self, ret: Ptr<PairWasmCodeVector>) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let start = self.code_table.get();
        let end = start.offset(self.module.num_declared_functions as isize);
        let range = vector_of_with_size(start, rt::ptr_diff(end, start) as usize);
        for code in rt::values(range.begin(), range.end()) {
            // Code in the code table is always live, so `add_ref` can be used instead
            // of `add_ref_if_not_dying`.
            if !code.is_null() {
                WasmCodeRefScope::add_ref(code);
            }
        }
        rt::scoped!(vector<WellKnownImport, allocator<WellKnownImport>>, import_statuses = vector::<WellKnownImport, allocator<WellKnownImport>>::with_n(self.module.num_imported_functions as usize));
        let mut i: u32 = 0;
        while i < self.module.num_imported_functions {
            *import_statuses.index_mut(i as usize).m() = self.module.type_feedback.well_known_imports.get(i as i32);
            i += 1;
        }
        *ret.m() = {
            PairWasmCodeVector::with_u1_6::<Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>>(
                Ptr::to(&mut rt::scoped(vector::with_first_first(start, end)).0),
                import_statuses.p(),
            )
        };
    }

    /// Creates a snapshot of all {owned_code}, will transfer new code (if any) to
    /// {owned_code}.
    pub unsafe fn snapshot_all_owned_code(&self, ret: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        if !self.new_owned_code.empty() {
            self.transfer_new_owned_code_locked();
        }
        *ret.m() = vector::new();
        let _all_code = rt::guard(ret);
        ret.reserve(self.owned_code.size());
        let begin = self.owned_code.begin_mut();
        let end = self.owned_code.end_mut();
        while ne(begin, end) {
            'next: {
                let parts = begin.deref();
                let unique_code_ptr = parts.second.p();
                if WasmCodeRefScope::add_ref_if_not_dying(unique_code_ptr.get()).is_null() {
                    break 'next;
                }
                ret.push_back_move(unique_code_ptr.get());
            }
            begin.inc();
        }
        core::mem::forget(_all_code);
    }

    pub unsafe fn get_code(&self, index: u32) -> Ptr<WasmCode> {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let code = *self.code_table.index(declared_function_index(self.module(), index as i32) as usize);
        // Code in the code table is always live, so `add_ref` can be used instead of
        // `add_ref_if_not_dying`.
        if !code.is_null() {
            WasmCodeRefScope::add_ref(code);
        }
        code
    }

    pub unsafe fn has_code(&self, index: u32) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        !(*self.code_table.index(declared_function_index(self.module(), index as i32) as usize)).is_null()
    }

    pub unsafe fn has_code_with_tier(&self, index: u32, tier: ExecutionTier) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        !(*self.code_table.index(declared_function_index(self.module(), index as i32) as usize)).is_null()
            && (*self.code_table.index(declared_function_index(self.module(), index as i32) as usize)).tier() == tier
    }

    /// Protected by {allocation_mutex}.
    /// Does nothing if {source_map} is already populated.
    pub unsafe fn set_wasm_source_map_if_unset(
        &self,
        mut source_map: unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>,
    ) {
        let _source_map = rt::guard(source_map.p());
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        if self.source_map.to_bool() {
            return;
        }
        self.source_map.assign_move::<(), (), ()>(source_map.p());
    }

    pub unsafe fn get_wasm_source_map(&self) -> Ptr<WasmModuleSourceMap> {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        self.source_map.get()
    }

    pub unsafe fn create_empty_jump_table_locked(&self, jump_table_size: i32, type_: JumpTableType) -> Ptr<WasmCode> {
        self.create_empty_jump_table_in_region_locked(jump_table_size, UNRESTRICTED_REGION, type_)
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
        &self,
        jump_table_size: i32,
        region: AddressRegion,
        type_: JumpTableType,
    ) -> Ptr<WasmCode> {
        // Only call this if we really need a jump table.
        rt::dcheck!(0 < jump_table_size);
        let code_space = self.code_allocator.allocate_for_code_in_region(self.p(), jump_table_size as usize, region);
        // DCHECK(!code_space.empty());
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::register_jit_allocation(
                    code_space.begin().raw() as usize,
                    code_space.size(),
                    to_allocation_type(type_),
                    false
                )
            );
            jit_allocation.clear_bytes(0, code_space.size());
        }
        let p = rt::operator_new(size_of::<WasmCode>()).cast::<WasmCode>();
        p.construct(
            /* native_module */ self.p(),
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
            /* trapping_instructions */ Vector::<u8>::new(),
            /* reloc_info */ Vector::<u8>::new(),
            /* source_pos */ Vector::<u8>::new(),
            /* inlining pos */ Vector::<u8>::new(),
            /* deopt data */ Vector::<u8>::new(),
            /* kind */ WasmCodeKind::JumpTable,
            /* tier */ ExecutionTier::None,
            /* for_debugging */ ForDebugging::NotForDebugging,
            /* signature_hash */ 0,
            Vector::new(),
            false,
        );
        rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, code = unique_ptr::<WasmCode, default_delete<WasmCode>>::with_ptr(p)); // effect handlers
        self.publish_code_locked(unique_ptr::new_move(code.p()), *NO_ASSUMPTIONS.p(), false)
    }

    /// Hold the {allocation_mutex} when calling one of these methods.
    /// {slot_index} is the index in the declared functions, i.e. function index
    /// minus the number of imported functions.
    /// The {code_pointer_table_target} will be used to update the code pointer
    /// table. It should usually be the same as target, except for jump to the lazy
    /// compile table which doesn't have the bti instruction on ARM and is thus not
    /// a valid target for indirect branches.
    pub unsafe fn patch_jump_tables_locked(
        &self,
        slot_index: u32,
        target: usize,
        code_pointer_table_target: usize,
        signature_hash: usize,
    ) {
        get_process_wide_wasm_code_pointer_table().set_entrypoint_and_signature(
            *self.code_pointer_handles.index(slot_index as usize),
            code_pointer_table_target,
            signature_hash,
        );
        for code_space_data in rt::each(self.code_space_data.begin_mut().__i, self.code_space_data.end_mut().__i) {
            // TODO(sroettger): need to unlock both jump tables together
            rt::dcheck!(code_space_data.jump_table.is_null() || !code_space_data.far_jump_table.is_null());
            if code_space_data.jump_table.is_null() {
                continue;
            }
            rt::object!(
                WritableJumpTablePair,
                writable_jump_tables = ThreadIsolation::lookup_jump_table_allocations(
                    code_space_data.jump_table.instruction_start(),
                    code_space_data.jump_table.instructions_size as usize,
                    code_space_data.far_jump_table.instruction_start(),
                    code_space_data.far_jump_table.instructions_size as usize
                )
            );
            self.patch_jump_table_locked(writable_jump_tables, code_space_data, slot_index, target);
        }
    }

    pub unsafe fn patch_jump_table_locked(
        &self,
        jump_table_pair: Ptr<WritableJumpTablePair>,
        code_space_data: Ptr<CodeSpaceData>,
        slot_index: u32,
        target: usize,
    ) {
        rt::dcheck!(!code_space_data.jump_table.is_null());
        rt::dcheck!(!code_space_data.far_jump_table.is_null());
        // DCHECK_LT(slot_index, module->num_declared_functions);
        let jump_table_slot = code_space_data
            .jump_table
            .instruction_start()
            .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_index) as usize);
        let far_jump_table_offset = JumpTableAssembler::far_jump_slot_index_to_offset(
            (BuiltinLookup::builtin_count() as u32).wrapping_add(slot_index),
        );
        // Only pass the far jump table start if the far jump table actually has a
        // slot for this function index (i.e. does not only contain runtime stubs).
        let has_far_jump_slot = (far_jump_table_offset as usize) < code_space_data.far_jump_table.instructions().size();
        let far_jump_table_start = code_space_data.far_jump_table.instruction_start();
        let far_jump_table_slot: usize = if has_far_jump_slot {
            far_jump_table_start.wrapping_add(far_jump_table_offset as usize)
        } else {
            NULL_ADDRESS
        };
        JumpTableAssembler::patch_jump_table_slot(jump_table_pair, jump_table_slot, far_jump_table_slot, target);
        rt::dcheck!((slot_index as usize) < self.code_pointer_handles_size);
    }

    /// Called by the {WasmCodeAllocator} to register a new code space.
    pub unsafe fn add_code_space_locked(&self, region: AddressRegion) {
        // We do not need a code space if the NativeModule does not hold any
        // functions (wrappers live in the wrapper cache).
        // DCHECK_LT(0, module->num_declared_functions);
        // Each code space must be at least twice as large as the overhead per code
        // space. Otherwise, we are wasting too much memory.
        rt::dcheck!(
            region.size() >= 2usize.wrapping_mul(overhead_per_code_space(self.module().num_declared_functions))
        );
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let mut jump_table: Ptr<WasmCode> = Ptr::null();
        let mut far_jump_table: Ptr<WasmCode> = Ptr::null();
        let num_wasm_functions = self.module.num_declared_functions;
        let is_first_code_space = self.code_space_data.empty();
        // We always need a far jump table, because it contains the runtime stubs.
        let needs_far_jump_table = !self.find_jump_tables_for_region_locked(region).is_valid();
        let needs_jump_table = num_wasm_functions > 0 && needs_far_jump_table;
        if needs_jump_table {
            // Allocate additional jump tables just as big as the first one.
            // This is in particular needed in cctests which add functions to the module
            // after the jump tables are already created (see
            // https://crbug.com/v8/14213).
            let jump_table_size = if is_first_code_space {
                JumpTableAssembler::size_for_number_of_slots(num_wasm_functions)
            } else {
                self.main_jump_table.instructions_size
            } as i32;
            jump_table =
                self.create_empty_jump_table_in_region_locked(jump_table_size, region, JumpTableType::JumpTable);
            check!(
                region.contains(jump_table.instruction_start()),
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
                self.main_far_jump_table.instructions_size
            } as i32;
            far_jump_table =
                self.create_empty_jump_table_in_region_locked(far_jump_table_size, region, JumpTableType::FarJumpTable);
            check!(
                region.contains(far_jump_table.instruction_start()),
                c"region.contains(far_jump_table->instruction_start())"
            );
            let embedded_data = EmbeddedData::from_blob();
            const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
            rt::local!(builtin_addresses, [usize; BuiltinLookup::BUILTIN_COUNT as usize]);
            for i in 0..BuiltinLookup::builtin_count() {
                *builtin_addresses.cast::<usize>().offset(i as isize).m() =
                    embedded_data.instruction_start_of(BuiltinLookup::builtin_for_jumptable_index(i));
            }
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::lookup_jit_allocation(
                    far_jump_table.instruction_start(),
                    far_jump_table.instructions_size as usize,
                    JitAllocationType::WasmFarJumpTable,
                    false
                )
            );
            JumpTableAssembler::generate_far_jump_table(
                jit_allocation,
                far_jump_table.instruction_start(),
                builtin_addresses.cast(),
                BuiltinLookup::builtin_count(),
                num_function_slots,
            );
        }
        if is_first_code_space {
            // This can be updated and accessed without locks, since the addition of the
            // first code space happens during initialization of the {NativeModule},
            // where no concurrent accesses are possible.
            self.m().main_jump_table = jump_table;
            self.m().main_far_jump_table = far_jump_table;
        }
        self.code_space_data.push_back(Ptr::to(&mut CodeSpaceData { region, jump_table, far_jump_table }));
        if is_first_code_space {
            self.initialize_jump_table_for_lazy_compilation(num_wasm_functions);
        }
        if !jump_table.is_null() && !is_first_code_space {
            // Patch the new jump table(s) with existing functions. If this is the first
            // code space, there cannot be any functions that have been compiled yet.
            let new_code_space_data = self.code_space_data.back_mut();
            // TODO(sroettger): need to create two write scopes? Or have a write scope
            // for multiple allocations.
            rt::object!(
                WritableJumpTablePair,
                writable_jump_tables = ThreadIsolation::lookup_jump_table_allocations(
                    new_code_space_data.jump_table.instruction_start(),
                    new_code_space_data.jump_table.instructions_size as usize,
                    new_code_space_data.far_jump_table.instruction_start(),
                    new_code_space_data.far_jump_table.instructions_size as usize
                )
            );
            for slot_index in 0..num_wasm_functions {
                if !(*self.code_table.index(slot_index as usize)).is_null() {
                    self.patch_jump_table_locked(
                        writable_jump_tables,
                        new_code_space_data,
                        slot_index,
                        (*self.code_table.index(slot_index as usize)).instruction_start(),
                    );
                } else if !self.lazy_compile_table.is_null() {
                    // Use the main jump table as the target so that we don't have to add a
                    // landing pad instruction to the lazy compile table entries.
                    let main_jump_table_target = self
                        .main_jump_table
                        .instruction_start()
                        .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_index) as usize);
                    self.patch_jump_table_locked(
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
    pub wire_bytes: shared_ptr<UniqueArray<u8>>,
}

rt::derives!(NativeModuleWireBytesStorage, base: WireBytesStorage);

impl NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.wire_bytes.destroy();
        WireBytesStorage::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut wire_bytes: shared_ptr<UniqueArray<u8>>) -> Self {
        let _wire_bytes = rt::guard(wire_bytes.p());
        let mut this = Self { base: WireBytesStorage::new(), wire_bytes: shared_ptr::new_move(wire_bytes.p()) };
        this.vptr = Ptr::new(rt::table!(NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_code(&self, ref_: WireBytesRef) -> Vector<u8> {
        Vector::from_span(
            rt::scoped(atomic_load(self.wire_bytes.p())).0.subspan(ref_.offset() as usize, ref_.length() as usize),
        )
    }

    #[inline]
    pub unsafe fn get_module_bytes(&self) -> optional_3<ModuleWireBytes> {
        optional_3::<ModuleWireBytes>::with_u8(rt::scoped(atomic_load(self.wire_bytes.p())).0.as_span())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleWireBytesStorageVtable {
    pub destroy: unsafe fn(*mut NativeModuleWireBytesStorage),
    pub delete: unsafe fn(*mut NativeModuleWireBytesStorage),
    pub get_code: unsafe fn(*const NativeModuleWireBytesStorage, usize) -> Vector<u8>,
    pub get_module_bytes: unsafe fn(*const NativeModuleWireBytesStorage) -> optional_3<ModuleWireBytes>,
}

pub static NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(rt::VTable<NativeModuleWireBytesStorageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NativeModuleWireBytesStorageVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_code: |p0, p1| unsafe { (*p0).get_code(rt::same_bytes(p1)) },
            get_module_bytes: |p0| unsafe { (*p0).get_module_bytes() },
        },
    },));

impl NativeModule {
    pub unsafe fn set_wire_bytes(&self, wire_bytes: Ptr<UniqueArray<u8>>) {
        rt::scoped!(
            shared_ptr<UniqueArray<u8>>,
            shared_wire_bytes = make_shared_with_arg::<UniqueArray<u8>, _, _>(wire_bytes)
        );
        atomic_store(self.wire_bytes.p(), shared_ptr::new_copy(shared_wire_bytes));
        if !shared_wire_bytes.empty() {
            self.compilation_state.set_wire_bytes_storage(shared_ptr::from_shared_ptr(Ptr::to(
                &mut rt::scoped(make_shared_with_arg::<NativeModuleWireBytesStorage, shared_ptr<UniqueArray<u8>>, _>(
                    shared_wire_bytes.p(),
                ))
                .0,
            )));
        }
    }

    /// Transfer owned code from {new_owned_code} to {owned_code}.
    pub unsafe fn transfer_new_owned_code_locked(&self) {
        // DCHECK(!new_owned_code.empty());
        // Sort the {new_owned_code} vector reversed, such that the position of the
        // previously inserted element can be used as a hint for the next element. If
        // elements in {new_owned_code} are adjacent, this will guarantee
        // constant-time insertion into the map.
        sort_with_comp_2::<
            _,
            unique_ptr<WasmCode, default_delete<WasmCode>>,
            Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
            UnwrapIterImplWasmCode,
        >(
            self.new_owned_code.begin_mut(),
            self.new_owned_code.end_mut(),
            |a: unique_ptr<WasmCode, default_delete<WasmCode>>, b: unique_ptr<WasmCode, default_delete<WasmCode>>| {
                a.instruction_start() > b.instruction_start()
            },
        );
        let mut insertion_hint = self.owned_code.end_mut();
        for code in rt::each(self.new_owned_code.begin_mut().__i, self.new_owned_code.end_mut().__i) {
            // DCHECK_EQ(0, owned_code.count(code->instruction_start()));
            // Check plausibility of the insertion hint.
            // DCHECK(insertion_hint == owned_code.end() || insertion_hint->first > code->instruction_start());
            insertion_hint = self.owned_code.emplace_hint::<usize, unique_ptr<WasmCode, default_delete<WasmCode>>, allocator<__tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>>(MapConstIteratorWasmCodeUniquePtr::from___value_type_tree_iterator(insertion_hint), Ptr::to(&mut code.instruction_start()), code);
        }
        self.new_owned_code.clear_2();
    }

    pub unsafe fn lookup(&self, pc: usize) -> Ptr<WasmCode> {
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        if !self.new_owned_code.empty() {
            self.transfer_new_owned_code_locked();
        }
        let iter = self.owned_code.upper_bound_mut::<__tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>(pc.p());
        if map::eq(iter, self.owned_code.begin_mut()) {
            return Ptr::null();
        }
        iter.dec();
        let candidate = iter.arrow().second.get();
        // DCHECK_EQ(candidate->instruction_start(), iter->first);
        if !candidate.contains(pc) {
            return Ptr::null();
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
    pub unsafe fn find_jump_tables_for_region_locked(&self, code_region: AddressRegion) -> JumpTablesRef {
        let jump_table_usable = move |jump_table: Ptr<WasmCode>| -> bool {
            // We only ever need to check for suitable jump tables if
            // {NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES} is true.
            let table_start = jump_table.instruction_start();
            let table_end = table_start.wrapping_add(jump_table.instructions().size());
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
        for code_space_data in rt::each(self.code_space_data.begin().__i, self.code_space_data.end().__i) {
            rt::dcheck!(code_space_data.jump_table.is_null() || !code_space_data.far_jump_table.is_null());
            if code_space_data.far_jump_table.is_null() {
                continue;
            }
            // Only return these jump tables if they are reachable from the whole
            // {code_region}.
            if Self::NEEDS_FAR_JUMPS_BETWEEN_CODE_SPACES
                && (!jump_table_usable(code_space_data.far_jump_table)
                    || (!code_space_data.jump_table.is_null() && !jump_table_usable(code_space_data.jump_table)))
            {
                continue;
            }
            return JumpTablesRef {
                jump_table_start: if !code_space_data.jump_table.is_null() {
                    code_space_data.jump_table.instruction_start()
                } else {
                    NULL_ADDRESS
                },
                far_jump_table_start: code_space_data.far_jump_table.instruction_start(),
            };
        }
        JumpTablesRef { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS }
    }

    /// Get the call target in the jump table previously looked up via
    /// {find_jump_tables_for_region_locked}.
    pub unsafe fn get_near_call_target_for_function(&self, func_index: u32, jump_tables: Ptr<JumpTablesRef>) -> usize {
        rt::dcheck!(jump_tables.is_valid());
        let slot_offset = jump_table_offset(self.module(), func_index as i32) as u32;
        jump_tables.jump_table_start.wrapping_add(slot_offset as usize)
    }

    /// Get the slot offset in the far jump table that jumps to the given builtin.
    pub unsafe fn get_jump_table_entry_for_builtin(&self, builtin: Builtin, jump_tables: Ptr<JumpTablesRef>) -> usize {
        rt::dcheck!(jump_tables.is_valid());
        let index = BuiltinLookup::jumptable_index_for_builtin(builtin);
        let offset = JumpTableAssembler::far_jump_slot_index_to_offset(index as u32);
        jump_tables.far_jump_table_start.wrapping_add(offset as usize)
    }

    /// Reverse lookup from a given call target (which must be a jump table slot)
    /// to a function index.
    pub unsafe fn get_function_index_from_jump_table_slot(&self, slot_address: usize) -> u32 {
        rt::object!(code_refs = WasmCodeRefScope::construct());
        let code = self.lookup(slot_address);
        rt::dcheck!(!code.is_null());
        rt::dcheck!(matches!(code.kind(), WasmCodeKind::JumpTable));
        let slot_offset = slot_address.wrapping_sub(code.instruction_start()) as u32;
        let slot_idx = JumpTableAssembler::slot_offset_to_index(slot_offset);
        // DCHECK_LT(slot_idx, module->num_declared_functions);
        rt::dcheck!(
            slot_address
                == code
                    .instruction_start()
                    .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot_idx) as usize)
        );
        self.module.num_imported_functions.wrapping_add(slot_idx)
    }

    pub unsafe fn create_indirect_call_target_to_function_index_map(&self, ret: Ptr<FlatHashMapU32WasmCodePointer>) {
        *ret.m() = FlatHashMapU32WasmCodePointer::new_2();
        let _lookup_map = rt::guard(ret);
        let mut func_index = self.num_imported_functions();
        while func_index < self.num_functions() {
            raw_hash_set_2::<FlatHashMapPolicy<WasmCodePointer, u32>>::emplace::<
                WasmCodePointer,
                Ptr<u32>,
                u32,
                Hash<WasmCodePointer>,
            >(&*ret, Ptr::to(&mut self.get_code_pointer_handle(func_index as i32)), func_index.p());
            func_index = func_index.wrapping_add(1);
        }
        core::mem::forget(_lookup_map);
    }

    /// Returns the builtin that corresponds to the given address (which
    /// must be a far jump table slot). Returns {kNoBuiltinId} on failure.
    pub unsafe fn get_builtin_in_jumptable_slot(&self, target: usize) -> Builtin {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        for code_space_data in rt::each(self.code_space_data.begin().__i, self.code_space_data.end().__i) {
            if !code_space_data.far_jump_table.is_null() && code_space_data.far_jump_table.contains(target) {
                let offset = target.wrapping_sub(code_space_data.far_jump_table.instruction_start()) as u32;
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

    pub unsafe fn get_code_pointer_handle(&self, index: i32) -> WasmCodePointer {
        rt::dcheck!(!(index != ANONYMOUS_FUNC_INDEX) || index >= 0);
        if index == ANONYMOUS_FUNC_INDEX || (index as u32) < self.module.num_imported_functions {
            // TODO(sroettger): do ImportWrappers need a code pointer handle?
            return INVALID_WASM_CODE_POINTER;
        }
        *self.code_pointer_handles.index(declared_function_index(self.module.get(), index) as usize)
    }

    pub unsafe fn destroy(&self) {
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"Deleting native module: %p\n".p(), rt::va!(self.p()));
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
        self.compilation_state.cancel_compilation();
        if V8_FLAGS.print_wasm_offheap_memory_size.to_value() {
            // Print the current memory consumption of both this Module *and* the whole
            // engine before freeing this module. In a benchmark with a single module
            // this will probably be the high watermark of memory usage for the whole
            // engine.
            self.print_current_memory_consumption_estimate();
            get_wasm_engine().print_current_memory_consumption_estimate();
        }
        get_wasm_engine().free_native_module(self.p());
        // If experimental PGO support is enabled, serialize the PGO data now.
        if V8_FLAGS.wasm_pgo_to_file.to_value() {
            dump_profile_to_file(self.module.get(), self.wire_bytes(), self.tiering_budgets.get());
        }
        self.free_code_pointer_table_handles();
        self.stack_entry_wrappers.destroy_2();
        self.stack_wrapper_mutex.destroy();
        self.counter_updates.destroy();
        self.coverage_data.destroy();
        self.fast_api_data.destroy();
        self.code_allocator.destroy();
        self.names_provider.destroy::<(), (), (), ()>();
        self.source_map.destroy::<(), (), (), ()>();
        self.debug_info.destroy::<(), (), (), ()>();
        self.code_space_data.destroy();
        self.code_pointer_handles.destroy();
        self.code_table.destroy();
        self.new_owned_code.destroy_2();
        self.owned_code.destroy();
        self.allocation_mutex.destroy();
        self.tiering_budgets.destroy();
        self.compilation_state.destroy::<(), (), (), ()>();
        self.wire_bytes.destroy();
        self.module.destroy();
        self.compile_imports.destroy();
        self.engine_scope.destroy();
    }
}

pub unsafe fn get_page_allocator() -> Ptr<PageAllocator> { get_platform_page_allocator() }

impl WasmCodeManager {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self) {
        self.m().max_committed_code_space =
            V8_FLAGS.wasm_max_committed_code_mb.to_value().wrapping_mul(MB as u32) as usize;
        self.m().total_committed_code_space = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().critical_committed_code_space =
            atomic::<usize, __atomic_base<usize>>::from_value(self.max_committed_code_space / 2);
        self.native_modules_mutex.construct();
        self.lookup_map.construct();
        self.m().next_code_space_hint = atomic::<usize, __atomic_base<usize>>::from_value(
            get_platform_page_allocator().get_random_mmap_addr().raw() as usize,
        );
        // Check that --wasm-max-code-space-size-mb is not set bigger than the default
        // value. Otherwise we run into DCHECKs or other crashes later.
        if !(DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB >= V8_FLAGS.wasm_max_code_space_size_mb.to_value()) {
            fatal_no_security_impact(
                c"kDefaultMaxWasmCodeSpaceSizeMb >= v8_flags.wasm_max_code_space_size_mb".p(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn destroy(&self) {
        // No more committed code space.
        // DCHECK_EQ(0, total_committed_code_space.load());
        self.lookup_map.destroy_3::<allocator<TreeNodeUsizePairUsize>>();
        self.native_modules_mutex.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn commit(&self, region: AddressRegion) {
        rt::dcheck!(is_aligned(region.begin(), commit_page_size()));
        rt::dcheck!(is_aligned(region.size(), commit_page_size()));
        // Reserve the size. Use CAS loop to avoid overflow on
        // {total_committed_code_space}.
        let mut old_value = self.total_committed_code_space.load(MEMORY_ORDER_SEQ_CST);
        loop {
            rt::dcheck!(self.max_committed_code_space >= old_value);
            if region.size() > self.max_committed_code_space.wrapping_sub(old_value) {
                let oom_detail = FormattedString::<tuple_0>::new()
                    .shl_i8_2::<18>(Ptr::new(rt::literal(b"trying to commit \0")))
                    .shl::<_, TupleI8ArrayUsize_17, ()>(region.size())
                    .shl_i8::<21, TupleI8ArrayI8Usize_4, __integer_sequence_2>(Ptr::new(rt::literal(
                        b", already committed \0",
                    )))
                    .shl::<_, TupleI8ArrayUsizeFormattedStringPartI8Array_2, ()>(old_value);
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"Exceeding maximum wasm committed code space".p(),
                    Ptr::to(&mut OOMDetails {
                        is_heap_oom: false,
                        detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                    }),
                );
            }
            if self.total_committed_code_space.compare_exchange_weak(
                old_value.p(),
                old_value.wrapping_add(region.size()),
                MEMORY_ORDER_SEQ_CST,
            ) {
                break;
            }
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"Setting rwx permissions for 0x%lx:0x%lx\n".p(), rt::va!(region.begin(), region.end()));
        }
        let success = get_page_allocator().dyn_recommit_pages(
            Ptr::new(region.begin() as *mut rt::c_void),
            region.size(),
            PageAllocatorPermission::ReadWriteExecute,
        );
        if !success {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<14>(Ptr::new(rt::literal(b"region size: \0")))
                .shl::<_, TupleI8ArrayUsize_16, ()>(region.size());
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Commit wasm code space".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit(&self, region: AddressRegion) {
        let allocator = get_page_allocator();
        rt::dcheck!(is_aligned(region.begin(), allocator.commit_page_size()));
        rt::dcheck!(is_aligned(region.size(), allocator.commit_page_size()));
        self.total_committed_code_space.fetch_sub(region.size(), MEMORY_ORDER_SEQ_CST);
        // DCHECK_LE(region.size(), old_committed);
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"Decommitting system pages 0x%lx:0x%lx\n".p(), rt::va!(region.begin(), region.end()));
        }
        if !allocator.decommit_pages(Ptr::new(region.begin() as *mut rt::c_void), region.size()) {
            // Decommit can fail in near-OOM situations.
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<14>(Ptr::new(rt::literal(b"region size: \0")))
                .shl::<_, TupleI8ArrayUsize_16, ()>(region.size());
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Decommit Wasm code space".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
    }

    pub unsafe fn assign_range(&self, region: AddressRegion, native_module: Ptr<NativeModule>) {
        let _lock = rt::scoped(MutexGuard::new(self.native_modules_mutex.p()));
        self.lookup_map.insert_pair(Ptr::to(&mut make_pair::<
            usize,
            pair<usize, Ptr<NativeModule>>,
            _,
            _,
            usize,
            pair<usize, Ptr<NativeModule>>,
        >(
            region.begin(),
            make_pair::<usize, Ptr<Ptr<NativeModule>>, _, _, usize, Ptr<NativeModule>>(region.end(), native_module),
        )));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn try_allocate(&self, ret: Ptr<VirtualMemory>, mut size: usize) {
        let page_allocator = get_page_allocator();
        rt::dcheck!(size > 0);
        let allocate_page_size = page_allocator.allocate_page_size();
        size = round_up_usize(size, allocate_page_size as isize);
        let hint = self.next_code_space_hint.fetch_add(size, MEMORY_ORDER_RELAXED);
        // When we start exposing Wasm in jitless mode, then the jitless flag
        // will have to determine whether we set MapAsJittable or not.
        // DCHECK(!v8_flags.jitless);
        rt::object!(
            mem = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                size,
                PageAllocatorAllocationHint::new().with_address(Ptr::new(hint as *mut rt::c_void)),
                allocate_page_size,
                PageAllocatorPermission::NoAccessWillJitLater
            )
        );
        if !mem.is_reserved() {
            // Try resetting {next_code_space_hint}, which might fail if another thread
            // bumped it in the meantime.
            let mut bumped_hint = hint.wrapping_add(size);
            self.next_code_space_hint.compare_exchange_weak(bumped_hint.p(), hint, MEMORY_ORDER_RELAXED);
            ret.construct();
            return;
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"VMem alloc: 0x%lx:0x%lx (%zu)\n".p(), rt::va!(mem.address(), mem.end(), mem.size()));
        }
        if mem.address() != hint {
            // If the hint was ignored, just store the end of the new vmem area
            // unconditionally, potentially racing with other concurrent allocations (it
            // does not really matter which end pointer we keep in that case).
            self.next_code_space_hint.store(mem.end(), MEMORY_ORDER_RELAXED);
        }
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        let success: bool = if Self::memory_protection_keys_enabled() {
            if ThreadIsolation::enabled() {
                ThreadIsolation::make_executable(mem.address(), mem.size())
            } else {
                MemoryProtectionKey::set_permissions_and_key(
                    *mem.region(),
                    PagePermissions::ReadWriteExecute,
                    RwxMemoryWriteScope::memory_protection_key(),
                )
            }
        } else {
            set_permissions(get_page_allocator(), mem.address(), mem.size(), PageAllocatorPermission::ReadWriteExecute)
        };
        if !success {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<14>(Ptr::new(rt::literal(b"region size: \0")))
                .shl::<_, TupleI8ArrayUsize_16, ()>(mem.size());
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Make wasm code space executable".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
        page_allocator.dyn_discard_system_pages(Ptr::new(mem.address() as *mut rt::c_void), mem.size());
        ThreadIsolation::register_jit_page(mem.address(), mem.size());
        ret.construct_move(mem);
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
    pub unsafe fn estimate_native_module_code_size(module: Ptr<WasmModule>) -> usize {
        let mut code_section_length: i32 = 0;
        if module.num_declared_functions > 0 {
            // DCHECK_EQ(module->functions.size(), module->num_imported_functions + module->num_declared_functions);
            let first_fn = module.functions.index(module.num_imported_functions as usize);
            let last_fn = module.functions.back();
            code_section_length = last_fn.code.end_offset().wrapping_sub(first_fn.code.offset()) as i32;
        }
        Self::estimate_native_module_code_size_i32(module.num_declared_functions as i32, code_section_length as usize)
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
        let mut size_of_liftoff: usize = if V8_FLAGS.liftoff.to_value() {
            overhead_per_function_liftoff
                .wrapping_mul(num_functions as usize)
                .wrapping_add(LIFTOFF_CODE_SIZE_MULTIPLIER.wrapping_mul(code_section_length))
        } else {
            0
        };
        // Expect that typically not more than half of the functions are actually
        // compiled.
        if V8_FLAGS.wasm_lazy_compilation.to_value() {
            size_of_liftoff /= 2;
        }
        // With dynamic tiering we don't expect to compile more than 25% with
        // TurboFan. If there is no liftoff though then all code will get generated
        // by TurboFan.
        if V8_FLAGS.liftoff.to_value() && V8_FLAGS.wasm_dynamic_tiering.to_value() {
            size_of_turbofan /= 4;
        }
        lazy_compile_table_size.wrapping_add(size_of_liftoff).wrapping_add(size_of_turbofan)
    }

    /// Estimate the size of metadata needed for the NativeModule, excluding
    /// generated code. This data is stored on the C++ heap.
    pub unsafe fn estimate_native_module_meta_data_size(module: Ptr<WasmModule>) -> usize {
        let wasm_module_estimate = module.estimate_stored_size();
        let num_wasm_functions = module.num_declared_functions;
        // TODO(wasm): Include wire bytes size.
        // NativeModule struct
        // code table size
        let native_module_estimate: usize = size_of::<NativeModule>()
            + size_of::<Ptr<WasmCode>>() * num_wasm_functions as usize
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
pub unsafe fn get_current_isolate_for_gc() -> Ptr<Isolate> {
    // If we have entered an isolate, run GC in that isolate.
    let isolate = Isolate::try_get_current();
    if !isolate.is_null() {
        // Note: instead of failing, this CHECK could also crash if `isolate` was
        // deallocated in the meantime (and hence is *not* the current isolate).
        let _cmp = cmp_eq_impl_lhs_thread_id(isolate.thread_id(), ThreadId::current());
        rt::check!(_cmp, v8_fatal, c"isolate->thread_id() == base::ThreadId::Current()");
        return isolate;
    }
    Ptr::null()
}

impl WasmCodeManager {
    pub unsafe fn new_native_module(
        &self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        code_size_estimate: usize,
        mut module: shared_ptr<WasmModule>,
    ) -> shared_ptr<NativeModule> {
        let _module = rt::guard(module.p());
        if self.total_committed_code_space.load(MEMORY_ORDER_SEQ_CST)
            > self.critical_committed_code_space.load(MEMORY_ORDER_SEQ_CST)
        {
            // Flush Liftoff code and record the flushed code size.
            if V8_FLAGS.flush_liftoff_code.to_value() {
                get_wasm_engine().flush_liftoff_code();
            }
            let isolate = get_current_isolate_for_gc();
            if !isolate.is_null() {
                isolate.heap_mut().memory_pressure_notification(MemoryPressureLevel::Critical, true);
            }
            let committed = self.total_committed_code_space.load(MEMORY_ORDER_SEQ_CST);
            rt::dcheck!(self.max_committed_code_space >= committed);
            self.critical_committed_code_space.store(
                committed.wrapping_add(self.max_committed_code_space.wrapping_sub(committed) / 2),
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
            reservation_size_for_wasm_code(code_size_estimate, module.num_declared_functions as i32, 0);
        // DCHECK_EQ(code_vmem_size == 0, module->num_declared_functions == 0);
        // The '--wasm-max-initial-code-space-reservation' testing flag can be used to
        // reduce the maximum size of the initial code space reservation (in MB).
        if V8_FLAGS.wasm_max_initial_code_space_reservation.to_value() > 0
            && V8_FLAGS.wasm_max_initial_code_space_reservation.to_value() as usize <= code_vmem_size / MB as usize
        {
            let flag_max_bytes =
                (V8_FLAGS.wasm_max_initial_code_space_reservation.to_value() as usize).wrapping_mul(MB as usize);
            let min_bytes: usize = 2usize.wrapping_mul(overhead_per_code_space(module.num_declared_functions));
            code_vmem_size = flag_max_bytes.max(min_bytes);
        }
        rt::object!(code_space = VirtualMemory::construct());
        let mut code_space_region = AddressRegion::new();
        if code_vmem_size != 0 {
            {
                rt::object!(VirtualMemory, t = self.try_allocate(code_vmem_size));
                code_space.assign_move(t);
            }
            if !code_space.is_reserved() && !get_current_isolate_for_gc().is_null() {
                let isolate_for_gc = get_current_isolate_for_gc();
                isolate_for_gc.heap_mut().allocator().retry_custom_allocate(
                    rt::function_ref!({
                        let code_vmem_size = code_vmem_size.p();
                        move || -> bool {
                            {
                                rt::object!(VirtualMemory, t = self.try_allocate(*code_vmem_size));
                                code_space.assign_move(t);
                            }
                            code_space.is_reserved()
                        }
                    }),
                    AllocationType::Old,
                    GarbageCollectionReason::AllocationFailure,
                );
            }
            if !code_space.is_reserved() {
                let oom_detail = FormattedString::<tuple_0>::new()
                    .shl_i8_2::<47>(Ptr::new(rt::literal(b"NewNativeModule cannot allocate code space of \0")))
                    .shl::<_, TupleI8ArrayUsize_21, ()>(code_vmem_size)
                    .shl_i8::<7, TupleI8ArrayI8Usize_8, __integer_sequence_2>(Ptr::new(rt::literal(b" bytes\0")));
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"Allocate initial wasm code space".p(),
                    Ptr::to(&mut OOMDetails {
                        is_heap_oom: false,
                        detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                    }),
                );
            }
            code_space_region = *code_space.region();
            rt::dcheck!(code_vmem_size <= code_space.size());
        }
        let mut ret_ = <shared_ptr<NativeModule>>::new();
        let _ret = rt::guard(ret_.p());
        {
            let p = rt::operator_new(size_of::<NativeModule>()).cast::<NativeModule>();
            rt::object!(t = CompileTimeImports::construct_move(compile_imports));
            rt::object!(t_2 = VirtualMemory::construct_move(code_space));
            p.construct(enabled_features, detected_features, t, t_2, shared_ptr::new_move(module.p()), ret_.p());
        }
        // The constructor initialized the shared_ptr.
        // DCHECK_NOT_NULL(ret);
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(
                c"New NativeModule %p: Mem: 0x%lx,+%zu\n".p(),
                rt::va!(ret_.get(), code_space_region.begin(), code_space_region.size()),
            );
        }
        let _lock = rt::scoped(MutexGuard::new(self.native_modules_mutex.p()));
        self.lookup_map.insert_pair(Ptr::to(&mut make_pair::<
            usize,
            pair<usize, Ptr<NativeModule>>,
            _,
            _,
            usize,
            pair<usize, Ptr<NativeModule>>,
        >(
            code_space_region.begin(),
            make_pair::<usize, Ptr<NativeModule>, _, _, usize, Ptr<NativeModule>>(code_space_region.end(), ret_.get()),
        )));
        core::mem::forget(_ret);
        ret_
    }
}

impl NativeModule {
    /// Sample the current code size of this modules to the given counters.
    pub unsafe fn sample_code_size(&self, counters: Ptr<Counters>) {
        let code_size = self.code_allocator.committed_code_space();
        let code_size_mb = (code_size / MB as usize) as i32;
        counters.wasm_module_code_size_mb().add_sample(code_size_mb);
        let code_size_kb = (code_size / KB as usize) as i32;
        counters.wasm_module_code_size_kb().add_sample(code_size_kb);
        // Record the size of metadata.
        let metadata_histogram = counters.wasm_module_metadata_size_kb();
        if metadata_histogram.enabled() {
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
            let metadata_size_kb = (self.estimate_current_memory_consumption() / KB as usize) as i32;
            metadata_histogram.add_sample(metadata_size_kb);
        }
        // If this is a wasm module of >= 2MB, also sample the freed code size,
        // absolute and relative. Small modules are unlikely to trigger GC anyway.
        let generated_size = self.code_allocator.generated_code_size();
        if generated_size >= (2 * MB) as usize {
            let freed_size = self.code_allocator.freed_code_size();
            rt::dcheck!(freed_size <= generated_size);
            let freed_percent = (100usize.wrapping_mul(freed_size) / generated_size) as i32;
            counters.wasm_module_freed_code_size_percent().add_sample(freed_percent);
        }
    }

    pub unsafe fn add_compiled_code(&self, result: Ptr<WasmCompilationResult>) -> UnpublishedWasmCode {
        rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, code = self.add_compiled_code_vector(Vector::with_data(result, 1)));
        UnpublishedWasmCode::new_move(code.index_mut(0))
    }

    pub unsafe fn add_compiled_code_vector(
        &self,
        ret: Ptr<vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>>,
        results: Vector<WasmCompilationResult>,
    ) {
        // DCHECK(!results.empty());
        *ret.m() = vector::new();
        let _generated_code = rt::guard(ret);
        ret.reserve_2(results.size());
        // First, allocate code space for all the results.
        // Never add more than half of a code space at once. This leaves some space
        // for jump tables and other overhead. We could use {overhead_per_code_space},
        // but that's only an approximation, so we are conservative here and never use
        // more than half a code space.
        let max_code_batch_size =
            (V8_FLAGS.wasm_max_code_space_size_mb.to_value().wrapping_mul(MB as u32) / 2) as usize;
        let mut total_code_space: usize = 0;
        for result in rt::each(results.begin(), results.end()) {
            rt::dcheck!(result.succeeded());
            let new_code_space = round_up_i32::<64, { -64 }>(result.code_desc.instr_size) as usize;
            if total_code_space.wrapping_add(new_code_space) > max_code_batch_size {
                // Split off the first part of the {results} vector and process it
                // separately. This method then continues with the rest.
                let split_point = rt::ptr_diff(result, results.begin()) as usize;
                if split_point == 0 {
                    // Fuzzers sometimes hit this by reducing --wasm-max-code-sapce-size-mb
                    // to an unreasonably small value. Make this an OOM to avoid getting a
                    // CHECK failure in this case.
                    if V8_FLAGS.wasm_max_code_space_size_mb.to_value() < DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB / 10 {
                        let oom_detail = FormattedString::<tuple_0>::new()
                            .shl_i8_2::<28>(Ptr::new(rt::literal(b"--wasm-max-code-space-size=\0")))
                            .shl::<_, TupleI8ArrayU32_2, ()>(V8_FLAGS.wasm_max_code_space_size_mb.value());
                        V8::fatal_process_out_of_memory(
                            Ptr::null(),
                            c"A single code object needs more than half of the codespace size".p(),
                            Ptr::to(&mut OOMDetails {
                                is_heap_oom: false,
                                detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                            }),
                        );
                    } else {
                        // Otherwise make this a CHECK failure so we see if this is happening
                        // in the wild or in tests.
                        fatal!(c"A single code object needs more than half of the code space size");
                    }
                }
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, first_results = self.add_compiled_code_vector(results.sub_vector(0, split_point)));
                ret.insert_copy_with_last_move_iterator(
                    __wrap_iter::from_ptr(ret.end_mut()),
                    make_move_iterator(first_results.begin_mut()),
                    make_move_iterator(first_results.end_mut()),
                );
                // Continue processing the rest of the vector. This change to the
                // {results} vector does not invalidate iterators (which are just
                // pointers). In particular, the end pointer stays the same.
                results.add_assign(split_point);
                total_code_space = 0;
            }
            total_code_space = total_code_space.wrapping_add(new_code_space);
        }
        let code_space: Vector<u8>;
        let jump_tables: JumpTablesRef;
        {
            let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
            code_space = self.code_allocator.allocate_for_code(self.p(), total_code_space);
            // Lookup the jump tables to use once, then use for all code objects.
            jump_tables = self.find_jump_tables_for_region_locked(address_region_of(code_space));
        }
        // If we happen to have a {total_code_space} which is bigger than
        // {kMaxCodeSpaceSize}, we would not find valid jump tables for the whole
        // region. If this ever happens, we need to handle this case (by splitting the
        // {results} vector in smaller chunks).
        check!(jump_tables.is_valid(), c"jump_tables.is_valid()");
        rt::scoped!(vector<usize, allocator<usize>>, sizes = vector::<usize, allocator<usize>>::new());
        for result in rt::each(results.begin(), results.end()) {
            sizes.emplace_back_with_arg_6::<i32, _>(round_up_i32::<64, { -64 }>(result.code_desc.instr_size));
        }
        ThreadIsolation::register_jit_allocations(
            code_space.begin().raw() as usize,
            sizes.p(),
            JitAllocationType::WasmCode,
        );
        // Now copy the generated code into the code space and relocate it.
        for result in rt::each(results.begin(), results.end()) {
            // DCHECK_EQ(result.code_desc.buffer, result.instr_buffer->start());
            let code_size = round_up_i32::<64, { -64 }>(result.code_desc.instr_size) as usize;
            let this_code_space = code_space.sub_vector(0, code_size);
            code_space.add_assign(code_size);
            ret.emplace_back_unpublished_wasm_code(
                Ptr::to(
                    &mut rt::scoped(self.add_code_with_code_space(
                        result.func_index,
                        result.code_desc.p(),
                        result.frame_slot_count as i32,
                        result.ool_spill_count as i32,
                        result.tagged_parameter_slots,
                        Vector::from_span_2(result.trapping_instructions_data.as_span()),
                        Vector::from_span_2(result.source_positions.as_span()),
                        Vector::from_span_2(result.inlining_positions.as_span()),
                        Vector::from_span_2(result.deopt_data.as_span()),
                        get_code_kind(result),
                        result.result_tier,
                        result.for_debugging,
                        Vector::from_span_2(result.effect_handlers.as_span()),
                        result.frame_has_feedback_slot,
                        this_code_space,
                        jump_tables.p(),
                    ))
                    .0,
                ),
                result.assumptions.p(),
            );
        }
        // DCHECK_EQ(0, code_space.size());
        // Check that we added the expected amount of code objects, even if we split
        // the {results} vector.
        // DCHECK_EQ(generated_code.capacity(), generated_code.size());
        core::mem::forget(_generated_code);
    }

    /// Set a new debugging state, but don't trigger any recompilation;
    /// recompilation happens lazily.
    pub unsafe fn set_debug_state(&self, new_debug_state: DebugState) {
        let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        self.m().debug_state = new_debug_state;
    }
}

pub unsafe fn should_remove_code(code: Ptr<WasmCode>, filter: RemoveFilter) -> bool {
    if matches!(filter, RemoveFilter::RemoveDebugCode) && matches!(code.for_debugging(), ForDebugging::NotForDebugging)
    {
        return false;
    }
    if matches!(filter, RemoveFilter::RemoveNonDebugCode)
        && !matches!(code.for_debugging(), ForDebugging::NotForDebugging)
    {
        return false;
    }
    if matches!(filter, RemoveFilter::RemoveLiftoffCode) && !code.is_liftoff() {
        return false;
    }
    if matches!(filter, RemoveFilter::RemoveTurbofanCode) && !code.is_turbofan() {
        return false;
    }
    true
}

impl NativeModule {
    /// Remove all compiled code based on the `filter` from the {NativeModule} and
    /// replace it with {compile_lazy} builtins.
    pub unsafe fn remove_compiled_code(&self, filter: RemoveFilter) {
        let num_imports = self.module.num_imported_functions;
        let num_functions = self.module.num_declared_functions;
        {
            let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
            for i in 0..num_functions {
                let code = *self.code_table.index(i as usize);
                if !code.is_null() && should_remove_code(code, filter) {
                    *self.code_table.index(i as usize).m() = Ptr::null();
                    // Add the code to the {WasmCodeRefScope}, so the ref count cannot drop
                    // to zero here. It might in the {WasmCodeRefScope} destructor, though.
                    WasmCodeRefScope::add_ref(code);
                    code.dec_ref_on_live_code();
                    let func_index = i.wrapping_add(num_imports);
                    self.use_lazy_stub_locked(func_index);
                }
            }
            // To avoid lock order inversion, release the {allocation_mutex} before
            // acquiring the {type_feedback.mutex} inside {AllowAnother...} below.
        }
        // When resuming optimized execution after a debugging session ends, or when
        // discarding optimized code that made outdated assumptions, allow another
        // tier-up task to get scheduled.
        if matches!(filter, RemoveFilter::RemoveDebugCode | RemoveFilter::RemoveTurbofanCode) {
            self.compilation_state.allow_another_top_tier_job_for_all_functions();
        }
    }

    /// Returns the code size of all Liftoff compiled functions.
    pub unsafe fn sum_liftoff_code_size_for_testing(&self) -> usize {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        let num_functions = self.module.num_declared_functions;
        let mut codesize_liftoff: usize = 0;
        for i in 0..num_functions {
            let code = *self.code_table.index(i as usize);
            if !code.is_null() && code.is_liftoff() {
                codesize_liftoff = codesize_liftoff.wrapping_add(code.instructions_size());
            }
        }
        codesize_liftoff
    }

    /// Free a set of functions of this module. Uncommits whole pages if possible.
    /// The given vector must be ordered by the instruction start address, and all
    /// {WasmCode} objects must not be used any more.
    /// Should only be called via {WasmEngine::free_dead_code}, so the engine can do
    /// its accounting.
    pub unsafe fn free_code(&self, codes: Vector<Ptr<WasmCode>>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        // Free the code space.
        self.code_allocator.free_code(codes);
        if !self.new_owned_code.empty() {
            self.transfer_new_owned_code_locked();
        }
        let debug_info = self.debug_info.get();
        // Free the {WasmCode} objects. This will also unregister trap handler data.
        for code in rt::values(codes.begin(), codes.end()) {
            // DCHECK_EQ(1, owned_code.count(code->instruction_start()));
            self.owned_code.erase_value_2(Ptr::to(&mut code.instruction_start()));
        }
        // Remove debug side tables for all removed code objects, after releasing our
        // lock. This is to avoid lock order inversion.
        if !debug_info.is_null() {
            debug_info.remove_debug_side_tables(codes);
        }
    }

    /// Retrieve the number of separately reserved code spaces for this module.
    pub unsafe fn get_number_of_code_spaces_for_testing(&self) -> usize {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        self.code_allocator.get_num_code_spaces()
    }

    /// Check whether there is DebugInfo for this NativeModule.
    pub unsafe fn has_debug_info(&self) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        !eq_unique_ptr(self.debug_info, Ptr::null())
    }

    /// Get or create the debug info for this NativeModule.
    pub unsafe fn get_debug_info(&self) -> Ptr<DebugInfo> {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        if !self.debug_info.to_bool() {
            self.debug_info.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_debug_info(self.p())).0));
        }
        self.debug_info.get()
    }

    /// Get or create the NamesProvider. Requires {has_wire_bytes()}.
    pub unsafe fn get_names_provider(&self) -> Ptr<NamesProvider> {
        rt::dcheck!(self.has_wire_bytes());
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
        if !self.names_provider.to_bool() {
            self.names_provider.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_names_provider(self.module.get(), self.wire_bytes())).0,
            ));
        }
        self.names_provider.get()
    }

    /// Returns an approximation of current off-heap memory used by this module.
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>();
        rt::scoped!(shared_ptr<UniqueArray<u8>>, wire_bytes = atomic_load(self.wire_bytes.p()));
        let wire_bytes_size: usize = if wire_bytes.to_bool() { wire_bytes.size() } else { 0 };
        // If wire bytes have not been set yet, a streaming decoder may still be
        // mutating {module}; wait until decoding finishes before reading it.
        if wire_bytes_size > 0 {
            result = result.wrapping_add(self.module.estimate_current_memory_consumption());
            result = result.wrapping_add(wire_bytes_size);
        }
        result = result.wrapping_add(self.compilation_state.estimate_current_memory_consumption());
        // For {tiering_budgets}.
        result = result.wrapping_add(self.module.num_declared_functions as usize * size_of::<u32>());
        let external_storage = self.compile_imports.constants_module().capacity::<{ string::MIN_CAP }>();
        // This is an approximation: the actual number of inline-stored characters
        // is a little less than the result of `sizeof`.
        if external_storage > size_of::<string>() {
            result = result.wrapping_add(external_storage);
        }
        // For fast api call targets.
        result = result.wrapping_add(
            (self.module.num_imported_functions as usize)
                .wrapping_mul(size_of::<atomic<usize, __atomic_base<usize>>>() + size_of::<Ptr<CFunctionInfo>>()),
        );
        let debug_info: Ptr<DebugInfo>;
        {
            let _lock = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
            result = result.wrapping_add(content_size_map(self.owned_code.p()));
            let begin = self.owned_code.begin_mut();
            let end = self.owned_code.end_mut();
            while ne(begin, end) {
                let parts = begin.deref();
                let unique_code_ptr = parts.second.p();
                result = result.wrapping_add(unique_code_ptr.estimate_current_memory_consumption());
                begin.inc();
            }
            result = result.wrapping_add(content_size(self.new_owned_code.p()));
            for code in rt::each(self.new_owned_code.begin_mut().__i, self.new_owned_code.end_mut().__i) {
                result = result.wrapping_add(code.estimate_current_memory_consumption());
            }
            // For {code_table}.
            result = result.wrapping_add(self.module.num_declared_functions as usize * size_of::<Ptr<rt::c_void>>());
            result = result.wrapping_add(content_size(self.code_space_data.p()));
            debug_info = self.debug_info.get();
            if self.source_map.to_bool() {
                result = result.wrapping_add(self.source_map.estimate_current_memory_consumption());
            }
            if self.names_provider.to_bool() {
                result = result.wrapping_add(self.names_provider.estimate_current_memory_consumption());
            }
        }
        result = result.wrapping_add(
            self.counter_updates.estimate_current_memory_consumption().wrapping_sub(size_of::<DelayedCounterUpdates>()),
        );
        {
            let _lock = rt::scoped(MutexGuard::new(self.stack_wrapper_mutex.p()));
            result = result.wrapping_add(content_size_unordered_set(self.stack_entry_wrappers.p()));
            let begin = self.stack_entry_wrappers.begin();
            let end = self.stack_entry_wrappers.end();
            while ne_hash_const_iterator(begin, end) {
                let wrapper = begin.deref();
                result = result.wrapping_add(wrapper.code().estimate_current_memory_consumption());
                begin.inc();
            }
        }
        // We cannot hold the `allocation_mutex` while calling
        // `debug_info->estimate_current_memory_consumption`, as we would run into a
        // lock-order-inversion when acquiring the `mutex`. The reverse order happens
        // when calling `WasmScript::set_break_point_for_function`.
        if !debug_info.is_null() {
            result = result.wrapping_add(debug_info.estimate_current_memory_consumption());
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"NativeModule wire bytes: %zu\n".p(), rt::va!(wire_bytes_size));
            printf(c"NativeModule: %zu\n".p(), rt::va!(result));
        }
        result
    }

    /// Print the current memory consumption estimate to standard output.
    pub unsafe fn print_current_memory_consumption_estimate(&self) {
        // DCHECK(v8_flags.print_wasm_offheap_memory_size);
        printf(c"Off-heap memory size of NativeModule: %zu\n".p(), rt::va!(self.estimate_current_memory_consumption()));
    }
}

impl WasmCodeManager {
    pub unsafe fn free_native_module(&self, owned_code_space: Vector<VirtualMemory>, committed_size: usize) {
        let _lock = rt::scoped(MutexGuard::new(self.native_modules_mutex.p()));
        for code_space in rt::each(owned_code_space.begin(), owned_code_space.end()) {
            rt::dcheck!(code_space.is_reserved());
            if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
                printf(
                    c"VMem Release: 0x%lx:0x%lx (%zu)\n".p(),
                    rt::va!(code_space.address(), code_space.end(), code_space.size()),
                );
            }
            self.lookup_map.erase_value::<TreeNodeUsizePairUsize, allocator<TreeNodeUsizePairUsize>>(Ptr::to(
                &mut code_space.address(),
            ));
            ThreadIsolation::unregister_jit_page(code_space.address(), code_space.size());
            code_space.free();
            rt::dcheck!(!code_space.is_reserved());
        }
        rt::dcheck!(is_aligned(committed_size, commit_page_size()));
        self.total_committed_code_space.fetch_sub(committed_size, MEMORY_ORDER_SEQ_CST);
        // DCHECK_LE(committed_size, old_committed);
    }

    /// Returns the NativeModule that contains the given address. Note that the
    /// returned pointer is borrowed and not reference-counted. Callers MUST ensure
    /// that the target NativeModule is kept alive (e.g. by an active call stack,
    /// owning pointer, or WasmCodeRefScope).
    pub unsafe fn lookup_native_module(&self, pc: usize) -> Ptr<NativeModule> {
        let _lock = rt::scoped(MutexGuard::new(self.native_modules_mutex.p()));
        if self.lookup_map.empty() {
            return Ptr::null();
        }
        let iter = self.lookup_map.upper_bound::<TreeNodeUsizePairUsize>(pc.p());
        if map::eq_tree_const_iterator(iter, self.lookup_map.begin()) {
            return Ptr::null();
        }
        iter.dec();
        let region_start = iter.first;
        let region_end = iter.second.first;
        let candidate = iter.second.second;
        rt::dcheck!(!candidate.is_null());
        if region_start <= pc && pc < region_end { candidate } else { Ptr::null() }
    }

    /// Non-cached version of lookup_code for contexts where no Isolate is available
    /// (e.g., in the disassembler). The caller must have an active
    /// WasmCodeRefScope. Returns a borrowed pointer.
    pub unsafe fn lookup_code(&self, pc: usize) -> Ptr<WasmCode> {
        let candidate = self.lookup_native_module(pc);
        if !candidate.is_null() {
            return candidate.lookup(pc);
        }
        let import_wrapper = get_wasm_import_wrapper_cache().lookup(pc);
        if !import_wrapper.is_null() {
            return import_wrapper;
        }
        get_wasm_stack_entry_wrapper_cache().lookup(pc)
    }

    /// Returns the Wasm code that contains the given address. The result is cached
    /// in the given isolate's lookup cache. Note that the returned pointer is
    /// borrowed and not reference-counted. The {isolate} must not be nullptr.
    pub unsafe fn lookup_code_isolate(&self, isolate: Ptr<Isolate>, pc: usize) -> Ptr<WasmCode> {
        rt::dcheck!(!isolate.is_null());
        // Since NULL_ADDRESS is used as a sentinel value, we should not try
        // to look it up in the cache.
        if pc == NULL_ADDRESS {
            return Ptr::null();
        }
        // Stack walks ask for each frame, but most frames belong to builtins or to
        // JavaScript, and neither is ever in memory of WebAssembly modules. Without
        // this test they would fill the cache, and each miss takes three locks.
        if isolate.heap_mut().code_region().contains(pc) || OffHeapInstructionStream::pc_is_off_heap(isolate, pc) {
            return Ptr::null();
        }
        isolate.wasm_code_look_up_cache().get_cache_entry(pc).code
    }

    /// The referenced {SafepointEntry} is owned by the cache. The next call
    /// to this function must be assumed to invalidate the reference.
    pub unsafe fn lookup_code_and_safepoint(
        &self,
        isolate: Ptr<Isolate>,
        pc: usize,
    ) -> pair<Ptr<WasmCode>, Ptr<SafepointEntry>> {
        let entry = isolate.wasm_code_look_up_cache().get_cache_entry(pc);
        let code = entry.code;
        rt::dcheck!(!code.is_null());
        // For trapping instructions we usually do not emit a safepoint because the
        // frame will be unwound anyway. The exception is debugging code, where the
        // frame might be inspected if "pause on exception" is set.
        // For those instructions, we thus need to explicitly return an empty
        // safepoint; using any previously registered safepoint can lead to crashes
        // when we try to visit spill slots that do not hold tagged values at this
        // point.
        // Evaluate this condition only on demand (the fast path does not need it).
        let expect_safepoint = move || -> bool {
            let is_trapping_instruction = code.is_trapping_instruction(
                pc.wrapping_sub(WasmFrameConstants::TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET as usize),
            );
            !is_trapping_instruction || !matches!(code.for_debugging(), ForDebugging::NotForDebugging)
        };
        if !entry.safepoint_entry.is_initialized() && expect_safepoint() {
            rt::object!(table = SafepointTable::construct(code));
            entry.safepoint_entry.copy_from(table.find_entry(pc));
        }
        pair::with_u1(code, entry.safepoint_entry.p())
    }

    pub unsafe fn flush_code_lookup_cache(&self, isolate: Ptr<Isolate>) { isolate.wasm_code_look_up_cache().flush(); }
}

rt::thread_local! { pub static CURRENT_CODE_REFS_SCOPE: Ptr<WasmCodeRefScope>; }

impl WasmCodeRefScope {
    pub unsafe fn construct(&self) {
        self.m().previous_scope = *CURRENT_CODE_REFS_SCOPE.p();
        self.m().code_ptrs = vector::<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>::new();
        *CURRENT_CODE_REFS_SCOPE.p().m() = self.p();
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.p() == *CURRENT_CODE_REFS_SCOPE.p());
        *CURRENT_CODE_REFS_SCOPE.p().m() = self.previous_scope;
        WasmCode::decrement_ref_count(vector_of(self.code_ptrs.p()).to_vector());
        self.code_ptrs.destroy();
    }

    /// Register a {WasmCode} reference in the current {WasmCodeRefScope}. Fails if
    /// there is no current scope.
    pub unsafe fn add_ref(code: Ptr<WasmCode>) {
        rt::dcheck!(!code.is_null());
        let current_scope = *CURRENT_CODE_REFS_SCOPE.p();
        rt::dcheck!(!current_scope.is_null());
        current_scope.code_ptrs.push_back_copy(code);
        code.inc_ref();
    }

    /// Same, but conditional:
    /// - if the {code} is marked as dying, do nothing, return nullptr.
    /// - otherwise add a ref and return {code}.
    pub unsafe fn add_ref_if_not_dying(code: Ptr<WasmCode>) -> Ptr<WasmCode> {
        rt::dcheck!(!code.is_null());
        let current_scope = *CURRENT_CODE_REFS_SCOPE.p();
        rt::dcheck!(!current_scope.is_null());
        if !code.inc_ref_if_not_dying() {
            return Ptr::null();
        }
        current_scope.code_ptrs.push_back_copy(code);
        code
    }
}

impl WasmCodeLookupCache {
    pub unsafe fn flush(&self) {
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.was_used, MEMORY_ORDER_RELAXED) {
            return;
        }
        for entry in rt::each_in(self.cache.p()) {
            entry.pc.store(NULL_ADDRESS, MEMORY_ORDER_RELEASE);
        }
    }

    pub unsafe fn get_cache_entry(&self, pc: usize) -> Ptr<CacheEntry> {
        const {
            assert!(
                Self::WASM_CODE_LOOKUP_CACHE_SIZE > 0
                    && (Self::WASM_CODE_LOOKUP_CACHE_SIZE & (Self::WASM_CODE_LOOKUP_CACHE_SIZE - 1)) == 0
            )
        };
        rt::dcheck!(pc != NULL_ADDRESS);
        let hash = compute_address_hash(pc);
        let index = hash & (Self::WASM_CODE_LOOKUP_CACHE_SIZE - 1) as u32;
        let entry = self.cache.p().cast::<CacheEntry>().offset(index as isize);
        if entry.pc.load(MEMORY_ORDER_ACQUIRE) != pc {
            // For WebAssembly frames we perform a lookup in the handler table.
            // This code ref scope is here to avoid a check failure when looking up
            // the code. It's not actually necessary to keep the code alive as it's
            // currently being executed.
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.was_used, true, MEMORY_ORDER_RELAXED);
            entry.pc.store(pc, MEMORY_ORDER_RELEASE);
            entry.m().code = get_wasm_code_manager().lookup_code(pc);
            entry.safepoint_entry.reset();
        }
        entry
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_code_manager.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
