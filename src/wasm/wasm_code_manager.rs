// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-manager.cc, src/wasm/wasm-code-manager.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_callbacks::OOMDetails;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::{KB, MB, ManagedTypeId, kNullAddress, managed_type_id};
use crate::include::v8_isolate::memory_pressure_level;
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint, PageAllocator_vtable, page_permissions};
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::binary_search::binary_search_2a20;
use crate::lib::__algorithm::sort::sort_9254;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __Cr_atomic_d8969, __atomic_base_ForceState_0, __atomic_base_bool_0,
    __atomic_base_const_MachineSignature_ptr_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_node_29fa};
use crate::lib::__iterator::move_iterator::make_move_iterator;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_92fb3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter, __wrap_iter_const_pair_u32_u8_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{
    hash_shared_ptr_WasmWrapperHandle, shared_ptr, shared_ptr_FastApiData_array, shared_ptr_UniqueArray_const_u8,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, make_unique_usize, op_eq, unique_ptr_AssumptionsJournal, unique_ptr_CompilationState,
    unique_ptr_DebugInfo, unique_ptr_NamesProvider, unique_ptr_WasmCode, unique_ptr_WasmCodePointer_array,
    unique_ptr_WasmCode_ptr_array, unique_ptr_WasmModuleSourceMap, unique_ptr_atomic_u32_array,
    unique_ptr_const_u8_array, unique_ptr_i8_array, unique_ptr_u8_array,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __Cr_op_ne_T_T_76893, __tree_const_iterator_238d,
    __tree_const_iterator_6d97, __tree_const_iterator_AddressRegion_518b, __tree_iterator_af71, __tree_node_f73a,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_598_ee0ff, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair,
    pair_Vector_u8_JumpTablesRef, pair_const_usize_0dee,
};
use crate::lib::__vector::vector::{
    vector_CodeSpaceData, vector_ElementOfImplCorpusType, vector_JsType, vector_UnpublishedWasmCode,
    vector_VirtualMemory, vector_WasmCode_ptr, vector_WasmFunction, vector_i32, vector_pair_u32_u8,
    vector_unique_ptr_WasmCode,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    map_u32_u32, map_usize_6abe, map_usize_unique_ptr_WasmCode,
};
use crate::lib::set::set_AddressRegion_StartAddressLess;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::tuple::tuple_i32_bool_SourcePosition;
use crate::lib::unordered_map::unordered_map_NativeModule_ptr_60a2;
use crate::lib::unordered_set::unordered_set_shared_ptr_WasmWrapperHandle;
use crate::opaque::{UpdateResultTag, __value_type_usize_f017};
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::base::bit_field::{
    BitField_ExecutionTier_3_2_u8, BitField_ForDebugging_5_2_u8, BitField_bool_7_1_u8, BitField_u32_0_3_u8,
    base_kShift_0b8df, base_kShift_26d4c, base_kShift_aba77,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::iterator::base_Reversed_T_104_62a3b;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLEImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::macros::{RoundDown_usize, RoundUp, RoundUp_usize};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::small_vector::{SmallVector_AddressRegion_1, base_kInlineSize_d423a};
use crate::src::base::string_format::{
    FormattedString_i8_array_u32, FormattedString_i8_array_usize_1dd6, FormattedString_i8_array_usize_399e,
    FormattedString_i8_array_usize_866e, base_FormattedString_04b8e, base_FormattedString_i8_array_2cbb2,
    base_FormattedString_i8_array_2d03c, base_FormattedString_i8_array_4aff1, base_FormattedString_i8_array_67e40,
    base_FormattedString_i8_array_8a67d, base_FormattedString_i8_array_924cd, base_FormattedString_i8_array_b9625,
    base_FormattedString_i8_array_usize_08842, base_FormattedString_i8_array_usize_31eb7,
    base_FormattedString_i8_array_usize_3b078, base_FormattedString_i8_array_usize_52725,
    base_FormattedString_i8_array_usize_b117b, base_FormattedString_i8_array_usize_b795f,
    base_FormattedString_i8_array_usize_i8_array_80684, base_FormattedString_i8_array_usize_i8_array_a9a0a,
    base_FormattedString_i8_array_usize_i8_array_d0b39, base_FormattedString_i8_array_usize_i8_array_e2976,
    base_FormattedString_i8_array_usize_i8_array_ee7e3, base_FormattedString_i8_array_usize_i8_array_usize_61fd2,
    base_FormattedString_i8_array_usize_i8_array_usize_7d710, base_FormattedString_i8_array_usize_i8_array_usize_94e51,
    base_FormattedString_i8_array_usize_i8_array_usize_d6244,
};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::base_op_eq_T_T_b5b25;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    base_VectorOf_T_256_c0fd9, base_VectorOf_T_usize_249_a1b3f, base_VectorOf_string_ref_string_ref_256_4704a,
    base_Vector_02473, base_Vector_d161b,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reloc_info::{
    RelocInfo, RelocIteratorBase, SKIP_ICACHE_FLUSH, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::safepoint_table::{SafepointEntry, SafepointTable};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::codegen::x64::assembler_x64::RelocInfo_kApplyMask;
use crate::src::common::code_memory_access::{
    RwxMemoryWriteScope, ThreadIsolation, ThreadIsolation_JitAllocationType, WritableJitAllocation,
    WritableJumpTablePair, thread_isolation_jit_allocation_type,
};
use crate::src::common::globals::{
    SaveFPRegsMode, WasmCodePointer, allocation_type, garbage_collection_reason, kCodeAlignment,
    kDefaultMaxWasmCodeSpaceSizeMb, kNoSourcePosition, save_fp_regs_mode,
};
use crate::src::copies::base::address_region::AddressRegionOf_Vector_u8_ref;
use crate::src::copies::base::logging::{CmpEQImpl_ThreadId_ref_ThreadId_ref, CmpEQImpl_d0a9};
use crate::src::copies::base::macros::{RoundUp_64_u32, RoundUp_64_usize};
use crate::src::copies::lib::__algorithm::fill_n::fill_n_atomic_u32_ptr_u32_FlagValue_i32;
use crate::src::copies::lib::__memory::shared_ptr::{
    atomic_load_UniqueArray_const_u8, atomic_store_UniqueArray_const_u8, make_shared_61bc, make_shared_9e0b,
    make_shared_WasmModuleCoverageData_u32_ref_0,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_DebugInfo_0, make_unique_NamesProvider_0, make_unique_WasmCodePointer_array_0,
    make_unique_WasmModuleSourceMap_0, make_unique_atomic_u32_array_0,
};
use crate::src::copies::lib::tuple::{
    get_0_i32_bool_SourcePosition, get_1_i32_bool_SourcePosition, get_2_i32_bool_SourcePosition,
};
use crate::src::debug::debug_interface::{Disassemble, DisassemblyCollector};
use crate::src::execution::frame_constants::WasmFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::{Logger, log_event_listener_code_tag};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::heap_object::IsString;
use crate::src::objects::script::Script;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tasks::operations_barrier::{OperationsBarrier, OperationsBarrier_Token};
use crate::src::trap_handler::handler_outside::{RegisterHandlerData, ReleaseHandlerData};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation::{CommitPageSize, GetPlatformPageAllocator, SetPermissions, VirtualMemory};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{ComputeAddressHash, PrintF};
use crate::src::wasm::canonical_types::GetTypeCanonicalizer;
use crate::src::wasm::compilation_environment::{CompilationState, WireBytesStorage};
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationResult};
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::pgo::DumpProfileToFile;
use crate::src::wasm::std_object_sizes::{ContentSize, ContentSize_40, ContentSize_55};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_constants::kAnonymousFuncIndex;
use crate::src::wasm::wasm_debug::{DebugInfo, DebugSideTable};
use crate::src::wasm::wasm_engine::{
    GetWasmCodeManager, GetWasmEngine, GetWasmImportWrapperCache, GetWasmStackEntryWrapperCache, WasmEngine,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
use crate::src::wasm::wasm_module::{
    JumpTableOffset, LazilyGeneratedNames, ModuleWireBytes, WasmDebugSymbols, WasmModule, WireBytesRef,
    declared_function_index,
};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash};
use crate::src::wasm::wasm_tier::{
    DebugState, ExecutionTier, ForDebugging, execution_tier, kDebugging, kForStepping, kNotDebugging, kNotForDebugging,
};
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_WasmCodePointer_5673;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_acbb;

impl DisjointAllocationPool {
    /// Merge the parameter region into this object. The assumption is that the
    /// passed parameter is not intersecting this object - for example, it was
    /// obtained from a previous Allocate. Returns the merged region.
    pub unsafe fn Merge(this: *mut Self, new_region: AddressRegion) -> AddressRegion {
        // Find the possible insertion position by identifying the first region whose
        // start address is not less than that of {new_region}. Since there cannot be
        // any overlap between regions, this also means that the start of {above} is
        // bigger or equal than the *end* of {new_region}.
        let above = set_AddressRegion_StartAddressLess::lower_bound_AddressRegion_ref(
            &raw mut (*this).regions_,
            &raw const new_region,
        );
        // Check whether to merge with {above}.
        if __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
            above,
            set_AddressRegion_StartAddressLess::__Cr_end_f4c17::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                &raw mut (*this).regions_,
            ),
        ) && new_region.end()
            == (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const above)).begin()
        {
            let mut merged_region = AddressRegion::new_usize(
                new_region.begin(),
                new_region.size().wrapping_add(
                    (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const above)).size(),
                ),
            );
            // Check whether to also merge with the region below.
            if __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                above,
                set_AddressRegion_StartAddressLess::__Cr_begin_23251::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >(&raw mut (*this).regions_),
            ) {
                let mut below = above;
                __tree_const_iterator_AddressRegion_518b::op_dec(&raw mut below);
                if (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const below)).end()
                    == new_region.begin()
                {
                    merged_region = AddressRegion::new_usize(
                        (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const below))
                            .begin(),
                        (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const below))
                            .size()
                            .wrapping_add(merged_region.size()),
                    );
                    set_AddressRegion_StartAddressLess::__Cr_erase_T_56d1d::<
                        __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    >(&raw mut (*this).regions_, below);
                }
            }
            let insert_pos = set_AddressRegion_StartAddressLess::__Cr_erase_T_56d1d::<
                __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
            >(&raw mut (*this).regions_, above);
            set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_cdf55(
                &raw mut (*this).regions_,
                insert_pos,
                &raw const merged_region,
            );
            return merged_region;
        }
        // No element below, and not adjavent to {above}: insert and done.
        if __Cr_op_eq_T_T_750d1::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
            above,
            set_AddressRegion_StartAddressLess::__Cr_begin_23251::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                &raw mut (*this).regions_,
            ),
        ) {
            set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_cdf55(
                &raw mut (*this).regions_,
                above,
                &raw const new_region,
            );
            return new_region;
        }
        let mut below = above;
        __tree_const_iterator_AddressRegion_518b::op_dec(&raw mut below);
        // Consistency check:
        // Adjacent to {below}: merge and done.
        if (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const below)).end()
            == new_region.begin()
        {
            let mut merged_region = AddressRegion::new_usize(
                (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const below)).begin(),
                (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const below))
                    .size()
                    .wrapping_add(new_region.size()),
            );
            set_AddressRegion_StartAddressLess::__Cr_erase_T_56d1d::<
                __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
            >(&raw mut (*this).regions_, below);
            set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_cdf55(
                &raw mut (*this).regions_,
                above,
                &raw const merged_region,
            );
            return merged_region;
        }
        // Not adjacent to any existing region: insert between {below} and {above}.
        set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_cdf55(
            &raw mut (*this).regions_,
            above,
            &raw const new_region,
        );
        new_region
    }

    /// Allocate a contiguous region of size {size}. Return an empty region on
    /// failure.
    pub unsafe fn Allocate(this: *mut Self, size: usize) -> AddressRegion {
        Self::AllocateInRegion(this, size, AddressRegion::new_usize(kNullAddress, usize::MAX))
    }

    /// Allocate a contiguous region of size {size} within {region}. Return an
    /// empty region on failure.
    pub unsafe fn AllocateInRegion(this: *mut Self, size: usize, region: AddressRegion) -> AddressRegion {
        // Get an iterator to the first contained region whose start address is not
        // smaller than the start address of {region}. Start the search from the
        // region one before that (the last one whose start address is smaller).
        let mut it = set_AddressRegion_StartAddressLess::lower_bound_AddressRegion_ref(
            &raw mut (*this).regions_,
            &raw const region,
        );
        if __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
            it,
            set_AddressRegion_StartAddressLess::__Cr_begin_23251::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
                &raw mut (*this).regions_,
            ),
        ) {
            __tree_const_iterator_AddressRegion_518b::op_dec(&raw mut it);
        }
        let end = set_AddressRegion_StartAddressLess::__Cr_end_f4c17::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(&raw mut (*this).regions_);
        while __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(it, end) {
            'next: {
                let overlap = (*__tree_const_iterator_AddressRegion_518b::__Cr_op_arrow_const_8eb23(&raw const it))
                    .GetOverlap(region);
                if size > overlap.size() {
                    break 'next;
                }
                let ret_ = AddressRegion::new_usize(overlap.begin(), size);
                let old = *__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const it);
                let insert_pos = set_AddressRegion_StartAddressLess::__Cr_erase_T_56d1d::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                >(&raw mut (*this).regions_, it);
                if size == old.size() {
                    // We use the full region --> nothing to add back.
                } else if ret_.begin() == old.begin() {
                    // We return a region at the start --> shrink old region from front.
                    set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_f9d28(&raw mut (*this).regions_, insert_pos, &mut AddressRegion::new_usize(old.begin().wrapping_add(size), old.size().wrapping_sub(size)));
                } else if ret_.end() == old.end() {
                    // We return a region at the end --> shrink remaining region.
                    set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_f9d28(&raw mut (*this).regions_, insert_pos, &mut AddressRegion::new_usize(old.begin(), old.size().wrapping_sub(size)));
                } else {
                    // We return something in the middle --> split the remaining region
                    // (insert the region with smaller address first).
                    set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_f9d28(&raw mut (*this).regions_, insert_pos, &mut AddressRegion::new_usize(old.begin(), ret_.begin().wrapping_sub(old.begin())));
                    set_AddressRegion_StartAddressLess::__Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_f9d28(&raw mut (*this).regions_, insert_pos, &mut AddressRegion::new_usize(ret_.end(), old.end().wrapping_sub(ret_.end())));
                }
                return ret_;
            }
            __tree_const_iterator_AddressRegion_518b::op_inc(&raw mut it);
        }
        AddressRegion::new()
    }
}

impl WasmCode {
    pub unsafe fn constant_pool(this: *const Self) -> usize { kNullAddress }

    pub unsafe fn handler_table(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add((*this).handler_table_offset_ as usize)
    }

    pub unsafe fn handler_table_size(this: *const Self) -> i32 {
        (*this).constant_pool_offset_.wrapping_sub((*this).handler_table_offset_)
    }

    pub unsafe fn code_comments(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add((*this).code_comments_offset_ as usize)
    }

    pub unsafe fn code_comments_size(this: *const Self) -> i32 {
        (*this).jump_table_info_offset_.wrapping_sub((*this).code_comments_offset_)
    }

    pub unsafe fn jump_table_info(this: *const Self) -> usize {
        Self::instruction_start(this).wrapping_add((*this).jump_table_info_offset_ as usize)
    }

    pub unsafe fn jump_table_info_size(this: *const Self) -> i32 {
        (*this).unpadded_binary_size_.wrapping_sub((*this).jump_table_info_offset_)
    }

    pub unsafe fn ConcatenateBytes(
        this: *mut Self,
        vectors: initializer_list<base_Vector_d161b<u8>>,
    ) -> unique_ptr_const_u8_array {
        let mut total_size: usize = 0;
        for vec in rt::each(vectors.begin(), vectors.end()) {
            total_size = total_size.wrapping_add((*vec).size());
        }
        // Use default-initialization (== no initialization).
        let mut result = unique_ptr_u8_array::new_445(rt::operator_new(rt::array_size::<u8>(total_size, 0)) as *mut u8);
        let _result = rt::guard(&raw mut result);
        let mut ptr = result.get();
        for vec in rt::each(vectors.begin(), vectors.end()) {
            if (*vec).empty() {
                // Avoid nullptr in {memcpy}.
                continue;
            }
            rt::memcpy(ptr as *mut rt::c_void, (*vec).begin() as *const rt::c_void, (*vec).size());
            ptr = ptr.add((*vec).size());
        }
        unique_ptr_const_u8_array::new_u8_array_4f44(&raw mut result)
    }

    /// Register trapping instruction information with the trap handler. Sets
    /// trap_handler_index.
    pub unsafe fn RegisterTrapHandlerData(this: *mut Self) {
        if Self::kind(this) != Self::kWasmFunction {
            return;
        }
        if (*this).trapping_instructions_size_ == 0 {
            return;
        }
        let base = Self::instruction_start(this);
        let size = Self::instructions(this).size();
        let protected_instruction_data = Self::trapping_instructions(this);
        let index =
            RegisterHandlerData(base, size, protected_instruction_data.size(), protected_instruction_data.begin());
        // TODO(eholk): if index is negative, fail.
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        Self::set_trap_handler_index(this, index);
    }

    pub unsafe fn ShouldBeLogged(isolate: *mut Isolate) -> bool {
        // The return value is cached in {WasmEngine::IsolateData::log_codes}. Ensure
        // to call {WasmEngine::EnableCodeLogging} if this return value would change
        // for any isolate. Otherwise we might lose code events.
        Isolate::IsLoggingCodeCreation(isolate)
    }

    /// Tries to get a reasonable name. Lazily looks up the name section, and falls
    /// back to the function index. Return value is guaranteed to not be empty.
    pub unsafe fn DebugName(ret: *mut string, this: *const Self) {
        match Self::kind(this) {
            Self::kWasmToCapiWrapper => {
                string::ctor_0(ret, c"wasm-to-c".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            Self::kJumpTable => {
                string::ctor_0(ret, c"jump-table".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            Self::kWasmToJsWrapper => {
                string::ctor_0(ret, c"wasm-to-js".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            Self::kWasmStackEntryWrapper => {
                string::ctor_0(ret, c"wasm-stack-entry".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            Self::kWasmFunction => {
                // Gets handled below
            }
            _ => {}
        }
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(Self::native_module(this)));
        let module = NativeModule::module(Self::native_module(this));
        let name_ref = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            wire_bytes,
            Self::index(this) as u32,
        );
        let name = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, name_ref);
        string::ctor(ret);
        let _name_buffer = rt::guard(ret);
        if name.empty() {
            string::__Cr_resize_usize_e5ae4(ret, 32);
            string::__Cr_resize_usize_e5ae4(
                ret,
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(base_VectorOf_T_usize_249_a1b3f::<i8>(
                        string::front(ret),
                        string::__Cr_size_const_a6eef(ret),
                    )),
                    c"wasm-function[%d]".as_ptr(),
                    rt::va!(Self::index(this)),
                ) as usize,
            );
        } else {
            string::append_const_i8_ptr_0(ret, name.begin(), name.end());
        }
        core::mem::forget(_name_buffer);
    }

    pub unsafe fn LogCode(this: *const Self, isolate: *mut Isolate, source_url: *const i8, script_id: i32) {
        if Self::IsAnonymous(this) && Self::kind(this) != Self::kWasmToJsWrapper {
            return;
        }
        rt::local!(fn_name, string);
        Self::DebugName(fn_name, this);
        let _fn_name = rt::guard(fn_name);
        let name = base_VectorOf_string_ref_string_ref_256_4704a(fn_name).to_Vector_const_i8_i8();
        // Record source positions before adding code, otherwise when code is added,
        // there are no source positions to associate with the added code.
        if !Self::source_positions(this).empty() {
            let logger = Isolate::v8_file_logger(isolate);
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::WasmCodeLinePosInfoRecordEvent(
                    logger,
                    Self::instruction_start(this),
                    Self::source_positions(this),
                );
            }
        }
        let mut code_offset: i32 = 0;
        if !Self::IsAnonymous(this) {
            code_offset = (*vector_WasmFunction::op_index_const(
                &raw const (*NativeModule::module((*this).native_module_)).functions,
                (*this).index_ as usize,
            ))
            .code
            .offset() as i32;
        }
        Logger::CodeCreateEvent_WasmCode_ptr(
            Isolate::logger(isolate),
            log_event_listener_code_tag::kFunction,
            this,
            name,
            source_url,
            code_offset,
            script_id,
        );
    }
}

pub unsafe fn TrappingInstructionDataCompare(left: TrappingInstructionData, right: TrappingInstructionData) -> bool {
    left.instr_offset < right.instr_offset
}

pub unsafe fn TrappingInstructionDataCompare_plain(
    p0: *const TrappingInstructionData,
    p1: *const TrappingInstructionData,
) -> bool {
    TrappingInstructionDataCompare(*p0, *p1)
}

impl WasmCode {
    pub unsafe fn IsTrappingInstruction(this: *mut Self, pc: usize) -> bool {
        let instructions = Self::trapping_instructions(this);
        let offset = TrappingInstructionData { instr_offset: pc.wrapping_sub(Self::instruction_start(this)) as u32 };
        binary_search_2a20(
            instructions.begin(),
            instructions.end(),
            &raw const offset,
            Some(TrappingInstructionDataCompare_plain),
        )
    }

    pub unsafe fn Validate(this: *const Self) {
        // The packing strategy for {tagged_parameter_slots} only works if both the
        // max number of parameters and their max combined stack slot usage fits into
        // their respective half of the result value.
    }

    pub unsafe fn MaybePrint(this: *const Self) {
        // Determines whether flags want this code to be printed.
        let function_index_matches =
            !Self::IsAnonymous(this) && (*v8_flags.p()).print_wasm_code_function_index.to_i32() == Self::index(this);
        if FlagValues::print_code.to_bool()
            || if Self::kind(this) == Self::kWasmFunction {
                (*v8_flags.p()).print_wasm_code.to_bool() || function_index_matches
            } else {
                (*v8_flags.p()).print_wasm_stub_code.value()
            }
        {
            rt::local!(name, string);
            Self::DebugName(name, this);
            let _name = rt::guard(name);
            Self::Print(this, string::__Cr_c_str_const_e0295(name));
        }
    }

    pub unsafe fn Print(this: *const Self, name: *const i8) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"--- WebAssembly code ---\n".as_ptr());
        Self::Disassemble(this, name, os as *mut ostream, kNullAddress);
        if !(*this).native_module_.is_null() && NativeModule::HasDebugInfo((*this).native_module_) {
            let debug_side_table =
                DebugInfo::GetDebugSideTableIfExists(NativeModule::GetDebugInfo((*this).native_module_), this);
            if !debug_side_table.is_null() {
                DebugSideTable::Print(debug_side_table, os as *mut ostream);
            }
        }
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"--- End code ---\n".as_ptr());
    }

    pub unsafe fn Disassemble(this: *const Self, name: *const i8, os: *mut ostream, current_pc: usize) {
        if !name.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"name: ".as_ptr()), name),
                c"\n".as_ptr(),
            );
        }
        if !Self::IsAnonymous(this) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"index: ".as_ptr()), Self::index(this)),
                c"\n".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"kind: ".as_ptr()),
                GetWasmCodeKindAsString(Self::kind(this)),
            ),
            c"\n".as_ptr(),
        );
        if Self::kind(this) == Self::kWasmFunction {
            let compiler: *const i8 = if Self::is_liftoff(this) {
                if Self::for_debugging(this) != 0 { c"Liftoff (debug)".as_ptr() } else { c"Liftoff".as_ptr() }
            } else {
                c"TurboFan".as_ptr()
            };
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"compiler: ".as_ptr()), compiler),
                c"\n".as_ptr(),
            );
        }
        let padding = Self::instructions(this).size().wrapping_sub((*this).unpadded_binary_size_ as usize);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(os, c"Body (size = ".as_ptr()),
                                Self::instructions(this).size(),
                            ),
                            c" = ".as_ptr(),
                        ),
                        (*this).unpadded_binary_size_,
                    ),
                    c" + ".as_ptr(),
                ),
                padding,
            ),
            c" padding)\n".as_ptr(),
        );
        let mut instruction_size = (*this).unpadded_binary_size_;
        if (*this).constant_pool_offset_ < instruction_size {
            instruction_size = (*this).constant_pool_offset_;
        }
        if (*this).safepoint_table_offset_ != 0 && (*this).safepoint_table_offset_ < instruction_size {
            instruction_size = (*this).safepoint_table_offset_;
        }
        if (*this).handler_table_offset_ < instruction_size {
            instruction_size = (*this).handler_table_offset_;
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(os, c"Instructions (size = ".as_ptr()),
                                instruction_size,
                            ),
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
pub unsafe fn GetWasmCodeKindAsString(kind: WasmCode_Kind) -> *const i8 {
    match kind {
        WasmCode::kWasmFunction => return c"wasm function".as_ptr(),
        WasmCode::kWasmToCapiWrapper => return c"wasm-to-capi".as_ptr(),
        WasmCode::kWasmToJsWrapper => return c"wasm-to-js".as_ptr(),
        WasmCode::kWasmStackEntryWrapper => return c"wasm-stack-entry".as_ptr(),
        WasmCode::kJumpTable => return c"jump table".as_ptr(),
        _ => {}
    }
    c"unknown kind".as_ptr()
}

impl WasmCode {
    pub unsafe fn dtor(this: *mut Self) {
        if Self::has_trap_handler_index(this) {
            ReleaseHandlerData(Self::trap_handler_index(this));
        }
        unique_ptr_const_u8_array::__Cr_dtor_a338f(&raw mut (*this).meta_data_);
    }

    /// Slow path for {DecRef}: The code becomes potentially dead. Schedule it
    /// for consideration in the next Code GC cycle.
    #[inline(never)]
    pub unsafe fn DecRefOnPotentiallyDeadCode(this: *mut Self) {
        WasmEngine::AddPotentiallyDeadCode(GetWasmEngine(), this);
    }

    /// Decrement the ref count on a set of {WasmCode} objects, potentially
    /// belonging to different {NativeModule}s. Dead code will be deleted.
    pub unsafe fn DecrementRefCount(code_vec: base_Vector_d161b<*mut Self>) {
        // Decrement the ref counter of all given code objects. Keep the ones whose
        // ref count drops to zero.
        let mut dead_code = unordered_map_NativeModule_ptr_60a2::new();
        let _dead_code = rt::guard(&raw mut dead_code);
        let mut dead_import_wrappers = vector_WasmCode_ptr::new();
        let _dead_import_wrappers = rt::guard(&raw mut dead_import_wrappers);
        let mut dead_stack_wrappers = vector_WasmCode_ptr::new();
        let _dead_stack_wrappers = rt::guard(&raw mut dead_stack_wrappers);
        for code in rt::values(code_vec.begin(), code_vec.end()) {
            if !Self::DecRef(code) {
                // Remaining references.
                continue;
            }
            let native_module = Self::native_module(code);
            if !native_module.is_null() {
                vector_WasmCode_ptr::__Cr_push_back_T_7444b(
                    unordered_map_NativeModule_ptr_60a2::__Cr_op_index_NativeModule_ptr_ref_fb064(
                        &raw mut dead_code,
                        &raw const native_module,
                    ),
                    code,
                );
            } else if Self::kind(code) == Self::kWasmStackEntryWrapper {
                vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut dead_stack_wrappers, code);
            } else {
                vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut dead_import_wrappers, code);
            }
        }
        if unordered_map_NativeModule_ptr_60a2::empty(&raw const dead_code)
            && vector_WasmCode_ptr::empty(&raw const dead_import_wrappers)
            && vector_WasmCode_ptr::empty(&raw const dead_stack_wrappers)
        {
            return;
        }
        WasmEngine::FreeDeadCode(
            GetWasmEngine(),
            &raw const dead_code,
            &raw mut dead_import_wrappers,
            &raw mut dead_stack_wrappers,
        );
    }

    /// Returns the last source position before {offset}.
    pub unsafe fn GetSourcePositionBefore(this: *mut Self, code_offset: i32) -> SourcePosition {
        let mut position = SourcePosition::new(kNoSourcePosition, SourcePosition::kNotInlined);
        {
            rt::local!(iterator, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor(
                iterator,
                Self::source_positions(this),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(iterator)
                && SourcePositionTableIterator::code_offset(iterator) < code_offset
            {
                position = SourcePositionTableIterator::source_position(iterator);
                SourcePositionTableIterator::Advance(iterator);
            }
        }
        position
    }

    pub unsafe fn GetSourceOffsetBefore(this: *mut Self, code_offset: i32) -> i32 {
        Self::GetSourcePositionBefore(this, code_offset).ScriptOffset()
    }

    pub unsafe fn GetInliningPosition(this: *const Self, inlining_id: i32) -> tuple_i32_bool_SourcePosition {
        let elem_size: usize = size_of::<i32>() + size_of::<bool>() + size_of::<SourcePosition>();
        let start = Self::inlining_positions(this).begin().add(elem_size.wrapping_mul(inlining_id as usize));
        let mut result = tuple_i32_bool_SourcePosition::new_90d4();
        *get_0_i32_bool_SourcePosition(&raw mut result) = (start as *const i32).read_unaligned();
        rt::memcpy_inline(
            get_1_i32_bool_SourcePosition(&raw mut result) as *mut rt::c_void,
            start.add(size_of::<i32>()) as *const rt::c_void,
            size_of::<bool>(),
        );
        rt::memcpy_inline(
            get_2_i32_bool_SourcePosition(&raw mut result) as *mut rt::c_void,
            start.add(size_of::<i32>()).add(size_of::<bool>()) as *const rt::c_void,
            size_of::<SourcePosition>(),
        );
        result
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        // For meta_data_.
        result = result.wrapping_add(
            (*this)
                .trapping_instructions_size_
                .wrapping_add((*this).reloc_info_size_)
                .wrapping_add((*this).source_positions_size_)
                .wrapping_add((*this).inlining_positions_size_)
                .wrapping_add((*this).deopt_data_size_) as usize,
        );
        result
    }
}

impl WasmCodeAllocator {
    /// The passed {DelayedCounterUpdates} object must outlive the
    /// {WasmCodeAllocator}. It's typically a field in the class which also holds
    /// the code allocator.
    pub unsafe fn ctor(this: *mut Self, counter_updates: *mut DelayedCounterUpdates) {
        DisjointAllocationPool::ctor(&raw mut (*this).free_code_space_);
        DisjointAllocationPool::ctor(&raw mut (*this).freed_code_space_);
        (*this).owned_code_space_ = vector_VirtualMemory::new();
        (*this).committed_code_space_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).generated_code_size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).freed_code_size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).counter_updates_ = counter_updates;
        vector_VirtualMemory::__Cr_reserve_usize_af279(&raw mut (*this).owned_code_space_, 4);
    }

    pub unsafe fn dtor(this: *mut Self) {
        WasmCodeManager::FreeNativeModule(
            GetWasmCodeManager(),
            base_VectorOf_T_256_c0fd9::<VirtualMemory>(&raw mut (*this).owned_code_space_),
            Self::committed_code_space(this),
        );
        vector_VirtualMemory::__Cr_dtor_f65b0(&raw mut (*this).owned_code_space_);
        DisjointAllocationPool::dtor(&raw mut (*this).freed_code_space_);
        DisjointAllocationPool::dtor(&raw mut (*this).free_code_space_);
    }

    /// Call before use, after the {NativeModule} / {WasmImportWrapperCache} is set
    /// up completely.
    pub unsafe fn Init(this: *mut Self, code_space: *mut VirtualMemory) {
        if VirtualMemory::IsReserved(code_space) {
            DisjointAllocationPool::Merge(&raw mut (*this).free_code_space_, *VirtualMemory::region(code_space));
            vector_VirtualMemory::emplace_back_VirtualMemory(&raw mut (*this).owned_code_space_, code_space);
        }
        DelayedCounterUpdates::AddSample(
            (*this).counter_updates_,
            rt::MemberFn::new(Counters::wasm_module_num_code_spaces as unsafe fn(*mut Counters) -> *mut Histogram),
            if VirtualMemory::IsReserved(code_space) { 1 } else { 0 },
        );
    }
}

pub const kNeedsToSplitRangeByReservations: bool = false;

pub unsafe fn SplitRangeByReservationsIfNeeded(
    ret: *mut SmallVector_AddressRegion_1,
    range: AddressRegion,
    owned_code_space: *const vector_VirtualMemory,
) {
    if !kNeedsToSplitRangeByReservations {
        SmallVector_AddressRegion_1::base_ctor_T_T_d881b::<{ base_kInlineSize_d423a }>(
            ret,
            initializer_list::<AddressRegion> {
                __begin_: &[range] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
            rt::zeroed!(allocator<AddressRegion>),
        );
        return;
    }
    SmallVector_AddressRegion_1::ctor::<{ base_kInlineSize_d423a }>(ret);
    let _split_ranges = rt::guard(ret);
    let mut missing_begin = range.begin();
    let mut missing_end = range.end();
    let range_1 = base_Reversed_T_104_62a3b::<VirtualMemory>(owned_code_space);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    'outer: while __Cr_op_ne_T_T_222_92fb3::<VirtualMemory>(begin_1, end_1) {
        'next: {
            let vmem = begin_1.__Cr_op_deref_const_74643();
            let mut overlap_begin = missing_begin.max(VirtualMemory::address(vmem));
            let overlap_end = missing_end.min(VirtualMemory::end(vmem));
            if overlap_begin >= overlap_end {
                break 'next;
            }
            SmallVector_AddressRegion_1::emplace_back_usize_ref_usize(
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
        reverse_iterator::<__wrap_iter<*const VirtualMemory>>::__Cr_op_inc_51e05(&raw mut begin_1);
    }
    core::mem::forget(_split_ranges);
}

pub unsafe fn NumWasmFunctionsInFarJumpTable(num_declared_functions: u32) -> i32 {
    if NativeModule::kNeedsFarJumpsBetweenCodeSpaces { num_declared_functions as i32 } else { 0 }
}

/// Returns an overapproximation of the code size overhead per new code space
/// created by the jump tables.
pub unsafe fn OverheadPerCodeSpace(num_declared_functions: u32) -> usize {
    // Overhead for the jump table.
    let mut overhead = RoundUp_64_u32(JumpTableAssembler::SizeForNumberOfSlots(num_declared_functions)) as usize;
    // Overhead for the far jump table.
    overhead = overhead.wrapping_add(RoundUp_64_u32(JumpTableAssembler::SizeForNumberOfFarJumpSlots(
        BuiltinLookup::BuiltinCount(),
        NumWasmFunctionsInFarJumpTable(num_declared_functions),
    )) as usize);
    overhead
}

/// Returns an estimate how much code space should be reserved, taking overhead
/// per code space into account (for jump tables). This can be smaller than the
/// passed-in {needed_size}, see comments in the code.
pub unsafe fn ReservationSizeForWasmCode(
    needed_size: usize,
    num_declared_functions: i32,
    total_reserved_so_far: usize,
) -> usize {
    if needed_size == 0 {
        return 0;
    }
    let overhead = OverheadPerCodeSpace(num_declared_functions as u32);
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
        RoundUp_64_usize(needed_size).wrapping_add(overhead).max(minimum_size).max(total_reserved_so_far / 4);
    let max_code_space_size = ((*v8_flags.p()).wasm_max_code_space_size_mb.to_u32() as usize).wrapping_mul(MB as usize);
    if minimum_size > max_code_space_size {
        let oom_detail = base_FormattedString_i8_array_usize_i8_array_usize_94e51::base_op_shl_i8_array_ref_i8_array_ref_const_159_4e249(&base_FormattedString_i8_array_usize_i8_array_80684::base_op_shl_usize_ref_usize_ref_const_159_274f8(&base_FormattedString_i8_array_usize_52725::base_op_shl_i8_array_ref_i8_array_ref_const_159_dd5c9(&base_FormattedString_i8_array_8a67d::base_op_shl_usize_ref_usize_ref_const_159_7e66c(&base_FormattedString_04b8e::op_shl_i8_array_ref::<31>(&base_FormattedString_04b8e::new(), c"required reservation minimum (".as_ptr() as *const [i8; 31]), minimum_size), c") is bigger than supported maximum (".as_ptr() as *const [i8; 37]), max_code_space_size), c")".as_ptr() as *const [i8; 2]);
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"Exceeding maximum wasm code space size".as_ptr(),
            &OOMDetails {
                is_heap_oom: false,
                detail: __Cr_array_b7f31::<i8, 108>::data(
                    &mut FormattedString_i8_array_usize_399e::base_PrintToArray_const_7adae(&raw const oom_detail),
                ),
            },
        );
    }
    // Limit by the maximum code space size.
    max_code_space_size.min(suggested_size)
}

/// Same as above, but for wrapper code space which does not have jump tables.
pub unsafe fn ReservationSizeForWrappers(mut needed_size: usize, total_reserved_so_far: usize) -> usize {
    needed_size = RoundUp_64_usize(needed_size);
    // Reserve the maximum of
    //   a) needed size
    //   c) 1/4 of current total reservation size (to grow exponentially)
    let suggested_size = needed_size.max(total_reserved_so_far / 4);
    let max_code_space_size = ((*v8_flags.p()).wasm_max_code_space_size_mb.to_u32() as usize).wrapping_mul(MB as usize);
    if needed_size > max_code_space_size {
        let oom_detail = base_FormattedString_i8_array_usize_i8_array_usize_94e51::base_op_shl_i8_array_ref_i8_array_ref_const_159_4e249(&base_FormattedString_i8_array_usize_i8_array_80684::base_op_shl_usize_ref_usize_ref_const_159_274f8(&base_FormattedString_i8_array_usize_52725::base_op_shl_i8_array_ref_i8_array_ref_const_159_dd5c9(&base_FormattedString_i8_array_8a67d::base_op_shl_usize_ref_usize_ref_const_159_7e66c(&base_FormattedString_04b8e::op_shl_i8_array_ref::<31>(&base_FormattedString_04b8e::new(), c"required reservation minimum (".as_ptr() as *const [i8; 31]), needed_size), c") is bigger than supported maximum (".as_ptr() as *const [i8; 37]), max_code_space_size), c")".as_ptr() as *const [i8; 2]);
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"Exceeding maximum wasm code space size".as_ptr(),
            &OOMDetails {
                is_heap_oom: false,
                detail: __Cr_array_b7f31::<i8, 108>::data(
                    &mut FormattedString_i8_array_usize_399e::base_PrintToArray_const_7adae(&raw const oom_detail),
                ),
            },
        );
    }
    // Limit by the maximum code space size.
    max_code_space_size.min(suggested_size)
}

/// Sentinel value to be used for {AllocateForCodeInRegion} for specifying no
/// restriction on the region to allocate in.
pub const kUnrestrictedRegion: AddressRegion = AddressRegion { address_: kNullAddress, size_: usize::MAX };

impl WasmCodeAllocator {
    /// Call on newly allocated code ranges, to write platform-specific headers.
    pub unsafe fn InitializeCodeRange(this: *mut Self, native_module: *mut NativeModule, region: AddressRegion) {}

    /// Allocate code space. Returns a valid buffer or fails with OOM (crash).
    /// Hold the {NativeModule}'s {allocation_mutex_} when calling this method.
    pub unsafe fn AllocateForCode(
        this: *mut Self,
        native_module: *mut NativeModule,
        size: usize,
    ) -> base_Vector_02473<u8> {
        Self::AllocateForCodeInRegion(this, native_module, size, kUnrestrictedRegion)
    }

    /// Same, but for wrappers (which are shared across NativeModules).
    pub unsafe fn AllocateForWrapper(this: *mut Self, size: usize) -> base_Vector_02473<u8> {
        Self::AllocateForCodeInRegion(this, std::ptr::null_mut::<NativeModule>(), size, kUnrestrictedRegion)
    }

    /// Allocate code space within a specific region. Returns a valid buffer or
    /// fails with OOM (crash).
    /// Hold the {NativeModule}'s {allocation_mutex_} when calling this method.
    /// {native_module} may be {nullptr} when allocating wrapper code.
    pub unsafe fn AllocateForCodeInRegion(
        this: *mut Self,
        native_module: *mut NativeModule,
        mut size: usize,
        region: AddressRegion,
    ) -> base_Vector_02473<u8> {
        let code_manager = GetWasmCodeManager();
        size = RoundUp_64_usize(size);
        let mut code_space = DisjointAllocationPool::AllocateInRegion(&raw mut (*this).free_code_space_, size, region);
        if code_space.is_empty() {
            // Only allocations without a specific region are allowed to fail. Otherwise
            // the region must have been allocated big enough to hold all initial
            // allocations (jump tables etc).
            let _cmp = CmpEQImpl_d0a9(kUnrestrictedRegion, region);
            rt::check!(_cmp, V8_Fatal, c"kUnrestrictedRegion == region");
            let mut total_reserved: usize = 0;
            for vmem in rt::each(
                vector_VirtualMemory::begin(&raw mut (*this).owned_code_space_).__i_,
                vector_VirtualMemory::end(&raw mut (*this).owned_code_space_).__i_,
            ) {
                total_reserved = total_reserved.wrapping_add(VirtualMemory::size(vmem));
            }
            let reserve_size: usize = if !native_module.is_null() {
                ReservationSizeForWasmCode(
                    size,
                    (*NativeModule::module(native_module)).num_declared_functions as i32,
                    total_reserved,
                )
            } else {
                ReservationSizeForWrappers(size, total_reserved)
            };
            if reserve_size < size {
                let oom_detail = base_FormattedString_i8_array_usize_i8_array_usize_61fd2::base_op_shl_i8_array_ref_i8_array_ref_const_159_80a9f(&base_FormattedString_i8_array_usize_i8_array_a9a0a::base_op_shl_usize_ref_usize_ref_const_159_04b6a(&base_FormattedString_i8_array_usize_3b078::base_op_shl_i8_array_ref_i8_array_ref_const_159_b853c(&base_FormattedString_i8_array_2cbb2::base_op_shl_usize_ref_usize_ref_const_159_5ef5e(&base_FormattedString_04b8e::op_shl_i8_array_ref::<26>(&base_FormattedString_04b8e::new(), c"cannot reserve space for ".as_ptr() as *const [i8; 26]), size), c"bytes of code (maximum reservation size is ".as_ptr() as *const [i8; 44]), reserve_size), c")".as_ptr() as *const [i8; 2]);
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Grow wasm code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: __Cr_array_b7f31::<i8, 110>::data(
                            &mut FormattedString_i8_array_usize_866e::base_PrintToArray_const_07925(
                                &raw const oom_detail,
                            ),
                        ),
                    },
                );
            }
            rt::local!(new_mem, VirtualMemory);
            WasmCodeManager::TryAllocate(new_mem, code_manager, reserve_size);
            let _new_mem = rt::guard(new_mem);
            if !VirtualMemory::IsReserved(new_mem) {
                let oom_detail = base_FormattedString_i8_array_usize_i8_array_usize_d6244::base_op_shl_i8_array_ref_i8_array_ref_const_159_ae33b(&base_FormattedString_i8_array_usize_i8_array_e2976::base_op_shl_usize_ref_usize_ref_const_159_856f8(&base_FormattedString_i8_array_usize_b117b::base_op_shl_i8_array_ref_i8_array_ref_const_159_1845d(&base_FormattedString_i8_array_67e40::base_op_shl_usize_ref_usize_ref_const_159_41fdf(&base_FormattedString_04b8e::op_shl_i8_array_ref::<34>(&base_FormattedString_04b8e::new(), c"cannot allocate more code space (".as_ptr() as *const [i8; 34]), reserve_size), c" bytes, currently ".as_ptr() as *const [i8; 19]), total_reserved), c")".as_ptr() as *const [i8; 2]);
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Grow wasm code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: __Cr_array_b7f31::<i8, 93>::data(
                            &mut FormattedString_i8_array_usize_1dd6::base_PrintToArray_const_d6638(
                                &raw const oom_detail,
                            ),
                        ),
                    },
                );
            }
            let new_region = *VirtualMemory::region(new_mem);
            DisjointAllocationPool::Merge(&raw mut (*this).free_code_space_, new_region);
            vector_VirtualMemory::emplace_back_VirtualMemory(&raw mut (*this).owned_code_space_, new_mem);
            Self::InitializeCodeRange(this, native_module, new_region);
            if !native_module.is_null() {
                WasmCodeManager::AssignRange(code_manager, new_region, native_module);
                NativeModule::AddCodeSpaceLocked(native_module, new_region);
                DelayedCounterUpdates::AddSample(
                    (*this).counter_updates_,
                    rt::MemberFn::new(
                        Counters::wasm_module_num_code_spaces as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    vector_VirtualMemory::size(&raw const (*this).owned_code_space_) as i32,
                );
            }
            code_space = DisjointAllocationPool::Allocate(&raw mut (*this).free_code_space_, size);
            rt::check!(!code_space.is_empty(), V8_Fatal, c"!code_space.is_empty()");
        }
        let commit_page_size = CommitPageSize();
        let commit_start = RoundUp_usize(code_space.begin(), commit_page_size as isize);
        let commit_end = RoundUp_usize(code_space.end(), commit_page_size as isize);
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
                rt::local!(range_2, SmallVector_AddressRegion_1);
                SplitRangeByReservationsIfNeeded(
                    range_2,
                    AddressRegion::new_usize(commit_start, commit_end.wrapping_sub(commit_start)),
                    &raw const (*this).owned_code_space_,
                );
                let _range_2 = rt::guard(range_2);
                for split_range in
                    rt::values(SmallVector_AddressRegion_1::begin(range_2), SmallVector_AddressRegion_1::end(range_2))
                {
                    WasmCodeManager::Commit(code_manager, split_range);
                }
            }
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).committed_code_space_.base,
                commit_end.wrapping_sub(commit_start),
                memory_order_seq_cst,
            );
            // Committed code cannot grow bigger than maximum code space size.
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).generated_code_size_.base,
            code_space.size(),
            memory_order_relaxed,
        );
        if FlagValues::trace_wasm_native_heap.to_bool() {
            PrintF(c"Code alloc for %p: 0x%lx,+%zu\n".as_ptr(), rt::va!(this, code_space.begin(), size));
        }
        base_Vector_02473::<u8>::new_T_usize(code_space.begin() as *mut u8, code_space.size())
    }

    /// Free memory pages of all given code objects. Used for wasm code GC.
    /// Hold the {NativeModule}'s {allocation_mutex_} when calling this method.
    pub unsafe fn FreeCode(this: *mut Self, codes: base_Vector_d161b<*mut WasmCode>) {
        // Zap code area and collect freed code regions.
        rt::local!(freed_regions, DisjointAllocationPool);
        DisjointAllocationPool::ctor(freed_regions);
        let _freed_regions = rt::guard(freed_regions);
        let mut code_size: usize = 0;
        for code in rt::values(codes.begin(), codes.end()) {
            code_size = code_size.wrapping_add(WasmCode::instructions(code).size());
            DisjointAllocationPool::Merge(
                freed_regions,
                AddressRegion::new_usize(WasmCode::instruction_start(code), WasmCode::instructions(code).size()),
            );
            ThreadIsolation::UnregisterWasmAllocation(
                WasmCode::instruction_start(code),
                WasmCode::instructions(code).size(),
            );
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).freed_code_size_.base,
            code_size,
            memory_order_seq_cst,
        );
        // Merge {freed_regions} into {freed_code_space_} and put all ranges of full
        // pages to decommit into {regions_to_decommit} (decommitting is expensive,
        // so try to merge regions before decommitting).
        rt::local!(regions_to_decommit, DisjointAllocationPool);
        DisjointAllocationPool::ctor(regions_to_decommit);
        let _regions_to_decommit = rt::guard(regions_to_decommit);
        let commit_page_size = CommitPageSize();
        let range_2 = DisjointAllocationPool::regions(freed_regions);
        let mut begin_2 = set_AddressRegion_StartAddressLess::__Cr_begin_const_c3da7::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(range_2);
        let end_2 = set_AddressRegion_StartAddressLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(range_2);
        while __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
            begin_2, end_2,
        ) {
            'next: {
                let region = *__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const begin_2);
                let merged_region = DisjointAllocationPool::Merge(&raw mut (*this).freed_code_space_, region);
                let discard_start = RoundUp_usize(merged_region.begin(), commit_page_size as isize)
                    .max(RoundDown_usize(region.begin(), commit_page_size as isize));
                let discard_end = RoundDown_usize(merged_region.end(), commit_page_size as isize)
                    .min(RoundUp_usize(region.end(), commit_page_size as isize));
                if discard_start >= discard_end {
                    break 'next;
                }
                DisjointAllocationPool::Merge(
                    regions_to_decommit,
                    AddressRegion::new_usize(discard_start, discard_end.wrapping_sub(discard_start)),
                );
            }
            __tree_const_iterator_AddressRegion_518b::op_inc(&raw mut begin_2);
        }
        let code_manager = GetWasmCodeManager();
        let range_3 = DisjointAllocationPool::regions(regions_to_decommit);
        let mut begin_3 = set_AddressRegion_StartAddressLess::__Cr_begin_const_c3da7::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(range_3);
        let end_3 = set_AddressRegion_StartAddressLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(range_3);
        while __Cr_op_ne_T_T_76893::<AddressRegion, __Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(
            begin_3, end_3,
        ) {
            let region = *__tree_const_iterator_AddressRegion_518b::__Cr_op_deref_const_5e1ef(&raw const begin_3);
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                &raw mut (*this).committed_code_space_.base,
                region.size(),
                memory_order_seq_cst,
            );
            {
                rt::local!(range_4, SmallVector_AddressRegion_1);
                SplitRangeByReservationsIfNeeded(range_4, region, &raw const (*this).owned_code_space_);
                let _range_4 = rt::guard(range_4);
                for split_range in
                    rt::values(SmallVector_AddressRegion_1::begin(range_4), SmallVector_AddressRegion_1::end(range_4))
                {
                    WasmCodeManager::Decommit(code_manager, split_range);
                }
            }
            __tree_const_iterator_AddressRegion_518b::op_inc(&raw mut begin_3);
        }
    }

    /// Retrieve the number of separately reserved code spaces.
    /// Hold the {NativeModule}'s {allocation_mutex_} when calling this method.
    pub unsafe fn GetNumCodeSpaces(this: *const Self) -> usize {
        vector_VirtualMemory::size(&raw const (*this).owned_code_space_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFileWriter_vtable {
    pub ReserveLineCount: unsafe fn(*mut CoverageFileWriter, usize),
    pub AddLine: unsafe fn(*mut CoverageFileWriter, *const i8, usize, u32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFileWriter {
    pub base: DisassemblyCollector,
    pub out_: *mut ostream,
    pub offsets_map_: *mut map_u32_u32,
    pub current_line_: u32,
}

pub static CoverageFileWriter_VTABLE: rt::Const<(rt::VTable<CoverageFileWriter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CoverageFileWriter_vtable {
            ReserveLineCount: CoverageFileWriter::ReserveLineCount,
            AddLine: CoverageFileWriter::AddLine,
        },
    },));

impl CoverageFileWriter {
    #[inline]
    pub unsafe fn new(out: *mut ostream, bytecode_disasm_offsets: *mut map_u32_u32) -> Self {
        let mut this = Self {
            base: DisassemblyCollector::new(),
            out_: out,
            offsets_map_: bytecode_disasm_offsets,
            current_line_: 0,
        };
        this.base.vptr = &raw const CoverageFileWriter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ReserveLineCount(this: *mut Self, count: usize) {}

    #[inline]
    pub unsafe fn AddLine(this: *mut Self, src: *const i8, length: usize, mut bytecode_offset: u32) {
        map_u32_u32::emplace((*this).offsets_map_, &raw mut bytecode_offset, &mut {
            let v_1 = (*this).current_line_;
            (*this).current_line_ = v_1.wrapping_add(1);
            v_1
        });
        ostream::write((*this).out_, src, length as isize);
        ostream::__Cr_op_shl_fn_54236((*this).out_, Some(endl_i8_char_traits_i8));
    }

    #[inline]
    pub unsafe fn GetLineCount(this: *const Self) -> u32 { (*this).current_line_ }
}

impl NativeModule {
    /// Returns the number of lines generated in the disassembly of the whole
    /// module.
    /// {bytecode_disasm_offsets} maps the bytecode offset of a Wasm instruction
    /// into the corresponding line in the disassembler text output.
    pub unsafe fn DisassembleForLcov(
        this: *mut Self,
        out: *mut ostream,
        function_body_offsets: *mut vector_i32,
        bytecode_disasm_offsets: *mut map_u32_u32,
    ) -> u32 {
        let mut coverage_file_writer = CoverageFileWriter::new(out, bytecode_disasm_offsets);
        Disassemble(
            Self::wire_bytes(this),
            &raw mut coverage_file_writer as *mut DisassemblyCollector,
            function_body_offsets,
        );
        CoverageFileWriter::GetLineCount(&raw const coverage_file_writer)
    }

    /// Private constructor, called via {WasmCodeManager::NewNativeModule()}.
    pub unsafe fn ctor(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        code_space: *mut VirtualMemory,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        shared_this: *mut shared_ptr<Self, *mut Self>,
    ) {
        let _module = rt::guard(&raw mut module);
        OperationsBarrier::TryLock(
            &raw mut (*this).engine_scope_,
            rt::scoped(WasmEngine::GetBarrierForBackgroundCompile(GetWasmEngine())).0.op_arrow(),
        );
        (*this).enabled_features_ = enabled_features;
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(&raw mut (*this).compile_imports_, compile_imports);
        (*this).module_ = shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module);
        (*this).wire_bytes_ = shared_ptr_UniqueArray_const_u8::__Cr_new_2f63b();
        (*this).main_jump_table_ = std::ptr::null_mut::<WasmCode>();
        (*this).main_far_jump_table_ = std::ptr::null_mut::<WasmCode>();
        (*this).lazy_compile_table_ = std::ptr::null_mut::<WasmCode>();
        (*this).compilation_state_ = unique_ptr_CompilationState::new_157();
        (*this).tiering_budgets_ = unique_ptr_atomic_u32_array::__Cr_new_435_2f58f();
        RecursiveMutex::ctor(&raw mut (*this).allocation_mutex_);
        map_usize_unique_ptr_WasmCode::ctor(&raw mut (*this).owned_code_);
        (*this).new_owned_code_ = vector_unique_ptr_WasmCode::new();
        (*this).code_table_ = unique_ptr_WasmCode_ptr_array::__Cr_new_435_2f58f();
        (*this).code_pointer_handles_ = unique_ptr_WasmCodePointer_array::__Cr_new_435_2f58f();
        (*this).code_pointer_handles_size_ = 0;
        (*this).code_space_data_ = vector_CodeSpaceData::new();
        (*this).debug_info_ = unique_ptr_DebugInfo::new_157();
        (*this).source_map_ = unique_ptr_WasmModuleSourceMap::new_157();
        (*this).names_provider_ = unique_ptr_NamesProvider::new_157();
        WasmCodeAllocator::ctor(&raw mut (*this).code_allocator_, &raw mut (*this).counter_updates_);
        (*this).debug_state_ = kNotDebugging;
        (*this).lazy_compile_frozen_ = false;
        (*this).liftoff_bailout_count_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).should_pgo_data_be_written_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(true);
        (*this).log_code_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        let n_1 = (*(*this).module_.op_arrow()).num_imported_functions as usize;
        let p_2 = rt::operator_new(rt::array_size::<FastApiData>(n_1, 0)) as *mut FastApiData;
        rt::construct_array(p_2, n_1, |e_3| *e_3 = FastApiData::new());
        (*this).fast_api_data_ = shared_ptr_FastApiData_array::new_FastApiData_0(p_2);
        (*this).coverage_data_ = shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::__Cr_new_2f63b();
        DelayedCounterUpdates::ctor(&raw mut (*this).counter_updates_);
        Mutex::ctor(&raw mut (*this).stack_wrapper_mutex_);
        (*this).stack_entry_wrappers_ = unordered_set_shared_ptr_WasmWrapperHandle::new();
        // We receive a pointer to an empty {std::shared_ptr}, and install ourselve
        // there.
        shared_ptr::<Self, *mut Self>::reset_NativeModule_0(shared_this, this);
        unique_ptr_CompilationState::op_assign_unique_ptr_CompilationState_ref(
            &raw mut (*this).compilation_state_,
            &mut rt::scoped(CompilationState::New(shared_this, detected_features)).0,
        );
        CompilationState::InitCompileJob((*this).compilation_state_.op_arrow());
        if (*(*this).module_.op_arrow()).num_declared_functions > 0 {
            unique_ptr_WasmCode_ptr_array::__Cr_op_assign_T_2ad63(
                &raw mut (*this).code_table_,
                &mut rt::scoped(make_unique_usize::<*mut WasmCode>(
                    (*(*this).module_.op_arrow()).num_declared_functions as usize,
                ))
                .0,
            );
            Self::InitializeCodePointerTableHandles(this, (*(*this).module_.op_arrow()).num_declared_functions);
            unique_ptr_atomic_u32_array::__Cr_op_assign_T_2ad63(
                &raw mut (*this).tiering_budgets_,
                &mut rt::scoped(make_unique_atomic_u32_array_0(
                    (*(*this).module_.op_arrow()).num_declared_functions as usize,
                ))
                .0,
            );
            // The tiering budget is accessed directly from generated code.
            fill_n_atomic_u32_ptr_u32_FlagValue_i32(
                (*this).tiering_budgets_.get(),
                (*(*this).module_.op_arrow()).num_declared_functions,
                &raw const (*v8_flags.p()).wasm_tiering_budget,
            );
        }
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        // Even though there cannot be another thread using this object (since we
        // are just constructing it), we need to hold the mutex to fulfill the
        // precondition of {WasmCodeAllocator::Init}, which calls
        // {NativeModule::AddCodeSpaceLocked}.
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        let initial_region = *VirtualMemory::region(code_space);
        {
            rt::temp!(t_4, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_4.p(), code_space);
            WasmCodeAllocator::Init(&raw mut (*this).code_allocator_, t_4.live());
        }
        let has_code_space = initial_region.size() > 0;
        if has_code_space {
            WasmCodeAllocator::InitializeCodeRange(&raw mut (*this).code_allocator_, this, initial_region);
            Self::AddCodeSpaceLocked(this, initial_region);
        }
        if (*v8_flags.p()).wasm_code_coverage.to_bool() && (*this).module_.__Cr_to_bool_const_1dd2b() {
            shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).coverage_data_,
                &mut rt::scoped(make_shared_WasmModuleCoverageData_u32_ref_0(
                    (*(*this).module_.op_arrow()).num_declared_functions,
                ))
                .0,
            );
        }
    }

    pub unsafe fn TryLoadSourceMap(this: *mut Self, isolate: *mut Isolate) {
        let load_wasm_source_map = Isolate::wasm_load_source_map_callback(isolate);
        if !load_wasm_source_map.is_some() {
            return;
        }
        if !Self::GetWasmSourceMap(this).is_null() {
            return;
        }
        let symbol = __Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index_const(
            &raw const (*(*this).module_.op_arrow()).debug_symbols,
            WasmDebugSymbols::SourceMap as usize,
        );
        if (*symbol).type_ != WasmDebugSymbols::SourceMap {
            return;
        }
        if (*symbol).external_url.is_empty() {
            return;
        }
        let wire_bytes = ModuleWireBytes::new(Self::wire_bytes(this));
        let external_url = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, (*symbol).external_url);
        rt::local!(external_url_string, string);
        string::ctor_i8_ptr(external_url_string, external_url.data(), external_url.size(), rt::zeroed!(allocator<i8>));
        let _external_url_string = rt::guard(external_url_string);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        let source_map_str: Local<String_> =
            rt::known(load_wasm_source_map)(v8_isolate, string::__Cr_c_str_const_e0295(external_url_string));
        if source_map_str.base.base.IsEmpty() {
            return;
        }
        Self::SetWasmSourceMapIfUnset(this, make_unique_WasmModuleSourceMap_0(v8_isolate, source_map_str));
    }

    /// Log all owned code in the given isolate, using the given script as the
    /// containing script. Use this after transferring the module to a new isolate
    /// or when enabling a component that needs all code to be logged (profiler).
    pub unsafe fn LogWasmCodes(this: *mut Self, isolate: *mut Isolate, script: DirectHandle<Script>) {
        if !WasmCode::ShouldBeLogged(isolate) {
            return;
        }
        Self::TryLoadSourceMap(this, isolate);
        let url_obj = Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut source_url: unique_ptr_i8_array = if IsString(url_obj) {
            crate::src::objects::string::String_::ToCString(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::string::String_>(
                    url_obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                std::ptr::null_mut::<usize>(),
            )
        } else {
            let p_1 = rt::operator_new(size_of::<[i8; 1]>()) as *mut i8;
            *p_1 = 0;
            unique_ptr_i8_array::new_445(p_1)
        };
        let _source_url = rt::guard(&raw mut source_url);
        // Log all owned code, not just the current entries in the code table. This
        // will also include import wrappers.
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        {
            rt::local!(range_1, vector_WasmCode_ptr);
            Self::SnapshotAllOwnedCode(range_1, this);
            let _range_1 = rt::guard(range_1);
            for code in rt::each(vector_WasmCode_ptr::begin(range_1).__i_, vector_WasmCode_ptr::end(range_1).__i_) {
                WasmCode::LogCode(
                    *code,
                    isolate,
                    source_url.get(),
                    Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                );
            }
        }
    }

    /// Apply relocations to newly copied code in {dst_code_bytes}.
    /// {reserved_code} is the pre-allocated memory for the {WasmCode} object,
    /// needed for self-referential WASM_CODE_POINTER relocations. Does not require
    /// {allocation_mutex_}.
    pub unsafe fn ApplyRelocations(
        this: *const Self,
        jit_allocation: *mut WritableJitAllocation,
        dst_code_bytes: base_Vector_02473<u8>,
        reloc_info: base_Vector_d161b<u8>,
        desc: *const CodeDesc,
        jump_tables: *const NativeModule_JumpTablesRef,
        reserved_code: *mut WasmCode,
    ) {
        let delta: isize = rt::ptr_diff(dst_code_bytes.begin(), (*desc).buffer);
        let mode_mask = *RelocInfo_kApplyMask.p()
            | RelocInfo::ModeMask(RelocInfo::WASM_CALL)
            | RelocInfo::ModeMask(RelocInfo::WASM_STUB_CALL)
            | RelocInfo::ModeMask(RelocInfo::WASM_CODE_POINTER_TABLE_ENTRY)
            | RelocInfo::ModeMask(RelocInfo::WASM_CODE_POINTER);
        let code_start = dst_code_bytes.begin() as usize;
        let constant_pool_start = code_start.wrapping_add((*desc).constant_pool_offset as usize);
        {
            rt::local!(it, WritableRelocIterator);
            WritableRelocIterator::ctor_Vector_u8(
                it,
                jit_allocation,
                dst_code_bytes,
                reloc_info,
                constant_pool_start,
                mode_mask,
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                let mode = RelocInfo::rmode(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                ) as *const RelocInfo);
                if RelocInfo::IsWasmCall(mode) {
                    let call_tag = RelocInfo::wasm_call_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    ) as *const RelocInfo);
                    let target = Self::GetNearCallTargetForFunction(this, call_tag, jump_tables);
                    WritableRelocInfo::set_wasm_call_address(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        target,
                    );
                } else if RelocInfo::IsWasmStubCall(mode) {
                    let stub_call_tag = RelocInfo::wasm_call_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    ) as *const RelocInfo);
                    let builtin = stub_call_tag as Builtin;
                    let entry = Self::GetJumpTableEntryForBuiltin(this, builtin, jump_tables);
                    WritableRelocInfo::set_wasm_stub_call_address(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        entry,
                    );
                } else if RelocInfo::IsWasmCodePointerTableEntry(mode) {
                    let function_index = RelocInfo::wasm_code_pointer_table_entry(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *const RelocInfo,
                    )
                    .value();
                    let target = Self::GetCodePointerHandle(this, function_index as i32);
                    WritableRelocInfo::set_wasm_code_pointer_table_entry(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        target,
                        SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::IsWasmCodePointer(mode) {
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
                RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                );
            }
        }
    }

    /// Adds anonymous code for testing purposes. Requires an active
    /// {WasmCodeRefScope} and a successful {result} without assumptions.
    pub unsafe fn AddCodeForTesting(
        this: *mut Self,
        result: *const WasmCompilationResult,
        signature_hash: usize,
    ) -> *mut WasmCode {
        let desc = &raw const (*result).code_desc;
        let reloc_info = base_Vector_d161b::<u8>::new_T_usize(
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
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        let dst_code_bytes =
            WasmCodeAllocator::AllocateForCode(&raw mut (*this).code_allocator_, this, (*desc).instr_size as usize);
        // Reserve memory for WasmCode. We need the pointer for the reloc info.
        let reserved_code = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        let jump_tables = Self::FindJumpTablesForRegionLocked(this, AddressRegionOf_Vector_u8_ref(dst_code_bytes));
        {
            rt::local!(jit_allocation, WritableJitAllocation);
            ThreadIsolation::RegisterJitAllocation(
                jit_allocation,
                dst_code_bytes.begin() as usize,
                dst_code_bytes.size(),
                thread_isolation_jit_allocation_type::kWasmCode,
                true,
            );
            let _jit_allocation = rt::guard(jit_allocation);
            WritableJitAllocation::CopyCode(jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            Self::ApplyRelocations(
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
        FlushInstructionCache_void_ptr(dst_code_bytes.begin() as *mut rt::c_void, dst_code_bytes.size());
        WasmCode::ctor(
            reserved_code,
            this,
            kAnonymousFuncIndex,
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
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).trapping_instructions_data,
            )),
            reloc_info,
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).source_positions,
            )),
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).inlining_positions,
            )),
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).deopt_data,
            )),
            GetCodeKind(result),
            (*result).result_tier,
            (*result).for_debugging,
            signature_hash,
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).effect_handlers,
            )),
            (*result).frame_has_feedback_slot,
        );
        let mut unique_code = unique_ptr_WasmCode::new_165(reserved_code);
        let _unique_code = rt::guard(&raw mut unique_code);
        WasmCode::MaybePrint(unique_code.op_arrow());
        WasmCode::Validate(unique_code.op_arrow());
        // Test code is anonymous and does not participate in assumption tracking.
        Self::PublishCodeLocked(
            this,
            unique_ptr_WasmCode::new(&raw mut unique_code),
            *UnpublishedWasmCode_kNoAssumptions.p(),
            false,
        )
    }

    /// Allocates and initializes the {lazy_compile_table_} and initializes the
    /// first jump table with jumps to the {lazy_compile_table_}.
    pub unsafe fn InitializeJumpTableForLazyCompilation(this: *mut Self, num_wasm_functions: u32) {
        if num_wasm_functions == 0 {
            return;
        }
        (*this).lazy_compile_table_ = Self::CreateEmptyJumpTableLocked(
            this,
            JumpTableAssembler::SizeForNumberOfLazyFunctions(num_wasm_functions) as i32,
            native_module_jump_table_type::kLazyCompileTable,
        );
        let _cmp = CmpEQImpl_i32_usize(1, vector_CodeSpaceData::size(&raw const (*this).code_space_data_));
        rt::check!(_cmp, V8_Fatal, c"1 == code_space_data_.size()");
        let code_space_data =
            vector_CodeSpaceData::op_index(&raw mut (*this).code_space_data_, 0) as *const NativeModule_CodeSpaceData;
        let compile_lazy_address = WasmCode::instruction_start((*code_space_data).far_jump_table).wrapping_add(
            JumpTableAssembler::FarJumpSlotIndexToOffset(BuiltinLookup::JumptableIndexForBuiltin(
                builtin::WasmCompileLazy,
            ) as u32) as usize,
        );
        JumpTableAssembler::GenerateLazyCompileTable(
            WasmCode::instruction_start((*this).lazy_compile_table_),
            num_wasm_functions,
            (*(*this).module_.op_arrow()).num_imported_functions,
            compile_lazy_address,
        );
        JumpTableAssembler::InitializeJumpsToLazyCompileTable(
            WasmCode::instruction_start((*code_space_data).jump_table),
            num_wasm_functions,
            WasmCode::instruction_start((*this).lazy_compile_table_),
        );
        let code_pointer_table = GetProcessWideWasmCodePointerTable();
        let mut write_scope = RwxMemoryWriteScope::new(c"Initialize WasmCodePointerTable".as_ptr());
        let _write_scope = rt::guard(&raw mut write_scope);
        let type_canonicalizer = GetTypeCanonicalizer();
        for i in 0..num_wasm_functions {
            let signature_hash = WasmModule::signature_hash(
                (*this).module_.op_arrow(),
                type_canonicalizer,
                (*(*this).module_.op_arrow()).num_imported_functions.wrapping_add(i),
            );
            WasmCodePointerTable::SetEntrypointWithWriteScope(
                code_pointer_table,
                *(*this).code_pointer_handles_.__Cr_op_index_usize_const_49957(i as usize),
                WasmCode::instruction_start((*code_space_data).jump_table)
                    .wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset(i) as usize),
                signature_hash,
                &raw mut write_scope,
            );
        }
    }

    /// Use {UseLazyStubLocked} to setup lazy compilation per function. It will use
    /// the existing {WasmCode::kWasmCompileLazy} runtime stub and populate the
    /// jump table with trampolines accordingly.
    pub unsafe fn UseLazyStubLocked(this: *mut Self, func_index: u32) {
        // Avoid opening a new write scope per function. The caller should hold the
        // scope instead.

        // Add jump table entry for jump to the lazy compile stub.
        let slot_index = declared_function_index(Self::module(this), func_index as i32) as u32;
        let jump_table_target = WasmCode::instruction_start((*this).main_jump_table_)
            .wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset(slot_index) as usize);
        let lazy_compile_target = WasmCode::instruction_start((*this).lazy_compile_table_)
            .wrapping_add(JumpTableAssembler::LazyCompileSlotIndexToOffset(slot_index) as usize);
        let signature_hash = WasmModule::signature_hash((*this).module_.op_arrow(), GetTypeCanonicalizer(), func_index);
        Self::PatchJumpTablesLocked(this, slot_index, lazy_compile_target, jump_table_target, signature_hash);
    }

    pub unsafe fn FreeCodePointerTableHandles(this: *mut Self) {
        let code_pointer_table = GetProcessWideWasmCodePointerTable();
        let mut i: u32 = 0;
        while (i as usize) < (*this).code_pointer_handles_size_ {
            WasmCodePointerTable::FreeEntry(
                code_pointer_table,
                *(*this).code_pointer_handles_.__Cr_op_index_usize_const_49957(i as usize),
            );
            i = i.wrapping_add(1);
        }
        unique_ptr_WasmCodePointer_array::__Cr_reset_mutrtcvoid_e8569(
            &raw mut (*this).code_pointer_handles_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).code_pointer_handles_size_ = 0;
    }

    /// Initialize/Free the code pointer table handles for declared functions.
    pub unsafe fn InitializeCodePointerTableHandles(this: *mut Self, num_wasm_functions: u32) {
        if (*this).code_pointer_handles_size_ != 0 {
            // During testing, we might already have code pointer handles allocated.
            Self::FreeCodePointerTableHandles(this);
        }
        unique_ptr_WasmCodePointer_array::__Cr_op_assign_T_2ad63(
            &raw mut (*this).code_pointer_handles_,
            &mut rt::scoped(make_unique_WasmCodePointer_array_0(num_wasm_functions as usize)).0,
        );
        (*this).code_pointer_handles_size_ = num_wasm_functions as usize;
        let code_pointer_table = GetProcessWideWasmCodePointerTable();
        for i in 0..num_wasm_functions {
            *(*this).code_pointer_handles_.__Cr_op_index_usize_const_49957(i as usize) =
                WasmCodePointerTable::AllocateUninitializedEntry(code_pointer_table);
        }
    }

    pub unsafe fn AddCodeWithCodeSpace(
        this: *mut Self,
        index: i32,
        desc: *const CodeDesc,
        stack_slots: i32,
        ool_spill_count: i32,
        tagged_parameter_slots: u32,
        trapping_instructions_data: base_Vector_d161b<u8>,
        source_position_table: base_Vector_d161b<u8>,
        inlining_positions: base_Vector_d161b<u8>,
        deopt_data: base_Vector_d161b<u8>,
        kind: WasmCode_Kind,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        effect_handlers: base_Vector_d161b<u8>,
        frame_has_feedback_slot: bool,
        dst_code_bytes: base_Vector_02473<u8>,
        jump_tables: *const NativeModule_JumpTablesRef,
    ) -> unique_ptr_WasmCode {
        let mut reloc_info = base_Vector_d161b::<u8>::new_T_usize(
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
            rt::local!(jit_allocation, WritableJitAllocation);
            ThreadIsolation::LookupJitAllocation(
                jit_allocation,
                dst_code_bytes.begin() as usize,
                dst_code_bytes.size(),
                thread_isolation_jit_allocation_type::kWasmCode,
                true,
            );
            let _jit_allocation = rt::guard(jit_allocation);
            WritableJitAllocation::CopyCode(jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            Self::ApplyRelocations(this, jit_allocation, dst_code_bytes, reloc_info, desc, jump_tables, reserved_code);
        }
        // Flush the i-cache after relocation.
        FlushInstructionCache_void_ptr(dst_code_bytes.begin() as *mut rt::c_void, dst_code_bytes.size());
        // Liftoff code will not be relocated or serialized, thus do not store any
        // relocation information.
        if tier == execution_tier::kLiftoff {
            reloc_info = base_Vector_d161b::<u8>::new();
        }
        let signature_hash =
            WasmModule::signature_hash((*this).module_.op_arrow(), GetTypeCanonicalizer(), index as u32);
        WasmCode::ctor(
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
        let mut unique_code = unique_ptr_WasmCode::new_165(reserved_code);
        let _unique_code = rt::guard(&raw mut unique_code);
        WasmCode::MaybePrint(unique_code.op_arrow());
        WasmCode::Validate(unique_code.op_arrow());
        core::mem::forget(_unique_code);
        unique_code
    }

    /// {PublishCode} makes the code available to the system by entering it into
    /// the code table and patching the jump table. It returns a raw pointer to the
    /// {WasmCode} object in the argument. Ownership is transferred to the
    /// {NativeModule}. Returns {nullptr} if the {AssumptionsJournal} in the
    /// argument is non-nullptr and contains invalid assumptions.
    pub unsafe fn PublishCode(this: *mut Self, mut unpublished_code: UnpublishedWasmCode) -> *mut WasmCode {
        let _unpublished_code = rt::guard(&raw mut unpublished_code);
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        Self::PublishCodeLocked(
            this,
            unique_ptr_WasmCode::new(&raw mut unpublished_code.code),
            unpublished_code.assumptions.get(),
            unpublished_code.for_deopt,
        )
    }

    pub unsafe fn PublishCode_Vector_UnpublishedWasmCode(
        ret: *mut vector_WasmCode_ptr,
        this: *mut Self,
        unpublished_codes: base_Vector_02473<UnpublishedWasmCode>,
    ) {
        *ret = vector_WasmCode_ptr::new();
        let _published_code = rt::guard(ret);
        vector_WasmCode_ptr::__Cr_reserve_usize_4df19(ret, unpublished_codes.size());
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        // The published code is put into the top-most surrounding {WasmCodeRefScope}.
        for unpublished_code in rt::each(unpublished_codes.begin(), unpublished_codes.end()) {
            let code = Self::PublishCodeLocked(
                this,
                unique_ptr_WasmCode::new(&raw mut (*unpublished_code).code),
                (*unpublished_code).assumptions.get(),
                (*unpublished_code).for_deopt,
            );
            if code.is_null() {
                // There were invalid assumptions in the code.
                continue;
            }
            vector_WasmCode_ptr::__Cr_push_back_T_7444b(ret, code);
        }
        core::mem::forget(_published_code);
    }

    /// Clears outdated code as necessary when a new instantiation's imports
    /// conflict with previously seen well-known imports.
    pub unsafe fn UpdateWellKnownImports(this: *mut Self, entries: base_Vector_02473<u8>) {
        // The {~WasmCodeRefScope} destructor must run after releasing the {lock},
        // to avoid lock order inversion.
        rt::local!(ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(ref_scope);
        let _ref_scope = rt::guard(ref_scope);
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        let result = WellKnownImportsList::Update(
            &raw mut (*((*this).module_.op_arrow() as *mut WasmModule)).type_feedback.well_known_imports,
            entries,
        );
        if base_op_eq_T_T_b5b25::<UpdateResultTag>(result, WellKnownImportsList::kFoundIncompatibility) {
            Self::RemoveCompiledCode(this, native_module_remove_filter::kRemoveTurbofanCode);
        }
    }
}

pub unsafe fn GetCodeKind(result: *const WasmCompilationResult) -> WasmCode_Kind {
    match (*result).kind {
        WasmCompilationResult::kWasmToJsWrapper => WasmCode::kWasmToJsWrapper,
        WasmCompilationResult::kFunction => WasmCode::kWasmFunction,
        WasmCompilationResult::kStackEntryWrapper => WasmCode::kWasmStackEntryWrapper,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl NativeModule {
    /// Hold the {allocation_mutex_} when calling {PublishCodeLocked}.
    /// This takes the code by value because ownership will be transferred to the
    /// {NativeModule}. The {AssumptionsJournal} (if provided) will be checked
    /// before publishing the code, but should only be deallocated by the caller
    /// after releasing the lock, to keep the critical section small.
    pub unsafe fn PublishCodeLocked(
        this: *mut Self,
        mut owned_code: unique_ptr_WasmCode,
        assumptions: *mut AssumptionsJournal,
        for_deopt: bool,
    ) -> *mut WasmCode {
        let _owned_code = rt::guard(&raw mut owned_code);
        if !assumptions.is_null() {
            // We should not allocate an empty set to avoid unnecessary overhead.
            // Only Turbofan makes assumptions.
            // Assumptions are not used for imports.
            let current = &raw mut (*((*this).module_.op_arrow() as *mut WasmModule)).type_feedback.well_known_imports;
            let range_1 = AssumptionsJournal::import_statuses(assumptions);
            let mut begin_1 = vector_pair_u32_u8::begin_const(range_1);
            let end_1 = vector_pair_u32_u8::end_const(range_1);
            while !__Cr_op_eq_T_T_1f82b::<pair<u32, u8>>(begin_1, end_1) {
                let mut parts = *begin_1.op_deref();
                let import_index = __Cr_get_T_610_8d36b::<u32, WellKnownImport>(&raw mut parts);
                let status = __Cr_get_T_610_04e97::<u32, WellKnownImport>(&raw mut parts);
                if (*current).get(*import_index as i32) != *status {
                    CompilationState::AllowAnotherTopTierJob(
                        (*this).compilation_state_.op_arrow(),
                        WasmCode::index(owned_code.op_arrow()) as u32,
                    );
                    return std::ptr::null_mut::<WasmCode>();
                }
                __wrap_iter_const_pair_u32_u8_ptr::__Cr_op_inc_9f5ff(&raw mut begin_1);
            }
        }
        let code = owned_code.get();
        // Establish a release-acquire relationship with find_wasmfx_handler_stack.
        // Although hardware synchronization is guaranteed transitively via the
        // instruction cache flushing barriers (or x64 TSO) when publishing JIT code,
        // C++ compilers and TSan do not understand this JIT-to-C++ data flow and
        // report a false positive data race.
        vector_unique_ptr_WasmCode::__Cr_emplace_back_T_1091_e9251(
            &raw mut (*this).new_owned_code_,
            &raw mut owned_code,
        );
        // Add the code to the surrounding code ref scope, so the returned pointer is
        // guaranteed to stay valid.
        WasmCodeRefScope::AddRef(code);
        if WasmCode::index(code) < (*(*this).module_.op_arrow()).num_imported_functions as i32 {
            return code;
        }
        WasmCode::RegisterTrapHandlerData(code);
        // Assume an order of execution tiers that represents the quality of their
        // generated code.
        let slot_idx = declared_function_index(Self::module(this), WasmCode::index(code)) as u32;
        let prior_code = *(*this).code_table_.__Cr_op_index_usize_const_49957(slot_idx as usize);
        // If we are tiered down, install all debugging code (except for stepping
        // code, which is only used for a single frame and never installed in the
        // code table of jump table). Otherwise, install code if it was compiled
        // with a higher tier.
        if Self::should_update_code_table(this, code, prior_code, for_deopt) {
            *(*this).code_table_.__Cr_op_index_usize_const_49957(slot_idx as usize) = code;
            if !prior_code.is_null() {
                // Code in the code table is always live, so `AddRef` can be used instead
                // of `AddRefIfNotDying`.
                WasmCodeRefScope::AddRef(prior_code);
                // The code is added to the current {WasmCodeRefScope}, hence the ref
                // count cannot drop to zero here.
                WasmCode::DecRefOnLiveCode(prior_code);
            }
            Self::PatchJumpTablesLocked(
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
            WasmCode::DecRefOnLiveCode(code);
        }
        code
    }

    pub unsafe fn should_update_code_table(
        this: *const Self,
        new_code: *mut WasmCode,
        prior_code: *mut WasmCode,
        for_deopt: bool,
    ) -> bool {
        if WasmCode::for_debugging(new_code) == kForStepping {
            // Never install stepping code.
            return false;
        }
        if (*this).debug_state_ == kDebugging {
            if WasmCode::for_debugging(new_code) == kNotForDebugging {
                // In debug state, only install debug code.
                return false;
            }
            if !prior_code.is_null() && WasmCode::for_debugging(prior_code) > WasmCode::for_debugging(new_code) {
                // In debug state, install breakpoints over normal debug code.
                return false;
            }
        }
        // In kNoDebugging:
        // Install if the tier is higher than before or we replace debugging code with
        // non-debugging code. Also allow installing a lower tier if we are
        // deopting.
        if !prior_code.is_null()
            && WasmCode::for_debugging(prior_code) == 0
            && WasmCode::tier(prior_code) > WasmCode::tier(new_code)
            && !for_deopt
        {
            return false;
        }
        true
    }

    /// ReinstallDebugCode does a subset of PublishCode: It installs the code in
    /// the code table and patches the jump table. The given code must be debug
    /// code (with breakpoints) and must be owned by this {NativeModule} already.
    /// This method is used to re-instantiate code that was removed from the code
    /// table and jump table via another {PublishCode}.
    pub unsafe fn ReinstallDebugCode(this: *mut Self, code: *mut WasmCode) {
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        // If the module is tiered up by now, do not reinstall debug code.
        if (*this).debug_state_ != kDebugging {
            return;
        }
        let slot_idx = declared_function_index(Self::module(this), WasmCode::index(code)) as u32;
        let prior_code = *(*this).code_table_.__Cr_op_index_usize_const_49957(slot_idx as usize);
        if !prior_code.is_null() {
            // The code is added to the current {WasmCodeRefScope}, hence the ref
            // count cannot drop to zero here.
            WasmCodeRefScope::AddRef(prior_code);
            WasmCode::DecRefOnLiveCode(prior_code);
        }
        *(*this).code_table_.__Cr_op_index_usize_const_49957(slot_idx as usize) = code;
        WasmCode::IncRef(code);
        Self::PatchJumpTablesLocked(
            this,
            slot_idx,
            WasmCode::instruction_start(code),
            WasmCode::instruction_start(code),
            WasmCode::signature_hash(code),
        );
    }

    pub unsafe fn AllocateForDeserializedCode(this: *mut Self, total_code_size: usize) -> pair_Vector_u8_JumpTablesRef {
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        let code_space = WasmCodeAllocator::AllocateForCode(&raw mut (*this).code_allocator_, this, total_code_size);
        let jump_tables = Self::FindJumpTablesForRegionLocked(this, AddressRegionOf_Vector_u8_ref(code_space));
        pair_Vector_u8_JumpTablesRef::__Cr_new_T_T_155_a811d(code_space, jump_tables)
    }

    pub unsafe fn AddDeserializedCode(
        this: *mut Self,
        index: i32,
        instructions: base_Vector_02473<u8>,
        stack_slots: i32,
        ool_spills: i32,
        tagged_parameter_slots: u32,
        safepoint_table_offset: i32,
        handler_table_offset: i32,
        constant_pool_offset: i32,
        code_comments_offset: i32,
        jump_table_info_offset: i32,
        unpadded_binary_size: i32,
        trapping_instructions_data: base_Vector_d161b<u8>,
        reloc_info: base_Vector_d161b<u8>,
        source_position_table: base_Vector_d161b<u8>,
        inlining_positions: base_Vector_d161b<u8>,
        deopt_data: base_Vector_d161b<u8>,
        kind: WasmCode_Kind,
        tier: ExecutionTier,
        effect_handlers: base_Vector_d161b<u8>,
    ) -> unique_ptr_WasmCode {
        let signature_hash =
            WasmModule::signature_hash((*this).module_.op_arrow(), GetTypeCanonicalizer(), index as u32);
        let p_1 = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        WasmCode::ctor(
            p_1,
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
            kNotForDebugging,
            signature_hash,
            effect_handlers,
            false,
        );
        unique_ptr_WasmCode::new_165(p_1)
    }

    /// Creates a snapshot of the current state of the code table, along with the
    /// current import statuses that these code objects depend on. This is useful
    /// to get a consistent view of the table (e.g. used by the serializer).
    pub unsafe fn SnapshotCodeTable(ret: *mut pair<vector_WasmCode_ptr, vector_JsType>, this: *const Self) {
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        let start = (*this).code_table_.get();
        let end = start.offset((*(*this).module_.op_arrow()).num_declared_functions as isize);
        let range_1 = base_VectorOf_T_usize_249_a1b3f::<*mut WasmCode>(start, rt::ptr_diff(end, start) as usize);
        for code in rt::values(range_1.begin(), range_1.end()) {
            // Code in the code table is always live, so `AddRef` can be used instead
            // of `AddRefIfNotDying`.
            if !code.is_null() {
                WasmCodeRefScope::AddRef(code);
            }
        }
        rt::local!(import_statuses, vector_JsType);
        vector_JsType::__Cr_ctor_usize_4b223(
            import_statuses,
            (*(*this).module_.op_arrow()).num_imported_functions as usize,
        );
        let _import_statuses = rt::guard(import_statuses);
        let mut i: u32 = 0;
        while i < (*(*this).module_.op_arrow()).num_imported_functions {
            *vector_JsType::op_index(import_statuses, i as usize) =
                (*((*this).module_.op_arrow() as *mut WasmModule)).type_feedback.well_known_imports.get(i as i32);
            i = i.wrapping_add(1);
        }
        *ret = {
            rt::temp!(t_1, vector_WasmCode_ptr);
            vector_WasmCode_ptr::__Cr_ctor_T_T_211_fca0f(t_1.p(), start, end);
            pair::<vector_WasmCode_ptr, vector_JsType>::new_72f5(t_1.live(), import_statuses)
        };
    }

    /// Creates a snapshot of all {owned_code_}, will transfer new code (if any) to
    /// {owned_code_}.
    pub unsafe fn SnapshotAllOwnedCode(ret: *mut vector_WasmCode_ptr, this: *const Self) {
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        if !vector_unique_ptr_WasmCode::empty(&raw const (*(this as *mut Self)).new_owned_code_) {
            Self::TransferNewOwnedCodeLocked(this);
        }
        *ret = vector_WasmCode_ptr::new();
        let _all_code = rt::guard(ret);
        vector_WasmCode_ptr::__Cr_reserve_usize_4df19(
            ret,
            map_usize_unique_ptr_WasmCode::size(&raw const (*(this as *mut Self)).owned_code_),
        );
        let mut begin_1 =
            map_usize_unique_ptr_WasmCode::begin::<__tree_node_f73a>(&raw mut (*(this as *mut Self)).owned_code_);
        let end_1 = map_usize_unique_ptr_WasmCode::end::<__tree_node_f73a>(&raw mut (*(this as *mut Self)).owned_code_);
        while __Cr_op_ne_T_T_c0603::<usize, unique_ptr_WasmCode, __tree_node_f73a>(begin_1, end_1) {
            'next: {
                let parts = __map_iterator::<__tree_iterator_af71>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
                let unique_code_ptr = __Cr_get_T_598_ee0ff::<usize, unique_ptr_WasmCode>(parts);
                if WasmCodeRefScope::AddRefIfNotDying((*unique_code_ptr).get()).is_null() {
                    break 'next;
                }
                vector_WasmCode_ptr::__Cr_push_back_T_780bf(ret, (*unique_code_ptr).get());
            }
            __map_iterator::<__tree_iterator_af71>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_all_code);
    }

    pub unsafe fn GetCode(this: *const Self, index: u32) -> *mut WasmCode {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        let code = *(*this)
            .code_table_
            .__Cr_op_index_usize_const_49957(declared_function_index(Self::module(this), index as i32) as usize);
        // Code in the code table is always live, so `AddRef` can be used instead of
        // `AddRefIfNotDying`.
        if !code.is_null() {
            WasmCodeRefScope::AddRef(code);
        }
        code
    }

    pub unsafe fn HasCode(this: *const Self, index: u32) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        !(*(*this)
            .code_table_
            .__Cr_op_index_usize_const_49957(declared_function_index(Self::module(this), index as i32) as usize))
        .is_null()
    }

    pub unsafe fn HasCodeWithTier(this: *const Self, index: u32, tier: ExecutionTier) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        !(*(*this).code_table_.__Cr_op_index_usize_const_49957(declared_function_index(Self::module(this), index as i32) as usize)).is_null() && WasmCode::tier(*(*this).code_table_.__Cr_op_index_usize_const_49957(declared_function_index(Self::module(this), index as i32) as usize)) == tier
    }

    /// Protected by {allocation_mutex_}.
    /// Does nothing if {source_map_} is already populated.
    pub unsafe fn SetWasmSourceMapIfUnset(this: *mut Self, mut source_map: unique_ptr_WasmModuleSourceMap) {
        let _source_map = rt::guard(&raw mut source_map);
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        if (*this).source_map_.to_bool() {
            return;
        }
        unique_ptr_WasmModuleSourceMap::op_assign_unique_ptr_WasmModuleSourceMap_ref(
            &raw mut (*this).source_map_,
            &raw mut source_map,
        );
    }

    pub unsafe fn GetWasmSourceMap(this: *const Self) -> *mut WasmModuleSourceMap {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        (*this).source_map_.get()
    }

    pub unsafe fn CreateEmptyJumpTableLocked(
        this: *mut Self,
        jump_table_size: i32,
        type_: NativeModule_JumpTableType,
    ) -> *mut WasmCode {
        Self::CreateEmptyJumpTableInRegionLocked(this, jump_table_size, kUnrestrictedRegion, type_)
    }
}

pub unsafe fn ToAllocationType(type_: NativeModule_JumpTableType) -> ThreadIsolation_JitAllocationType {
    match type_ {
        native_module_jump_table_type::kJumpTable => return thread_isolation_jit_allocation_type::kWasmJumpTable,
        native_module_jump_table_type::kFarJumpTable => return thread_isolation_jit_allocation_type::kWasmFarJumpTable,
        native_module_jump_table_type::kLazyCompileTable => {
            return thread_isolation_jit_allocation_type::kWasmLazyCompileTable;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl NativeModule {
    pub unsafe fn CreateEmptyJumpTableInRegionLocked(
        this: *mut Self,
        jump_table_size: i32,
        region: AddressRegion,
        type_: NativeModule_JumpTableType,
    ) -> *mut WasmCode {
        // Only call this if we really need a jump table.
        let code_space = WasmCodeAllocator::AllocateForCodeInRegion(
            &raw mut (*this).code_allocator_,
            this,
            jump_table_size as usize,
            region,
        );
        {
            rt::local!(jit_allocation, WritableJitAllocation);
            ThreadIsolation::RegisterJitAllocation(
                jit_allocation,
                code_space.begin() as usize,
                code_space.size(),
                ToAllocationType(type_),
                false,
            );
            let _jit_allocation = rt::guard(jit_allocation);
            WritableJitAllocation::ClearBytes(jit_allocation, 0, code_space.size());
        }
        let p_1 = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        WasmCode::ctor(
            p_1,
            /* native_module */ this,
            /* index */ kAnonymousFuncIndex,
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
            /* trapping_instructions */ base_Vector_d161b::<u8>::new(),
            /* reloc_info */ base_Vector_d161b::<u8>::new(),
            /* source_pos */ base_Vector_d161b::<u8>::new(),
            /* inlining pos */ base_Vector_d161b::<u8>::new(),
            /* deopt data */ base_Vector_d161b::<u8>::new(),
            /* kind */ WasmCode::kJumpTable,
            /* tier */ execution_tier::kNone,
            /* for_debugging */ kNotForDebugging,
            /* signature_hash */ 0,
            base_Vector_d161b::<u8>::new(),
            false,
        );
        let mut code = unique_ptr_WasmCode::new_165(p_1); // effect handlers
        let _code = rt::guard(&raw mut code);
        Self::PublishCodeLocked(
            this,
            unique_ptr_WasmCode::new(&raw mut code),
            *UnpublishedWasmCode_kNoAssumptions.p(),
            false,
        )
    }

    /// Hold the {allocation_mutex_} when calling one of these methods.
    /// {slot_index} is the index in the declared functions, i.e. function index
    /// minus the number of imported functions.
    /// The {code_pointer_table_target} will be used to update the code pointer
    /// table. It should usually be the same as target, except for jump to the lazy
    /// compile table which doesn't have the bti instruction on ARM and is thus not
    /// a valid target for indirect branches.
    pub unsafe fn PatchJumpTablesLocked(
        this: *mut Self,
        slot_index: u32,
        target: usize,
        code_pointer_table_target: usize,
        signature_hash: usize,
    ) {
        WasmCodePointerTable::SetEntrypointAndSignature(
            GetProcessWideWasmCodePointerTable(),
            *(*this).code_pointer_handles_.__Cr_op_index_usize_const_49957(slot_index as usize),
            code_pointer_table_target,
            signature_hash,
        );
        for code_space_data in rt::each(
            vector_CodeSpaceData::begin(&raw mut (*this).code_space_data_).__i_,
            vector_CodeSpaceData::end(&raw mut (*this).code_space_data_).__i_,
        ) {
            // TODO(sroettger): need to unlock both jump tables together
            if (*code_space_data).jump_table.is_null() {
                continue;
            }
            rt::local!(writable_jump_tables, WritableJumpTablePair);
            ThreadIsolation::LookupJumpTableAllocations(
                writable_jump_tables,
                WasmCode::instruction_start((*code_space_data).jump_table),
                (*(*code_space_data).jump_table).instructions_size_ as usize,
                WasmCode::instruction_start((*code_space_data).far_jump_table),
                (*(*code_space_data).far_jump_table).instructions_size_ as usize,
            );
            let _writable_jump_tables = rt::guard(writable_jump_tables);
            Self::PatchJumpTableLocked(this, writable_jump_tables, code_space_data, slot_index, target);
        }
    }

    pub unsafe fn PatchJumpTableLocked(
        this: *mut Self,
        jump_table_pair: *mut WritableJumpTablePair,
        code_space_data: *const NativeModule_CodeSpaceData,
        slot_index: u32,
        target: usize,
    ) {
        let jump_table_slot = WasmCode::instruction_start((*code_space_data).jump_table)
            .wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset(slot_index) as usize);
        let far_jump_table_offset = JumpTableAssembler::FarJumpSlotIndexToOffset(
            (BuiltinLookup::BuiltinCount() as u32).wrapping_add(slot_index),
        );
        // Only pass the far jump table start if the far jump table actually has a
        // slot for this function index (i.e. does not only contain runtime stubs).
        let has_far_jump_slot =
            (far_jump_table_offset as usize) < WasmCode::instructions((*code_space_data).far_jump_table).size();
        let far_jump_table_start = WasmCode::instruction_start((*code_space_data).far_jump_table);
        let far_jump_table_slot: usize = if has_far_jump_slot {
            far_jump_table_start.wrapping_add(far_jump_table_offset as usize)
        } else {
            kNullAddress
        };
        JumpTableAssembler::PatchJumpTableSlot(jump_table_pair, jump_table_slot, far_jump_table_slot, target);
    }

    /// Called by the {WasmCodeAllocator} to register a new code space.
    pub unsafe fn AddCodeSpaceLocked(this: *mut Self, region: AddressRegion) {
        // We do not need a code space if the NativeModule does not hold any
        // functions (wrappers live in the wrapper cache).
        // Each code space must be at least twice as large as the overhead per code
        // space. Otherwise, we are wasting too much memory.
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        let mut jump_table: *mut WasmCode = std::ptr::null_mut::<WasmCode>();
        let mut far_jump_table: *mut WasmCode = std::ptr::null_mut::<WasmCode>();
        let num_wasm_functions = (*(*this).module_.op_arrow()).num_declared_functions;
        let is_first_code_space = vector_CodeSpaceData::empty(&raw const (*this).code_space_data_);
        // We always need a far jump table, because it contains the runtime stubs.
        let needs_far_jump_table = !Self::FindJumpTablesForRegionLocked(this, region).is_valid();
        let needs_jump_table = num_wasm_functions > 0 && needs_far_jump_table;
        if needs_jump_table {
            // Allocate additional jump tables just as big as the first one.
            // This is in particular needed in cctests which add functions to the module
            // after the jump tables are already created (see
            // https://crbug.com/v8/14213).
            let jump_table_size = if is_first_code_space {
                JumpTableAssembler::SizeForNumberOfSlots(num_wasm_functions)
            } else {
                (*(*this).main_jump_table_).instructions_size_
            } as i32;
            jump_table = Self::CreateEmptyJumpTableInRegionLocked(
                this,
                jump_table_size,
                region,
                native_module_jump_table_type::kJumpTable,
            );
            rt::check!(
                region.contains(WasmCode::instruction_start(jump_table)),
                V8_Fatal,
                c"region.contains(jump_table->instruction_start())"
            );
        }
        if needs_far_jump_table {
            let num_function_slots = NumWasmFunctionsInFarJumpTable(num_wasm_functions);
            // See comment above for the size computation.
            let far_jump_table_size = if is_first_code_space {
                JumpTableAssembler::SizeForNumberOfFarJumpSlots(BuiltinLookup::BuiltinCount(), num_function_slots)
            } else {
                (*(*this).main_far_jump_table_).instructions_size_
            } as i32;
            far_jump_table = Self::CreateEmptyJumpTableInRegionLocked(
                this,
                far_jump_table_size,
                region,
                native_module_jump_table_type::kFarJumpTable,
            );
            rt::check!(
                region.contains(WasmCode::instruction_start(far_jump_table)),
                V8_Fatal,
                c"region.contains(far_jump_table->instruction_start())"
            );
            let embedded_data = EmbeddedData::FromBlob();
            rt::local!(builtin_addresses, [usize; 157]);
            for i in 0..BuiltinLookup::BuiltinCount() {
                *(builtin_addresses as *mut usize).offset(i as isize) = EmbeddedData::InstructionStartOf(
                    &raw const embedded_data,
                    BuiltinLookup::BuiltinForJumptableIndex(i),
                );
            }
            rt::local!(jit_allocation, WritableJitAllocation);
            ThreadIsolation::LookupJitAllocation(
                jit_allocation,
                WasmCode::instruction_start(far_jump_table),
                (*far_jump_table).instructions_size_ as usize,
                thread_isolation_jit_allocation_type::kWasmFarJumpTable,
                false,
            );
            let _jit_allocation = rt::guard(jit_allocation);
            JumpTableAssembler::GenerateFarJumpTable(
                jit_allocation,
                WasmCode::instruction_start(far_jump_table),
                builtin_addresses as *mut usize,
                BuiltinLookup::BuiltinCount(),
                num_function_slots,
            );
        }
        if is_first_code_space {
            // This can be updated and accessed without locks, since the addition of the
            // first code space happens during initialization of the {NativeModule},
            // where no concurrent accesses are possible.
            (*this).main_jump_table_ = jump_table;
            (*this).main_far_jump_table_ = far_jump_table;
        }
        vector_CodeSpaceData::__Cr_push_back_T_6da8b(
            &raw mut (*this).code_space_data_,
            &mut NativeModule_CodeSpaceData { region, jump_table, far_jump_table },
        );
        if is_first_code_space {
            Self::InitializeJumpTableForLazyCompilation(this, num_wasm_functions);
        }
        if !jump_table.is_null() && !is_first_code_space {
            // Patch the new jump table(s) with existing functions. If this is the first
            // code space, there cannot be any functions that have been compiled yet.
            let new_code_space_data =
                vector_CodeSpaceData::back(&raw mut (*this).code_space_data_) as *const NativeModule_CodeSpaceData;
            // TODO(sroettger): need to create two write scopes? Or have a write scope
            // for multiple allocations.
            rt::local!(writable_jump_tables, WritableJumpTablePair);
            ThreadIsolation::LookupJumpTableAllocations(
                writable_jump_tables,
                WasmCode::instruction_start((*new_code_space_data).jump_table),
                (*(*new_code_space_data).jump_table).instructions_size_ as usize,
                WasmCode::instruction_start((*new_code_space_data).far_jump_table),
                (*(*new_code_space_data).far_jump_table).instructions_size_ as usize,
            );
            let _writable_jump_tables = rt::guard(writable_jump_tables);
            for slot_index in 0..num_wasm_functions {
                if !(*(*this).code_table_.__Cr_op_index_usize_const_49957(slot_index as usize)).is_null() {
                    Self::PatchJumpTableLocked(
                        this,
                        writable_jump_tables,
                        new_code_space_data,
                        slot_index,
                        WasmCode::instruction_start(
                            *(*this).code_table_.__Cr_op_index_usize_const_49957(slot_index as usize),
                        ),
                    );
                } else if !(*this).lazy_compile_table_.is_null() {
                    // Use the main jump table as the target so that we don't have to add a
                    // landing pad instruction to the lazy compile table entries.
                    let main_jump_table_target = WasmCode::instruction_start((*this).main_jump_table_)
                        .wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset(slot_index) as usize);
                    Self::PatchJumpTableLocked(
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
    pub wire_bytes_: shared_ptr_UniqueArray_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleWireBytesStorage_vtable {
    pub destroy: unsafe fn(*mut NativeModuleWireBytesStorage),
    pub delete: unsafe fn(*mut NativeModuleWireBytesStorage),
    pub GetCode: unsafe fn(*const NativeModuleWireBytesStorage, usize) -> base_Vector_d161b<u8>,
    pub GetModuleBytes: unsafe fn(*const NativeModuleWireBytesStorage) -> __Cr_optional_15d95<ModuleWireBytes>,
}

pub static NativeModuleWireBytesStorage_VTABLE: rt::Const<(rt::VTable<NativeModuleWireBytesStorage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NativeModuleWireBytesStorage_vtable {
            destroy: NativeModuleWireBytesStorage::dtor,
            delete: |p0| unsafe {
                NativeModuleWireBytesStorage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1| unsafe { NativeModuleWireBytesStorage::GetCode(p0, rt::same_bytes(p1)) },
            GetModuleBytes: NativeModuleWireBytesStorage::GetModuleBytes,
        },
    },));

impl NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_UniqueArray_const_u8::dtor(&raw mut (*this).wire_bytes_);
        WireBytesStorage::dtor(this as *mut WireBytesStorage);
    }

    #[inline]
    pub unsafe fn new(mut wire_bytes: shared_ptr_UniqueArray_const_u8) -> Self {
        let _wire_bytes = rt::guard(&raw mut wire_bytes);
        let mut this = Self {
            base: WireBytesStorage::new(),
            wire_bytes_: shared_ptr_UniqueArray_const_u8::__Cr_new_T_8c1f9(&raw mut wire_bytes),
        };
        this.base.vptr = &raw const NativeModuleWireBytesStorage_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetCode(this: *const Self, ref_: WireBytesRef) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::base_new_T_59_857cb(
            UniqueArray::<u8, *const u8>::base_subspan_usize_usize_const_9dbaf(
                rt::scoped(atomic_load_UniqueArray_const_u8(&raw const (*this).wire_bytes_)).0.op_arrow(),
                ref_.offset() as usize,
                ref_.length() as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn GetModuleBytes(this: *const Self) -> __Cr_optional_15d95<ModuleWireBytes> {
        __Cr_optional_15d95::<ModuleWireBytes>::new_span_const_u8_0(
            UniqueArray::<u8, *const u8>::base_as_span_const_38485(
                rt::scoped(atomic_load_UniqueArray_const_u8(&raw const (*this).wire_bytes_)).0.op_arrow(),
            ),
        )
    }
}

impl NativeModule {
    pub unsafe fn SetWireBytes(this: *mut Self, wire_bytes: *mut UniqueArray<u8, *const u8>) {
        let mut shared_wire_bytes = make_shared_9e0b(wire_bytes);
        let _shared_wire_bytes = rt::guard(&raw mut shared_wire_bytes);
        atomic_store_UniqueArray_const_u8(
            &raw mut (*this).wire_bytes_,
            shared_ptr_UniqueArray_const_u8::__Cr_new_T_d58d3(shared_wire_bytes),
        );
        if !UniqueArray::<u8, *const u8>::empty(shared_wire_bytes.op_arrow()) {
            CompilationState::SetWireBytesStorage(
                (*this).compilation_state_.op_arrow(),
                shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_T_418_2498b::<
                    NativeModuleWireBytesStorage,
                >(&mut rt::scoped(make_shared_61bc(&raw mut shared_wire_bytes)).0),
            );
        }
    }

    /// Transfer owned code from {new_owned_code_} to {owned_code_}.
    pub unsafe fn TransferNewOwnedCodeLocked(this: *const Self) {
        // Sort the {new_owned_code_} vector reversed, such that the position of the
        // previously inserted element can be used as a hint for the next element. If
        // elements in {new_owned_code_} are adjacent, this will guarantee
        // constant-time insertion into the map.
        sort_9254(
            vector_unique_ptr_WasmCode::begin(&raw mut (*(this as *mut Self)).new_owned_code_),
            vector_unique_ptr_WasmCode::end(&raw mut (*(this as *mut Self)).new_owned_code_),
            NativeModule_TransferNewOwnedCodeLocked_Lambda { _empty: 0 },
        );
        let mut insertion_hint =
            map_usize_unique_ptr_WasmCode::end::<__tree_node_f73a>(&raw mut (*(this as *mut Self)).owned_code_);
        for code in rt::each(
            vector_unique_ptr_WasmCode::begin(&raw mut (*(this as *mut Self)).new_owned_code_).__i_,
            vector_unique_ptr_WasmCode::end(&raw mut (*(this as *mut Self)).new_owned_code_).__i_,
        ) {
            // Check plausibility of the insertion hint.
            insertion_hint = map_usize_unique_ptr_WasmCode::emplace_hint_usize_unique_ptr_WasmCode(
                &raw mut (*(this as *mut Self)).owned_code_,
                __map_const_iterator::<__tree_const_iterator_238d>::__Cr_new_T_d1179(insertion_hint),
                &mut WasmCode::instruction_start((*code).op_arrow()),
                code,
            );
        }
        vector_unique_ptr_WasmCode::__Cr_clear_b7d32(&raw mut (*(this as *mut Self)).new_owned_code_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModule_TransferNewOwnedCodeLocked_Lambda {
    pub _empty: u8,
}

impl NativeModule_TransferNewOwnedCodeLocked_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: unique_ptr_WasmCode, b: unique_ptr_WasmCode) -> bool {
        WasmCode::instruction_start(a.op_arrow()) > WasmCode::instruction_start(b.op_arrow())
    }
}

impl NativeModule {
    pub unsafe fn Lookup(this: *const Self, pc: usize) -> *mut WasmCode {
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        if !vector_unique_ptr_WasmCode::empty(&raw const (*(this as *mut Self)).new_owned_code_) {
            Self::TransferNewOwnedCodeLocked(this);
        }
        let mut iter = map_usize_unique_ptr_WasmCode::__Cr_upper_bound_usize_ref_f7695(
            &raw mut (*(this as *mut Self)).owned_code_,
            &raw const pc,
        );
        if __Cr_op_eq_T_T_414b9::<usize, unique_ptr_WasmCode, __tree_node_f73a>(
            iter,
            map_usize_unique_ptr_WasmCode::begin::<__tree_node_f73a>(&raw mut (*(this as *mut Self)).owned_code_),
        ) {
            return std::ptr::null_mut::<WasmCode>();
        }
        __map_iterator::<__tree_iterator_af71>::__Cr_op_dec_14cbf(&raw mut iter);
        let candidate =
            (*__map_iterator::<__tree_iterator_af71>::__Cr_op_arrow_const_f7497(&raw const iter)).second.get();
        if !WasmCode::contains(candidate, pc) {
            return std::ptr::null_mut::<WasmCode>();
        }
        // Code we lookup by address is expected to be live, so use `AddRef` instead
        // of `AddRefIfNotDying`.
        WasmCodeRefScope::AddRef(candidate);
        candidate
    }

    /// Finds the jump tables that should be used for given code region. This
    /// information is then passed to {GetNearCallTargetForFunction} and
    /// {GetNearRuntimeStubEntry} to avoid the overhead of looking this information
    /// up there. Return an empty struct if no suitable jump tables exist.
    pub unsafe fn FindJumpTablesForRegionLocked(
        this: *const Self,
        code_region: AddressRegion,
    ) -> NativeModule_JumpTablesRef {
        let jump_table_usable = NativeModule_FindJumpTablesForRegionLocked_Lambda { code_region };
        for code_space_data in rt::each(
            vector_CodeSpaceData::begin_const(&raw const (*this).code_space_data_).__i_,
            vector_CodeSpaceData::end_const(&raw const (*this).code_space_data_).__i_,
        ) {
            if (*code_space_data).far_jump_table.is_null() {
                continue;
            }
            // Only return these jump tables if they are reachable from the whole
            // {code_region}.
            if Self::kNeedsFarJumpsBetweenCodeSpaces
                && (!NativeModule_FindJumpTablesForRegionLocked_Lambda::call(
                    &raw const jump_table_usable,
                    (*code_space_data).far_jump_table,
                ) || (!(*code_space_data).jump_table.is_null()
                    && !NativeModule_FindJumpTablesForRegionLocked_Lambda::call(
                        &raw const jump_table_usable,
                        (*code_space_data).jump_table,
                    )))
            {
                continue;
            }
            return NativeModule_JumpTablesRef {
                jump_table_start: if !(*code_space_data).jump_table.is_null() {
                    WasmCode::instruction_start((*code_space_data).jump_table)
                } else {
                    kNullAddress
                },
                far_jump_table_start: WasmCode::instruction_start((*code_space_data).far_jump_table),
            };
        }
        NativeModule_JumpTablesRef { jump_table_start: kNullAddress, far_jump_table_start: kNullAddress }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModule_FindJumpTablesForRegionLocked_Lambda {
    pub code_region: AddressRegion,
}

impl NativeModule_FindJumpTablesForRegionLocked_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, jump_table: *const WasmCode) -> bool {
        // We only ever need to check for suitable jump tables if
        // {kNeedsFarJumpsBetweenCodeSpaces} is true.
        let table_start = WasmCode::instruction_start(jump_table);
        let table_end = table_start.wrapping_add(WasmCode::instructions(jump_table).size());
        // Compute the maximum distance from anywhere in the code region to anywhere
        // in the jump table, avoiding any underflow.
        let max_distance: usize = (if (*this).code_region.end() > table_start {
            (*this).code_region.end().wrapping_sub(table_start)
        } else {
            0usize
        })
        .max(if table_end > (*this).code_region.begin() {
            table_end.wrapping_sub((*this).code_region.begin())
        } else {
            0
        });
        // kDefaultMaxWasmCodeSpaceSizeMb is <= the maximum near call distance on
        // the current platform.
        // We can allow a max_distance that is equal to
        // kDefaultMaxWasmCodeSpaceSizeMb, because every call or jump will target an
        // address *within* the region, but never exactly the end of the region. So
        // all occuring offsets are actually smaller than max_distance.
        max_distance <= (kDefaultMaxWasmCodeSpaceSizeMb * MB as u32) as usize
    }
}

impl NativeModule {
    /// Get the call target in the jump table previously looked up via
    /// {FindJumpTablesForRegionLocked}.
    pub unsafe fn GetNearCallTargetForFunction(
        this: *const Self,
        func_index: u32,
        jump_tables: *const NativeModule_JumpTablesRef,
    ) -> usize {
        let slot_offset = JumpTableOffset(Self::module(this), func_index as i32) as u32;
        (*jump_tables).jump_table_start.wrapping_add(slot_offset as usize)
    }

    /// Get the slot offset in the far jump table that jumps to the given builtin.
    pub unsafe fn GetJumpTableEntryForBuiltin(
        this: *const Self,
        builtin: Builtin,
        jump_tables: *const NativeModule_JumpTablesRef,
    ) -> usize {
        let index = BuiltinLookup::JumptableIndexForBuiltin(builtin);
        let offset = JumpTableAssembler::FarJumpSlotIndexToOffset(index as u32);
        (*jump_tables).far_jump_table_start.wrapping_add(offset as usize)
    }

    /// Reverse lookup from a given call target (which must be a jump table slot)
    /// to a function index.
    pub unsafe fn GetFunctionIndexFromJumpTableSlot(this: *const Self, slot_address: usize) -> u32 {
        rt::local!(code_refs, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_refs);
        let _code_refs = rt::guard(code_refs);
        let code = Self::Lookup(this, slot_address);
        let slot_offset = slot_address.wrapping_sub(WasmCode::instruction_start(code)) as u32;
        let slot_idx = JumpTableAssembler::SlotOffsetToIndex(slot_offset);
        (*(*this).module_.op_arrow()).num_imported_functions.wrapping_add(slot_idx)
    }

    pub unsafe fn CreateIndirectCallTargetToFunctionIndexMap(
        ret: *mut flat_hash_map_WasmCodePointer_5673,
        this: *const Self,
    ) {
        *ret = flat_hash_map_WasmCodePointer_5673::absl_new_1afa1();
        let _lookup_map = rt::guard(ret);
        let mut func_index = Self::num_imported_functions(this);
        while func_index < Self::num_functions(this) {
            raw_hash_set_acbb::emplace_WasmCodePointer_u32_ref_0(
                &raw mut (*ret).base.base,
                &mut Self::GetCodePointerHandle(this, func_index as i32),
                &raw mut func_index,
            );
            func_index = func_index.wrapping_add(1);
        }
        core::mem::forget(_lookup_map);
    }

    /// Returns the builtin that corresponds to the given address (which
    /// must be a far jump table slot). Returns {kNoBuiltinId} on failure.
    pub unsafe fn GetBuiltinInJumptableSlot(this: *const Self, target: usize) -> Builtin {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        for code_space_data in rt::each(
            vector_CodeSpaceData::begin_const(&raw const (*this).code_space_data_).__i_,
            vector_CodeSpaceData::end_const(&raw const (*this).code_space_data_).__i_,
        ) {
            if !(*code_space_data).far_jump_table.is_null()
                && WasmCode::contains((*code_space_data).far_jump_table, target)
            {
                let offset = target.wrapping_sub(WasmCode::instruction_start((*code_space_data).far_jump_table)) as u32;
                let index = JumpTableAssembler::FarJumpSlotOffsetToIndex(offset);
                if index >= BuiltinLookup::BuiltinCount() as u32 {
                    continue;
                }
                if JumpTableAssembler::FarJumpSlotIndexToOffset(index) != offset {
                    continue;
                }
                return BuiltinLookup::BuiltinForJumptableIndex(index as i32);
            }
        }
        // Invalid address.
        builtin::NoBuiltinId
    }

    pub unsafe fn GetCodePointerHandle(this: *const Self, index: i32) -> WasmCodePointer {
        if index == kAnonymousFuncIndex || (index as u32) < (*(*this).module_.op_arrow()).num_imported_functions {
            // TODO(sroettger): do ImportWrappers need a code pointer handle?
            return kInvalidWasmCodePointer;
        }
        *(*this)
            .code_pointer_handles_
            .__Cr_op_index_usize_const_49957(declared_function_index((*this).module_.get(), index) as usize)
    }

    pub unsafe fn dtor(this: *mut Self) {
        if FlagValues::trace_wasm_native_heap.to_bool() {
            PrintF(c"Deleting native module: %p\n".as_ptr(), rt::va!(this));
        }
        // Ensure that {code_allocator_} is declared after {owned_code_} so that C++
        // destroys {code_allocator_} (and removes the memory ranges from
        // {WasmCodeManager::lookup_map_}) BEFORE {owned_code_} is destroyed.
        // Cancel all background compilation before resetting any field of the
        // NativeModule or freeing anything.
        CompilationState::CancelCompilation((*this).compilation_state_.op_arrow());
        if (*v8_flags.p()).print_wasm_offheap_memory_size.to_bool() {
            // Print the current memory consumption of both this Module *and* the whole
            // engine before freeing this module. In a benchmark with a single module
            // this will probably be the high watermark of memory usage for the whole
            // engine.
            Self::PrintCurrentMemoryConsumptionEstimate(this);
            WasmEngine::PrintCurrentMemoryConsumptionEstimate(GetWasmEngine());
        }
        WasmEngine::FreeNativeModule(GetWasmEngine(), this);
        // If experimental PGO support is enabled, serialize the PGO data now.
        if (*v8_flags.p()).wasm_pgo_to_file.to_bool() {
            DumpProfileToFile((*this).module_.get(), Self::wire_bytes(this), (*this).tiering_budgets_.get());
        }
        Self::FreeCodePointerTableHandles(this);
        unordered_set_shared_ptr_WasmWrapperHandle::__Cr_dtor_da333(&raw mut (*this).stack_entry_wrappers_);
        Mutex::dtor(&raw mut (*this).stack_wrapper_mutex_);
        DelayedCounterUpdates::dtor(&raw mut (*this).counter_updates_);
        shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::dtor(&raw mut (*this).coverage_data_);
        shared_ptr_FastApiData_array::dtor(&raw mut (*this).fast_api_data_);
        WasmCodeAllocator::dtor(&raw mut (*this).code_allocator_);
        unique_ptr_NamesProvider::__Cr_dtor_bf69e(&raw mut (*this).names_provider_);
        unique_ptr_WasmModuleSourceMap::__Cr_dtor_41e28(&raw mut (*this).source_map_);
        unique_ptr_DebugInfo::__Cr_dtor_bc3ef(&raw mut (*this).debug_info_);
        vector_CodeSpaceData::__Cr_dtor_6810b(&raw mut (*this).code_space_data_);
        unique_ptr_WasmCodePointer_array::__Cr_dtor_1d923(&raw mut (*this).code_pointer_handles_);
        unique_ptr_WasmCode_ptr_array::__Cr_dtor_1d923(&raw mut (*this).code_table_);
        vector_unique_ptr_WasmCode::__Cr_dtor_67d3a(&raw mut (*this).new_owned_code_);
        map_usize_unique_ptr_WasmCode::__Cr_dtor_42eaf(&raw mut (*this).owned_code_);
        RecursiveMutex::dtor(&raw mut (*this).allocation_mutex_);
        unique_ptr_atomic_u32_array::__Cr_dtor_1d923(&raw mut (*this).tiering_budgets_);
        unique_ptr_CompilationState::__Cr_dtor_b452a(&raw mut (*this).compilation_state_);
        shared_ptr_UniqueArray_const_u8::dtor(&raw mut (*this).wire_bytes_);
        shared_ptr::<WasmModule, *const WasmModule>::dtor(&raw mut (*this).module_);
        CompileTimeImports::dtor(&raw mut (*this).compile_imports_);
        OperationsBarrier_Token::dtor(&raw mut (*this).engine_scope_);
    }
}

pub unsafe fn GetPageAllocator() -> *mut PageAllocator { GetPlatformPageAllocator() }

impl WasmCodeManager {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).max_committed_code_space_ =
            (*v8_flags.p()).wasm_max_committed_code_mb.to_u32().wrapping_mul(MB as u32) as usize;
        (*this).total_committed_code_space_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).critical_committed_code_space_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(
                (*this).max_committed_code_space_ / 2,
            );
        Mutex::ctor(&raw mut (*this).native_modules_mutex_);
        map_usize_6abe::ctor(&raw mut (*this).lookup_map_);
        let this_1 = GetPlatformPageAllocator();
        (*this).next_code_space_hint_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(((**(this_1
                as *const *const PageAllocator_vtable))
                .GetRandomMmapAddr)(
                this_1
            ) as usize);
        // Check that --wasm-max-code-space-size-mb is not set bigger than the default
        // value. Otherwise we run into DCHECKs or other crashes later.
        if kDefaultMaxWasmCodeSpaceSizeMb < (*v8_flags.p()).wasm_max_code_space_size_mb.to_u32() {
            FatalNoSecurityImpact(
                c"kDefaultMaxWasmCodeSpaceSizeMb >= v8_flags.wasm_max_code_space_size_mb".as_ptr(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        // No more committed code space.
        map_usize_6abe::__Cr_dtor_d75ed(&raw mut (*this).lookup_map_);
        Mutex::dtor(&raw mut (*this).native_modules_mutex_);
    }

    pub unsafe fn Commit(this: *mut Self, region: AddressRegion) {
        // Reserve the size. Use CAS loop to avoid overflow on
        // {total_committed_code_space_}.
        let mut old_value = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).total_committed_code_space_.base.base,
            memory_order_seq_cst,
        );
        loop {
            if region.size() > (*this).max_committed_code_space_.wrapping_sub(old_value) {
                let oom_detail = base_FormattedString_i8_array_usize_i8_array_d0b39::base_op_shl_usize_ref_usize_ref_const_159_a47f6(&base_FormattedString_i8_array_usize_31eb7::base_op_shl_i8_array_ref_i8_array_ref_const_159_07d86(&base_FormattedString_i8_array_4aff1::base_op_shl_usize_usize_ref_const_159_1e15d(&base_FormattedString_04b8e::op_shl_i8_array_ref::<18>(&base_FormattedString_04b8e::new(), c"trying to commit ".as_ptr() as *const [i8; 18]), region.size()), c", already committed ".as_ptr() as *const [i8; 21]), old_value);
                V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"Exceeding maximum wasm committed code space".as_ptr(), &OOMDetails { is_heap_oom: false, detail: __Cr_array_b7f31::<i8, 78>::data(&mut base_FormattedString_i8_array_usize_i8_array_usize_7d710::base_PrintToArray_const_28f4f(&raw const oom_detail)) });
            }
            if __atomic_base_usize_0::compare_exchange_weak(
                &raw mut (*this).total_committed_code_space_.base.base,
                &raw mut old_value,
                old_value.wrapping_add(region.size()),
                memory_order_seq_cst,
            ) {
                break;
            }
        }
        if FlagValues::trace_wasm_native_heap.to_bool() {
            PrintF(c"Setting rwx permissions for 0x%lx:0x%lx\n".as_ptr(), rt::va!(region.begin(), region.end()));
        }
        let this_2 = GetPageAllocator();
        let success: bool = ((**(this_2 as *const *const PageAllocator_vtable)).RecommitPages)(
            this_2,
            region.begin() as *mut rt::c_void,
            region.size(),
            PageAllocator::kReadWriteExecute,
        );
        if !success {
            let oom_detail = base_FormattedString_i8_array_b9625::base_op_shl_usize_usize_ref_const_159_93ffd(
                &base_FormattedString_04b8e::op_shl_i8_array_ref::<14>(
                    &base_FormattedString_04b8e::new(),
                    c"region size: ".as_ptr() as *const [i8; 14],
                ),
                region.size(),
            );
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Commit wasm code space".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: __Cr_array_b7f31::<i8, 34>::data(
                        &mut base_FormattedString_i8_array_usize_08842::base_PrintToArray_const_454e9(
                            &raw const oom_detail,
                        ),
                    ),
                },
            );
        }
    }

    pub unsafe fn Decommit(this: *mut Self, region: AddressRegion) {
        let allocator = GetPageAllocator();
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).total_committed_code_space_.base,
            region.size(),
            memory_order_seq_cst,
        );
        if FlagValues::trace_wasm_native_heap.to_bool() {
            PrintF(c"Decommitting system pages 0x%lx:0x%lx\n".as_ptr(), rt::va!(region.begin(), region.end()));
        }
        if !((**(allocator as *const *const PageAllocator_vtable)).DecommitPages)(
            allocator,
            region.begin() as *mut rt::c_void,
            region.size(),
        ) {
            // Decommit can fail in near-OOM situations.
            let oom_detail = base_FormattedString_i8_array_b9625::base_op_shl_usize_usize_ref_const_159_93ffd(
                &base_FormattedString_04b8e::op_shl_i8_array_ref::<14>(
                    &base_FormattedString_04b8e::new(),
                    c"region size: ".as_ptr() as *const [i8; 14],
                ),
                region.size(),
            );
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Decommit Wasm code space".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: __Cr_array_b7f31::<i8, 34>::data(
                        &mut base_FormattedString_i8_array_usize_08842::base_PrintToArray_const_454e9(
                            &raw const oom_detail,
                        ),
                    ),
                },
            );
        }
    }

    pub unsafe fn AssignRange(this: *mut Self, region: AddressRegion, native_module: *mut NativeModule) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).native_modules_mutex_));
        map_usize_6abe::insert_338d(
            &raw mut (*this).lookup_map_,
            &mut __Cr_make_pair_T_T_525_9be21::<usize, pair<usize, *mut NativeModule>>(
                region.begin(),
                __Cr_make_pair_T_T_525_9be21::<usize, *mut NativeModule>(region.end(), native_module),
            ),
        );
    }

    pub unsafe fn TryAllocate(ret: *mut VirtualMemory, this: *mut Self, mut size: usize) {
        let page_allocator = GetPageAllocator();
        let allocate_page_size: usize =
            ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator);
        size = RoundUp_usize(size, allocate_page_size as isize);
        let hint = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).next_code_space_hint_.base,
            size,
            memory_order_relaxed,
        );
        // When we start exposing Wasm in jitless mode, then the jitless flag
        // will have to determine whether we set kMapAsJittable or not.
        rt::local!(mem, VirtualMemory);
        VirtualMemory::ctor_PageAllocator_ptr(
            mem,
            page_allocator,
            size,
            PageAllocator_AllocationHint::new().WithAddress(hint as *mut rt::c_void),
            allocate_page_size,
            PageAllocator::kNoAccessWillJitLater,
        );
        let _mem = rt::guard(mem);
        if !VirtualMemory::IsReserved(mem) {
            // Try resetting {next_code_space_hint_}, which might fail if another thread
            // bumped it in the meantime.
            let mut bumped_hint = hint.wrapping_add(size);
            __atomic_base_usize_0::compare_exchange_weak(
                &raw mut (*this).next_code_space_hint_.base.base,
                &raw mut bumped_hint,
                hint,
                memory_order_relaxed,
            );
            VirtualMemory::ctor(ret);
            return;
        }
        if FlagValues::trace_wasm_native_heap.to_bool() {
            PrintF(
                c"VMem alloc: 0x%lx:0x%lx (%zu)\n".as_ptr(),
                rt::va!(VirtualMemory::address(mem), VirtualMemory::end(mem), VirtualMemory::size(mem)),
            );
        }
        if VirtualMemory::address(mem) != hint {
            // If the hint was ignored, just store the end of the new vmem area
            // unconditionally, potentially racing with other concurrent allocations (it
            // does not really matter which end pointer we keep in that case).
            __atomic_base_usize_0::store(
                &raw mut (*this).next_code_space_hint_.base.base,
                VirtualMemory::end(mem),
                memory_order_relaxed,
            );
        }
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        let success: bool = if Self::MemoryProtectionKeysEnabled() {
            if ThreadIsolation::Enabled() {
                ThreadIsolation::MakeExecutable(VirtualMemory::address(mem), VirtualMemory::size(mem))
            } else {
                MemoryProtectionKey::SetPermissionsAndKey(
                    *VirtualMemory::region(mem),
                    page_permissions::kReadWriteExecute,
                    RwxMemoryWriteScope::memory_protection_key(),
                )
            }
        } else {
            SetPermissions(
                GetPageAllocator(),
                VirtualMemory::address(mem),
                VirtualMemory::size(mem),
                PageAllocator::kReadWriteExecute,
            )
        };
        if !success {
            let oom_detail = base_FormattedString_i8_array_b9625::base_op_shl_usize_usize_ref_const_159_93ffd(
                &base_FormattedString_04b8e::op_shl_i8_array_ref::<14>(
                    &base_FormattedString_04b8e::new(),
                    c"region size: ".as_ptr() as *const [i8; 14],
                ),
                VirtualMemory::size(mem),
            );
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Make wasm code space executable".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: __Cr_array_b7f31::<i8, 34>::data(
                        &mut base_FormattedString_i8_array_usize_08842::base_PrintToArray_const_454e9(
                            &raw const oom_detail,
                        ),
                    ),
                },
            );
        }
        ((**(page_allocator as *const *const PageAllocator_vtable)).DiscardSystemPages)(
            page_allocator,
            VirtualMemory::address(mem) as *mut rt::c_void,
            VirtualMemory::size(mem),
        );
        ThreadIsolation::RegisterJitPage(VirtualMemory::address(mem), VirtualMemory::size(mem));
        VirtualMemory::ctor_VirtualMemory_ref(ret, mem);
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
// {kNeedsFarJumpsBetweenCodeSpaces} is {true}). Over-reservation is less
// critical in a 64-bit address space, but separate code spaces cause overhead.
// On 32-bit systems (where {kNeedsFarJumpsBetweenCodeSpaces} is {false}), the
// opposite is true: Multiple code spaces are cheaper, and address space is
// scarce, hence choose numbers slightly too small.
//
// Numbers can be determined by running benchmarks with
// --trace-wasm-compilation-times, and piping the output through
// tools/wasm/code-size-factors.py.

pub const kTurbofanFunctionOverhead: usize = 24;

pub const kTurbofanCodeSizeMultiplier: usize = 3;

pub const kLiftoffFunctionOverhead: usize = 56;

pub const kLiftoffCodeSizeMultiplier: usize = 4;

impl WasmCodeManager {
    /// Estimate the needed code space for a Liftoff function based on the size of
    /// the function body (wasm byte code).
    pub unsafe fn EstimateLiftoffCodeSize(body_size: i32) -> usize {
        (kLiftoffFunctionOverhead + (kCodeAlignment / 2) as usize)
            .wrapping_add((body_size as usize).wrapping_mul(kLiftoffCodeSizeMultiplier))
    }

    /// Estimate the needed code space from a completely decoded module.
    pub unsafe fn EstimateNativeModuleCodeSize(module: *const WasmModule) -> usize {
        let mut code_section_length: i32 = 0;
        if (*module).num_declared_functions > 0 {
            let first_fn = vector_WasmFunction::op_index_const(
                &raw const (*module).functions,
                (*module).num_imported_functions as usize,
            );
            let last_fn = vector_WasmFunction::back_const(&raw const (*module).functions);
            code_section_length = (*last_fn).code.end_offset().wrapping_sub((*first_fn).code.offset()) as i32;
        }
        Self::EstimateNativeModuleCodeSize_i32((*module).num_declared_functions as i32, code_section_length as usize)
    }

    /// Estimate the needed code space from the number of functions and total code
    /// section length.
    pub unsafe fn EstimateNativeModuleCodeSize_i32(num_functions: i32, code_section_length: usize) -> usize {
        // It can happen that even without any functions we still have a code section
        // of size 1, defining 0 function bodies. Still report 0 overall in this case.
        if num_functions == 0 {
            return 0;
        }
        // The size for the jump table and far jump table is added later, per code
        // space (see {OverheadPerCodeSpace}). We still need to add the overhead for
        // the lazy compile table once, though. There are configurations where we do
        // not need it (no dynamic tiering and no lazy compilation), but we ignore
        // this here as most of the time we will need it.
        let lazy_compile_table_size = JumpTableAssembler::SizeForNumberOfLazyFunctions(num_functions as u32) as usize;
        let overhead_per_function_turbofan = kTurbofanFunctionOverhead + (kCodeAlignment / 2) as usize;
        let mut size_of_turbofan = overhead_per_function_turbofan
            .wrapping_mul(num_functions as usize)
            .wrapping_add(kTurbofanCodeSizeMultiplier.wrapping_mul(code_section_length));
        let overhead_per_function_liftoff = kLiftoffFunctionOverhead + (kCodeAlignment / 2) as usize;
        let mut size_of_liftoff: usize = if (*v8_flags.p()).liftoff.to_bool() {
            overhead_per_function_liftoff
                .wrapping_mul(num_functions as usize)
                .wrapping_add(kLiftoffCodeSizeMultiplier.wrapping_mul(code_section_length))
        } else {
            0
        };
        // Expect that typically not more than half of the functions are actually
        // compiled.
        if (*v8_flags.p()).wasm_lazy_compilation.to_bool() {
            size_of_liftoff = size_of_liftoff / 2;
        }
        // With dynamic tiering we don't expect to compile more than 25% with
        // TurboFan. If there is no liftoff though then all code will get generated
        // by TurboFan.
        if (*v8_flags.p()).liftoff.to_bool() && (*v8_flags.p()).wasm_dynamic_tiering.to_bool() {
            size_of_turbofan = size_of_turbofan / 4;
        }
        lazy_compile_table_size.wrapping_add(size_of_liftoff).wrapping_add(size_of_turbofan)
    }

    /// Estimate the size of metadata needed for the NativeModule, excluding
    /// generated code. This data is stored on the C++ heap.
    pub unsafe fn EstimateNativeModuleMetaDataSize(module: *const WasmModule) -> usize {
        let wasm_module_estimate = WasmModule::EstimateStoredSize(module);
        let num_wasm_functions = (*module).num_declared_functions;
        // TODO(wasm): Include wire bytes size.
        // NativeModule struct
        // code table size
        let native_module_estimate: usize = size_of::<NativeModule>()
            .wrapping_add(size_of::<*mut WasmCode>().wrapping_mul(num_wasm_functions as usize))
            .wrapping_add(size_of::<WasmCode>().wrapping_mul(num_wasm_functions as usize)); // code object size
        let jump_table_size = RoundUp_64_u32(JumpTableAssembler::SizeForNumberOfSlots(num_wasm_functions)) as usize;
        let far_jump_table_size = RoundUp_64_u32(JumpTableAssembler::SizeForNumberOfFarJumpSlots(
            BuiltinLookup::BuiltinCount(),
            NumWasmFunctionsInFarJumpTable(num_wasm_functions),
        )) as usize;
        wasm_module_estimate
            .wrapping_add(native_module_estimate)
            .wrapping_add(jump_table_size)
            .wrapping_add(far_jump_table_size)
    }

    /// Returns true if there is hardware support for PKU. Use
    /// {MemoryProtectionKeysEnabled} to also check if PKU usage is enabled via
    /// flags.
    pub unsafe fn HasMemoryProtectionKeySupport() -> bool { RwxMemoryWriteScope::IsSupported() }

    /// Returns true if PKU should be used.
    pub unsafe fn MemoryProtectionKeysEnabled() -> bool { Self::HasMemoryProtectionKeySupport() }

    /// Returns {true} if the memory protection key is write-enabled for the
    /// current thread.
    /// Can only be called if {HasMemoryProtectionKeySupport()} is {true}.
    pub unsafe fn MemoryProtectionKeyWritable() -> bool { RwxMemoryWriteScope::IsPKUWritable() }
}

/// Get a pointer to the current isolate, to be used for running a GC.
/// TODO(clemensb): Introduce wasm-engine-wide GCs.
pub unsafe fn GetCurrentIsolateForGc() -> *mut Isolate {
    // If we have entered an isolate, run GC in that isolate.
    let isolate = Isolate::TryGetCurrent();
    if !isolate.is_null() {
        // Note: instead of failing, this CHECK could also crash if `isolate` was
        // deallocated in the meantime (and hence is *not* the current isolate).
        let _cmp = CmpEQImpl_ThreadId_ref_ThreadId_ref(Isolate::thread_id(isolate), ThreadId::Current());
        rt::check!(_cmp, V8_Fatal, c"isolate->thread_id() == base::ThreadId::Current()");
        return isolate;
    }
    std::ptr::null_mut::<Isolate>()
}

impl WasmCodeManager {
    pub unsafe fn NewNativeModule(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        code_size_estimate: usize,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        let _module = rt::guard(&raw mut module);
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).total_committed_code_space_.base.base,
            memory_order_seq_cst,
        ) > __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).critical_committed_code_space_.base.base,
            memory_order_seq_cst,
        ) {
            // Flush Liftoff code and record the flushed code size.
            if (*v8_flags.p()).flush_liftoff_code.to_bool() {
                WasmEngine::FlushLiftoffCode(GetWasmEngine());
            }
            let isolate = GetCurrentIsolateForGc();
            if !isolate.is_null() {
                Heap::MemoryPressureNotification(Isolate::heap(isolate), memory_pressure_level::kCritical, true);
            }
            let committed = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).total_committed_code_space_.base.base,
                memory_order_seq_cst,
            );
            __atomic_base_usize_0::store(
                &raw mut (*this).critical_committed_code_space_.base.base,
                committed.wrapping_add((*this).max_committed_code_space_.wrapping_sub(committed) / 2),
                memory_order_seq_cst,
            );
        }
        // On 32-bit platforms where no far jumps are needed between code spaces, use
        // a reduced code size estimate. This saves some precious address space at the
        // cost of needing more code spaces, but those are cheaper if they do not
        // result in more far jumps.
        // For now it is the case that far jumps are only needed on 64-bit platforms,
        // so those two conditions can be interchanged. Think about which logic to use
        // once those diverge.
        let mut code_vmem_size =
            ReservationSizeForWasmCode(code_size_estimate, (*module.op_arrow()).num_declared_functions as i32, 0);
        // The '--wasm-max-initial-code-space-reservation' testing flag can be used to
        // reduce the maximum size of the initial code space reservation (in MB).
        if (*v8_flags.p()).wasm_max_initial_code_space_reservation.to_i32() > 0
            && (*v8_flags.p()).wasm_max_initial_code_space_reservation.to_i32() as usize <= code_vmem_size / MB as usize
        {
            let flag_max_bytes =
                ((*v8_flags.p()).wasm_max_initial_code_space_reservation.to_i32() as usize).wrapping_mul(MB as usize);
            let min_bytes: usize =
                2usize.wrapping_mul(OverheadPerCodeSpace((*module.op_arrow()).num_declared_functions));
            code_vmem_size = flag_max_bytes.max(min_bytes);
        }
        rt::local!(code_space, VirtualMemory);
        VirtualMemory::ctor(code_space);
        let _code_space = rt::guard(code_space);
        let mut code_space_region = AddressRegion::new();
        if code_vmem_size != 0 {
            {
                rt::temp!(t_1, VirtualMemory);
                Self::TryAllocate(t_1.p(), this, code_vmem_size);
                VirtualMemory::op_assign(code_space, t_1.live());
            }
            if !VirtualMemory::IsReserved(code_space) && !GetCurrentIsolateForGc().is_null() {
                let isolate_for_gc = GetCurrentIsolateForGc();
                HeapAllocator::RetryCustomAllocate(
                    Heap::allocator(Isolate::heap(isolate_for_gc)),
                    FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_af4e1(
                        &WasmCodeManager_NewNativeModule_Lambda {
                            code_space,
                            this_: this,
                            code_vmem_size: &raw mut code_vmem_size,
                        },
                    ),
                    allocation_type::kOld,
                    garbage_collection_reason::kAllocationFailure,
                );
            }
            if !VirtualMemory::IsReserved(code_space) {
                let oom_detail =
                    base_FormattedString_i8_array_usize_b795f::base_op_shl_i8_array_ref_i8_array_ref_const_159_76430(
                        &base_FormattedString_i8_array_924cd::base_op_shl_usize_ref_usize_ref_const_159_19dc0(
                            &base_FormattedString_04b8e::op_shl_i8_array_ref::<47>(
                                &base_FormattedString_04b8e::new(),
                                c"NewNativeModule cannot allocate code space of ".as_ptr() as *const [i8; 47],
                            ),
                            code_vmem_size,
                        ),
                        c" bytes".as_ptr() as *const [i8; 7],
                    );
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Allocate initial wasm code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: __Cr_array_b7f31::<i8, 73>::data(
                            &mut base_FormattedString_i8_array_usize_i8_array_ee7e3::base_PrintToArray_const_0c35f(
                                &raw const oom_detail,
                            ),
                        ),
                    },
                );
            }
            code_space_region = *VirtualMemory::region(code_space);
        }
        let mut ret_ = shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b();
        let _ret = rt::guard(&raw mut ret_);
        {
            rt::temp!(t_3, CompileTimeImports);
            rt::temp!(t_4, VirtualMemory);
            let p_2 = rt::operator_new(size_of::<NativeModule>()) as *mut NativeModule;
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_3.p(), compile_imports);
            NativeModule::ctor(
                p_2,
                enabled_features,
                detected_features,
                t_3.live(),
                {
                    VirtualMemory::ctor_VirtualMemory_ref(t_4.p(), code_space);
                    t_4.live()
                },
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module),
                &raw mut ret_,
            );
        }
        // The constructor initialized the shared_ptr.
        if FlagValues::trace_wasm_native_heap.to_bool() {
            PrintF(
                c"New NativeModule %p: Mem: 0x%lx,+%zu\n".as_ptr(),
                rt::va!(ret_.get(), code_space_region.begin(), code_space_region.size()),
            );
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).native_modules_mutex_));
        map_usize_6abe::insert_338d(
            &raw mut (*this).lookup_map_,
            &mut __Cr_make_pair_T_T_525_9be21::<usize, pair<usize, *mut NativeModule>>(
                code_space_region.begin(),
                __Cr_make_pair_T_T_525_9be21::<usize, *mut NativeModule>(code_space_region.end(), ret_.get()),
            ),
        );
        core::mem::forget(_ret);
        ret_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeManager_NewNativeModule_Lambda {
    pub code_space: *mut VirtualMemory,
    pub this_: *mut WasmCodeManager,
    pub code_vmem_size: *mut usize,
}

impl WasmCodeManager_NewNativeModule_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::op_assign((*this).code_space, {
                WasmCodeManager::TryAllocate(t_1.p(), (*this).this_, *(*this).code_vmem_size);
                t_1.live()
            });
        }
        VirtualMemory::IsReserved((*this).code_space)
    }
}

impl NativeModule {
    /// Sample the current code size of this modules to the given counters.
    pub unsafe fn SampleCodeSize(this: *const Self, counters: *mut Counters) {
        let code_size = WasmCodeAllocator::committed_code_space(&raw const (*this).code_allocator_);
        let code_size_mb = (code_size / MB as usize) as i32;
        Histogram::AddSample(Counters::wasm_module_code_size_mb(counters), code_size_mb);
        let code_size_kb = (code_size / KB as usize) as i32;
        Histogram::AddSample(Counters::wasm_module_code_size_kb(counters), code_size_kb);
        // Record the size of metadata.
        let metadata_histogram = Counters::wasm_module_metadata_size_kb(counters);
        if Histogram::Enabled(metadata_histogram) {
            // TODO(349610478): EstimateCurrentMemoryConsumption() acquires a large
            // amount of locks per NativeModule. This estimation is run on every
            // mark-compact GC. Reconsider whether this should be run less frequently.
            // (Probably incomplete) list of locks acquired:
            // - TypeFeedbackStorage::mutex
            // - LazilyGeneratedNames::mutex_
            // - CompilationStateImpl::mutex_
            // - CompilationUnitQueues::queues_mutex_
            //   - per queue: QueueImpl::mutex
            // - BigUnitsQueue::mutex
            // - WasmImportWrapperCache::mutex_
            // - NativeModule::allocation_mutex_
            // - LazilyGeneratedNames::mutex_
            // - DebugInfoImpl::debug_side_tables_mutex_
            // - DebugInfoImpl::mutex_
            let metadata_size_kb = (Self::EstimateCurrentMemoryConsumption(this) / KB as usize) as i32;
            Histogram::AddSample(metadata_histogram, metadata_size_kb);
        }
        // If this is a wasm module of >= 2MB, also sample the freed code size,
        // absolute and relative. Small modules are unlikely to trigger GC anyway.
        let generated_size = WasmCodeAllocator::generated_code_size(&raw const (*this).code_allocator_);
        if generated_size >= (2 * MB) as usize {
            let freed_size = WasmCodeAllocator::freed_code_size(&raw const (*this).code_allocator_);
            let freed_percent = rt::div(100usize.wrapping_mul(freed_size), generated_size) as i32;
            Histogram::AddSample(Counters::wasm_module_freed_code_size_percent(counters), freed_percent);
        }
    }

    pub unsafe fn AddCompiledCode(this: *mut Self, result: *mut WasmCompilationResult) -> UnpublishedWasmCode {
        rt::local!(code, vector_UnpublishedWasmCode);
        Self::AddCompiledCode_Vector_WasmCompilationResult(
            code,
            this,
            base_Vector_02473::<WasmCompilationResult>::new_T_usize(result, 1),
        );
        let _code = rt::guard(code);
        UnpublishedWasmCode::new(vector_UnpublishedWasmCode::op_index(code, 0))
    }

    pub unsafe fn AddCompiledCode_Vector_WasmCompilationResult(
        ret: *mut vector_UnpublishedWasmCode,
        this: *mut Self,
        mut results: base_Vector_02473<WasmCompilationResult>,
    ) {
        *ret = vector_UnpublishedWasmCode::new();
        let _generated_code = rt::guard(ret);
        vector_UnpublishedWasmCode::__Cr_reserve_usize_790d2(ret, results.size());
        // First, allocate code space for all the results.
        // Never add more than half of a code space at once. This leaves some space
        // for jump tables and other overhead. We could use {OverheadPerCodeSpace},
        // but that's only an approximation, so we are conservative here and never use
        // more than half a code space.
        let max_code_batch_size =
            ((*v8_flags.p()).wasm_max_code_space_size_mb.to_u32().wrapping_mul(MB as u32) / 2) as usize;
        let mut total_code_space: usize = 0;
        for result in rt::each(results.begin(), results.end()) {
            let new_code_space = RoundUp::<{ -64 }, 64>((*result).code_desc.instr_size) as usize;
            if total_code_space.wrapping_add(new_code_space) > max_code_batch_size {
                // Split off the first part of the {results} vector and process it
                // separately. This method then continues with the rest.
                let split_point = rt::ptr_diff(result, results.begin()) as usize;
                if split_point == 0 {
                    // Fuzzers sometimes hit this by reducing --wasm-max-code-sapce-size-mb
                    // to an unreasonably small value. Make this an OOM to avoid getting a
                    // CHECK failure in this case.
                    if (*v8_flags.p()).wasm_max_code_space_size_mb.to_u32() < kDefaultMaxWasmCodeSpaceSizeMb / 10 {
                        let oom_detail = base_FormattedString_i8_array_2d03c::op_shl_u32(
                            &base_FormattedString_04b8e::op_shl_i8_array_ref::<28>(
                                &base_FormattedString_04b8e::new(),
                                c"--wasm-max-code-space-size=".as_ptr() as *const [i8; 28],
                            ),
                            (*v8_flags.p()).wasm_max_code_space_size_mb.value(),
                        );
                        V8::FatalProcessOutOfMemory(
                            std::ptr::null_mut::<Isolate>(),
                            c"A single code object needs more than half of the codespace size".as_ptr(),
                            &OOMDetails {
                                is_heap_oom: false,
                                detail: __Cr_array_b7f31::<i8, 38>::data(
                                    &mut FormattedString_i8_array_u32::base_PrintToArray_const_1a523(
                                        &raw const oom_detail,
                                    ),
                                ),
                            },
                        );
                    } else {
                        // Otherwise make this a CHECK failure so we see if this is happening
                        // in the wild or in tests.
                        rt::fatal!(V8_Fatal, c"A single code object needs more than half of the code space size");
                    }
                }
                rt::local!(first_results, vector_UnpublishedWasmCode);
                Self::AddCompiledCode_Vector_WasmCompilationResult(
                    first_results,
                    this,
                    results.SubVector(0, split_point),
                );
                let _first_results = rt::guard(first_results);
                vector_UnpublishedWasmCode::insert_5f3b(
                    ret,
                    __wrap_iter::<*const UnpublishedWasmCode>::new_T_56(vector_UnpublishedWasmCode::end(ret)),
                    make_move_iterator::<UnpublishedWasmCode>(vector_UnpublishedWasmCode::begin(first_results)),
                    make_move_iterator::<UnpublishedWasmCode>(vector_UnpublishedWasmCode::end(first_results)),
                );
                // Continue processing the rest of the vector. This change to the
                // {results} vector does not invalidate iterators (which are just
                // pointers). In particular, the end pointer stays the same.
                base_Vector_02473::<WasmCompilationResult>::op_add_assign(&raw mut results, split_point);
                total_code_space = 0;
            }
            total_code_space = total_code_space.wrapping_add(new_code_space);
        }
        let mut code_space: base_Vector_02473<u8>;
        let jump_tables: NativeModule_JumpTablesRef;
        {
            let _guard =
                rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
            code_space = WasmCodeAllocator::AllocateForCode(&raw mut (*this).code_allocator_, this, total_code_space);
            // Lookup the jump tables to use once, then use for all code objects.
            jump_tables = Self::FindJumpTablesForRegionLocked(this, AddressRegionOf_Vector_u8_ref(code_space));
        }
        // If we happen to have a {total_code_space} which is bigger than
        // {kMaxCodeSpaceSize}, we would not find valid jump tables for the whole
        // region. If this ever happens, we need to handle this case (by splitting the
        // {results} vector in smaller chunks).
        rt::check!(jump_tables.is_valid(), V8_Fatal, c"jump_tables.is_valid()");
        let mut sizes = vector_ElementOfImplCorpusType::new();
        let _sizes = rt::guard(&raw mut sizes);
        for result in rt::each(results.begin(), results.end()) {
            vector_ElementOfImplCorpusType::emplace_back_i32(
                &raw mut sizes,
                RoundUp::<{ -64 }, 64>((*result).code_desc.instr_size),
            );
        }
        ThreadIsolation::RegisterJitAllocations(
            code_space.begin() as usize,
            &raw const sizes,
            thread_isolation_jit_allocation_type::kWasmCode,
        );
        // Now copy the generated code into the code space and relocate it.
        for result in rt::each(results.begin(), results.end()) {
            let code_size = RoundUp::<{ -64 }, 64>((*result).code_desc.instr_size) as usize;
            let this_code_space = code_space.SubVector(0, code_size);
            base_Vector_02473::<u8>::op_add_assign(&raw mut code_space, code_size);
            vector_UnpublishedWasmCode::emplace_back_ef5a(
                ret,
                &mut rt::scoped(Self::AddCodeWithCodeSpace(
                    this,
                    (*result).func_index,
                    &raw const (*result).code_desc,
                    (*result).frame_slot_count as i32,
                    (*result).ool_spill_count as i32,
                    (*result).tagged_parameter_slots,
                    base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                        &raw const (*result).trapping_instructions_data,
                    )),
                    base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                        &raw const (*result).source_positions,
                    )),
                    base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                        &raw const (*result).inlining_positions,
                    )),
                    base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                        &raw const (*result).deopt_data,
                    )),
                    GetCodeKind(result),
                    (*result).result_tier,
                    (*result).for_debugging,
                    base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                        &raw const (*result).effect_handlers,
                    )),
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
    pub unsafe fn SetDebugState(this: *mut Self, new_debug_state: DebugState) {
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        (*this).debug_state_ = new_debug_state;
    }
}

pub unsafe fn ShouldRemoveCode(code: *mut WasmCode, filter: NativeModule_RemoveFilter) -> bool {
    if filter == native_module_remove_filter::kRemoveDebugCode && WasmCode::for_debugging(code) == 0 {
        return false;
    }
    if filter == native_module_remove_filter::kRemoveNonDebugCode && WasmCode::for_debugging(code) != 0 {
        return false;
    }
    if filter == native_module_remove_filter::kRemoveLiftoffCode && !WasmCode::is_liftoff(code) {
        return false;
    }
    if filter == native_module_remove_filter::kRemoveTurbofanCode && !WasmCode::is_turbofan(code) {
        return false;
    }
    true
}

impl NativeModule {
    /// Remove all compiled code based on the `filter` from the {NativeModule} and
    /// replace it with {CompileLazy} builtins.
    pub unsafe fn RemoveCompiledCode(this: *mut Self, filter: NativeModule_RemoveFilter) {
        let num_imports = (*(*this).module_.op_arrow()).num_imported_functions;
        let num_functions = (*(*this).module_.op_arrow()).num_declared_functions;
        {
            let _guard =
                rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
            for i in 0..num_functions {
                let code = *(*this).code_table_.__Cr_op_index_usize_const_49957(i as usize);
                if !code.is_null() && ShouldRemoveCode(code, filter) {
                    *(*this).code_table_.__Cr_op_index_usize_const_49957(i as usize) = std::ptr::null_mut::<WasmCode>();
                    // Add the code to the {WasmCodeRefScope}, so the ref count cannot drop
                    // to zero here. It might in the {WasmCodeRefScope} destructor, though.
                    WasmCodeRefScope::AddRef(code);
                    WasmCode::DecRefOnLiveCode(code);
                    let func_index = i.wrapping_add(num_imports);
                    Self::UseLazyStubLocked(this, func_index);
                }
            }
            // To avoid lock order inversion, release the {allocation_mutex_} before
            // acquiring the {type_feedback.mutex} inside {AllowAnother...} below.
        }
        // When resuming optimized execution after a debugging session ends, or when
        // discarding optimized code that made outdated assumptions, allow another
        // tier-up task to get scheduled.
        if filter == native_module_remove_filter::kRemoveDebugCode
            || filter == native_module_remove_filter::kRemoveTurbofanCode
        {
            CompilationState::AllowAnotherTopTierJobForAllFunctions((*this).compilation_state_.op_arrow());
        }
    }

    /// Returns the code size of all Liftoff compiled functions.
    pub unsafe fn SumLiftoffCodeSizeForTesting(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        let num_functions = (*(*this).module_.op_arrow()).num_declared_functions;
        let mut codesize_liftoff: usize = 0;
        for i in 0..num_functions {
            let code = *(*this).code_table_.__Cr_op_index_usize_const_49957(i as usize);
            if !code.is_null() && WasmCode::is_liftoff(code) {
                codesize_liftoff = codesize_liftoff.wrapping_add(WasmCode::instructions_size(code));
            }
        }
        codesize_liftoff
    }

    /// Free a set of functions of this module. Uncommits whole pages if possible.
    /// The given vector must be ordered by the instruction start address, and all
    /// {WasmCode} objects must not be used any more.
    /// Should only be called via {WasmEngine::FreeDeadCode}, so the engine can do
    /// its accounting.
    pub unsafe fn FreeCode(this: *mut Self, codes: base_Vector_d161b<*mut WasmCode>) {
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        // Free the code space.
        WasmCodeAllocator::FreeCode(&raw mut (*this).code_allocator_, codes);
        if !vector_unique_ptr_WasmCode::empty(&raw const (*this).new_owned_code_) {
            Self::TransferNewOwnedCodeLocked(this);
        }
        let debug_info = (*this).debug_info_.get();
        // Free the {WasmCode} objects. This will also unregister trap handler data.
        for code in rt::values(codes.begin(), codes.end()) {
            map_usize_unique_ptr_WasmCode::__Cr_erase_usize_ref_35e5b(
                &raw mut (*this).owned_code_,
                &WasmCode::instruction_start(code),
            );
        }
        // Remove debug side tables for all removed code objects, after releasing our
        // lock. This is to avoid lock order inversion.
        if !debug_info.is_null() {
            DebugInfo::RemoveDebugSideTables(debug_info, codes);
        }
    }

    /// Retrieve the number of separately reserved code spaces for this module.
    pub unsafe fn GetNumberOfCodeSpacesForTesting(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        WasmCodeAllocator::GetNumCodeSpaces(&raw const (*this).code_allocator_)
    }

    /// Check whether there is DebugInfo for this NativeModule.
    pub unsafe fn HasDebugInfo(this: *const Self) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        !op_eq::<DebugInfo, __Cr_default_delete_b7b17<DebugInfo>>(
            (*this).debug_info_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    /// Get or create the debug info for this NativeModule.
    pub unsafe fn GetDebugInfo(this: *mut Self) -> *mut DebugInfo {
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        if !(*this).debug_info_.to_bool() {
            unique_ptr_DebugInfo::op_assign_unique_ptr_DebugInfo_ref(
                &raw mut (*this).debug_info_,
                &mut rt::scoped(make_unique_DebugInfo_0(this)).0,
            );
        }
        (*this).debug_info_.get()
    }

    /// Get or create the NamesProvider. Requires {HasWireBytes()}.
    pub unsafe fn GetNamesProvider(this: *mut Self) -> *mut NamesProvider {
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
        if !(*this).names_provider_.to_bool() {
            unique_ptr_NamesProvider::op_assign_unique_ptr_NamesProvider_ref(
                &raw mut (*this).names_provider_,
                &mut rt::scoped(make_unique_NamesProvider_0((*this).module_.get(), Self::wire_bytes(this))).0,
            );
        }
        (*this).names_provider_.get()
    }

    /// Returns an approximation of current off-heap memory used by this module.
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        let mut wire_bytes = atomic_load_UniqueArray_const_u8(&raw const (*this).wire_bytes_);
        let _wire_bytes = rt::guard(&raw mut wire_bytes);
        let wire_bytes_size: usize = if wire_bytes.__Cr_to_bool_const_8afed() {
            UniqueArray::<u8, *const u8>::size(wire_bytes.op_arrow())
        } else {
            0
        };
        // If wire bytes have not been set yet, a streaming decoder may still be
        // mutating {module_}; wait until decoding finishes before reading it.
        if wire_bytes_size > 0 {
            result = result.wrapping_add(WasmModule::EstimateCurrentMemoryConsumption((*this).module_.op_arrow()));
            result = result.wrapping_add(wire_bytes_size);
        }
        result = result
            .wrapping_add(CompilationState::EstimateCurrentMemoryConsumption((*this).compilation_state_.op_arrow()));
        // For {tiering_budgets_}.
        result = result.wrapping_add(
            ((*(*this).module_.op_arrow()).num_declared_functions as usize).wrapping_mul(size_of::<u32>()),
        );
        let external_storage = string::__Cr_capacity_const_ace72(CompileTimeImports::constants_module_const(
            &raw const (*this).compile_imports_,
        ));
        // This is an approximation: the actual number of inline-stored characters
        // is a little less than the result of `sizeof`.
        if external_storage > size_of::<string>() {
            result = result.wrapping_add(external_storage);
        }
        // For fast api call targets.
        result = result.wrapping_add(((*(*this).module_.op_arrow()).num_imported_functions as usize).wrapping_mul(
            size_of::<__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>>() + size_of::<*mut CFunctionInfo>(),
        ));
        let debug_info: *mut DebugInfo;
        {
            let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                &raw mut (*(this as *mut Self)).allocation_mutex_,
            ));
            result = result.wrapping_add(ContentSize_40::<usize, unique_ptr_WasmCode>(
                &raw const (*(this as *mut Self)).owned_code_,
            ));
            let mut begin_1 =
                map_usize_unique_ptr_WasmCode::begin::<__tree_node_f73a>(&raw mut (*(this as *mut Self)).owned_code_);
            let end_1 =
                map_usize_unique_ptr_WasmCode::end::<__tree_node_f73a>(&raw mut (*(this as *mut Self)).owned_code_);
            while __Cr_op_ne_T_T_c0603::<usize, unique_ptr_WasmCode, __tree_node_f73a>(begin_1, end_1) {
                let parts = __map_iterator::<__tree_iterator_af71>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
                let unique_code_ptr = __Cr_get_T_598_ee0ff::<usize, unique_ptr_WasmCode>(parts);
                result = result.wrapping_add(WasmCode::EstimateCurrentMemoryConsumption((*unique_code_ptr).op_arrow()));
                __map_iterator::<__tree_iterator_af71>::op_inc(&raw mut begin_1);
            }
            result = result
                .wrapping_add(ContentSize::<unique_ptr_WasmCode>(&raw const (*(this as *mut Self)).new_owned_code_));
            for code in rt::each(
                vector_unique_ptr_WasmCode::begin(&raw mut (*(this as *mut Self)).new_owned_code_).__i_,
                vector_unique_ptr_WasmCode::end(&raw mut (*(this as *mut Self)).new_owned_code_).__i_,
            ) {
                result = result.wrapping_add(WasmCode::EstimateCurrentMemoryConsumption((*code).op_arrow()));
            }
            // For {code_table_}.
            result = result.wrapping_add(
                ((*(*this).module_.op_arrow()).num_declared_functions as usize)
                    .wrapping_mul(size_of::<*mut rt::c_void>()),
            );
            result =
                result.wrapping_add(ContentSize::<NativeModule_CodeSpaceData>(&raw const (*this).code_space_data_));
            debug_info = (*this).debug_info_.get();
            if (*this).source_map_.to_bool() {
                result = result.wrapping_add(WasmModuleSourceMap::EstimateCurrentMemoryConsumption(
                    (*this).source_map_.op_arrow(),
                ));
            }
            if (*this).names_provider_.to_bool() {
                result = result
                    .wrapping_add(NamesProvider::EstimateCurrentMemoryConsumption((*this).names_provider_.op_arrow()));
            }
        }
        result = result.wrapping_add(
            DelayedCounterUpdates::EstimateCurrentMemoryConsumption(&raw const (*this).counter_updates_)
                .wrapping_sub(size_of::<DelayedCounterUpdates>()),
        );
        {
            let _lock_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).stack_wrapper_mutex_));
            result = result.wrapping_add(ContentSize_55::<
                shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
                hash_shared_ptr_WasmWrapperHandle,
            >(&raw const (*this).stack_entry_wrappers_));
            let mut begin_3 = unordered_set_shared_ptr_WasmWrapperHandle::__Cr_begin_const_3158d(
                &raw const (*this).stack_entry_wrappers_,
            );
            let end_3 = unordered_set_shared_ptr_WasmWrapperHandle::__Cr_end_const_f7e45(
                &raw const (*this).stack_entry_wrappers_,
            );
            while __Cr_op_ne_T_T_abc4b::<
                shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
                shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
            >(begin_3, end_3)
            {
                let wrapper = begin_3.op_deref();
                result = result.wrapping_add(WasmCode::EstimateCurrentMemoryConsumption(WasmWrapperHandle::code(
                    (*wrapper).op_arrow(),
                )));
                __hash_const_iterator::<*mut __hash_node_29fa>::op_inc(&raw mut begin_3);
            }
        }
        // We cannot hold the `allocation_mutex_` while calling
        // `debug_info_->EstimateCurrentMemoryConsumption`, as we would run into a
        // lock-order-inversion when acquiring the `mutex_`. The reverse order happens
        // when calling `WasmScript::SetBreakPointForFunction`.
        if !debug_info.is_null() {
            result = result.wrapping_add(DebugInfo::EstimateCurrentMemoryConsumption(debug_info));
        }
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"NativeModule wire bytes: %zu\n".as_ptr(), rt::va!(wire_bytes_size));
            PrintF(c"NativeModule: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    /// Print the current memory consumption estimate to standard output.
    pub unsafe fn PrintCurrentMemoryConsumptionEstimate(this: *const Self) {
        PrintF(
            c"Off-heap memory size of NativeModule: %zu\n".as_ptr(),
            rt::va!(Self::EstimateCurrentMemoryConsumption(this)),
        );
    }
}

impl WasmCodeManager {
    pub unsafe fn FreeNativeModule(
        this: *mut Self,
        owned_code_space: base_Vector_02473<VirtualMemory>,
        committed_size: usize,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).native_modules_mutex_));
        for code_space in rt::each(owned_code_space.begin(), owned_code_space.end()) {
            if FlagValues::trace_wasm_native_heap.to_bool() {
                PrintF(
                    c"VMem Release: 0x%lx:0x%lx (%zu)\n".as_ptr(),
                    rt::va!(
                        VirtualMemory::address(code_space),
                        VirtualMemory::end(code_space),
                        VirtualMemory::size(code_space)
                    ),
                );
            }
            map_usize_6abe::__Cr_erase_usize_ref_ead86(
                &raw mut (*this).lookup_map_,
                &VirtualMemory::address(code_space),
            );
            ThreadIsolation::UnregisterJitPage(VirtualMemory::address(code_space), VirtualMemory::size(code_space));
            VirtualMemory::Free(code_space);
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).total_committed_code_space_.base,
            committed_size,
            memory_order_seq_cst,
        );
    }

    /// Returns the NativeModule that contains the given address. Note that the
    /// returned pointer is borrowed and not reference-counted. Callers MUST ensure
    /// that the target NativeModule is kept alive (e.g. by an active call stack,
    /// owning pointer, or WasmCodeRefScope).
    pub unsafe fn LookupNativeModule(this: *const Self, pc: usize) -> *mut NativeModule {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).native_modules_mutex_));
        if map_usize_6abe::empty(&raw const (*this).lookup_map_) {
            return std::ptr::null_mut::<NativeModule>();
        }
        let mut iter =
            map_usize_6abe::__Cr_upper_bound_usize_ref_const_3674f(&raw const (*this).lookup_map_, &raw const pc);
        if __Cr_op_eq_T_T_70eaf::<
            usize,
            pair<usize, *mut NativeModule>,
            __Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>,
        >(
            iter,
            map_usize_6abe::begin_const::<__Cr___tree_node_c55ed<__value_type_usize_f017, pair_const_usize_0dee>>(
                &raw const (*this).lookup_map_,
            ),
        ) {
            return std::ptr::null_mut::<NativeModule>();
        }
        __map_const_iterator::<__tree_const_iterator_6d97>::op_dec(&raw mut iter);
        let region_start =
            (*__map_const_iterator::<__tree_const_iterator_6d97>::__Cr_op_arrow_const_d574b(&raw const iter)).first;
        let region_end =
            (*__map_const_iterator::<__tree_const_iterator_6d97>::__Cr_op_arrow_const_d574b(&raw const iter))
                .second
                .first;
        let candidate =
            (*__map_const_iterator::<__tree_const_iterator_6d97>::__Cr_op_arrow_const_d574b(&raw const iter))
                .second
                .second;
        if region_start <= pc && pc < region_end { candidate } else { std::ptr::null_mut::<NativeModule>() }
    }

    /// Non-cached version of LookupCode for contexts where no Isolate is available
    /// (e.g., in the disassembler). The caller must have an active
    /// WasmCodeRefScope. Returns a borrowed pointer.
    pub unsafe fn LookupCode(this: *const Self, pc: usize) -> *mut WasmCode {
        let candidate = Self::LookupNativeModule(this, pc);
        if !candidate.is_null() {
            return NativeModule::Lookup(candidate, pc);
        }
        let import_wrapper = WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::Lookup(
            GetWasmImportWrapperCache() as *const WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
            pc,
        );
        if !import_wrapper.is_null() {
            return import_wrapper;
        }
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::Lookup(
            GetWasmStackEntryWrapperCache()
                as *const WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
            pc,
        )
    }

    /// Returns the Wasm code that contains the given address. The result is cached
    /// in the given isolate's lookup cache. Note that the returned pointer is
    /// borrowed and not reference-counted. The {isolate} must not be nullptr.
    pub unsafe fn LookupCode_Isolate_ptr(this: *const Self, isolate: *mut Isolate, pc: usize) -> *mut WasmCode {
        // Since kNullAddress is used as a sentinel value, we should not try
        // to look it up in the cache.
        if pc == kNullAddress {
            return std::ptr::null_mut::<WasmCode>();
        }
        (*WasmCodeLookupCache::GetCacheEntry(Isolate::wasm_code_look_up_cache(isolate), pc)).code
    }

    /// The referenced {SafepointEntry} is owned by the cache. The next call
    /// to this function must be assumed to invalidate the reference.
    pub unsafe fn LookupCodeAndSafepoint(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
    ) -> pair<*mut WasmCode, *mut SafepointEntry> {
        let entry = WasmCodeLookupCache::GetCacheEntry(Isolate::wasm_code_look_up_cache(isolate), pc);
        let code = (*entry).code;
        // For trapping instructions we usually do not emit a safepoint because the
        // frame will be unwound anyway. The exception is debugging code, where the
        // frame might be inspected if "pause on exception" is set.
        // For those instructions, we thus need to explicitly return an empty
        // safepoint; using any previously registered safepoint can lead to crashes
        // when we try to visit spill slots that do not hold tagged values at this
        // point.
        // Evaluate this condition only on demand (the fast path does not need it).
        let expect_safepoint = WasmCodeManager_LookupCodeAndSafepoint_Lambda { code, pc };
        if !(*entry).safepoint_entry.base.is_initialized()
            && WasmCodeManager_LookupCodeAndSafepoint_Lambda::call(&raw const expect_safepoint)
        {
            rt::local!(table, SafepointTable);
            SafepointTable::ctor(table, code);
            let _table = rt::guard(table);
            SafepointEntry::CopyFrom(&raw mut (*entry).safepoint_entry, SafepointTable::FindEntry(table, pc));
        }
        pair::<*mut WasmCode, *mut SafepointEntry>::__Cr_new_T_T_155_a811d(code, &raw mut (*entry).safepoint_entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeManager_LookupCodeAndSafepoint_Lambda {
    pub code: *mut WasmCode,
    pub pc: usize,
}

impl WasmCodeManager_LookupCodeAndSafepoint_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let is_trapping_instruction = WasmCode::IsTrappingInstruction(
            (*this).code,
            (*this).pc.wrapping_sub(WasmFrameConstants::kTrappingInstructionReturnAddressOffset as usize),
        );
        !is_trapping_instruction || WasmCode::for_debugging((*this).code) != 0
    }
}

impl WasmCodeManager {
    pub unsafe fn FlushCodeLookupCache(this: *mut Self, isolate: *mut Isolate) {
        WasmCodeLookupCache::Flush(Isolate::wasm_code_look_up_cache(isolate));
    }
}

rt::thread_local! { pub static current_code_refs_scope: *mut WasmCodeRefScope; }

impl WasmCodeRefScope {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).previous_scope_ = *current_code_refs_scope.p();
        (*this).code_ptrs_ = vector_WasmCode_ptr::new();
        *current_code_refs_scope.p() = this;
    }

    pub unsafe fn dtor(this: *mut Self) {
        *current_code_refs_scope.p() = (*this).previous_scope_;
        WasmCode::DecrementRefCount(
            base_VectorOf_T_256_c0fd9::<*mut WasmCode>(&raw mut (*this).code_ptrs_)
                .to_Vector_const_WasmCode_ptr_WasmCode_ptr(),
        );
        vector_WasmCode_ptr::__Cr_dtor_6810b(&raw mut (*this).code_ptrs_);
    }

    /// Register a {WasmCode} reference in the current {WasmCodeRefScope}. Fails if
    /// there is no current scope.
    pub unsafe fn AddRef(code: *mut WasmCode) {
        let current_scope = *current_code_refs_scope.p();
        vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut (*current_scope).code_ptrs_, code);
        WasmCode::IncRef(code);
    }

    /// Same, but conditional:
    /// - if the {code} is marked as dying, do nothing, return nullptr.
    /// - otherwise add a ref and return {code}.
    pub unsafe fn AddRefIfNotDying(code: *mut WasmCode) -> *mut WasmCode {
        let current_scope = *current_code_refs_scope.p();
        if !WasmCode::IncRefIfNotDying(code) {
            return std::ptr::null_mut::<WasmCode>();
        }
        vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut (*current_scope).code_ptrs_, code);
        code
    }
}

impl WasmCodeLookupCache {
    pub unsafe fn Flush(this: *mut Self) {
        for entry in rt::each_in(&raw mut (*this).cache_) {
            __atomic_base_usize_0::store(&raw mut (*entry).pc.base.base, kNullAddress, memory_order_release);
        }
    }

    pub unsafe fn GetCacheEntry(this: *mut Self, pc: usize) -> *mut WasmCodeLookupCache_CacheEntry {
        let hash = ComputeAddressHash(pc);
        let index = hash & (Self::kWasmCodeLookupCacheSize - 1) as u32;
        let entry = (&raw mut (*this).cache_ as *mut WasmCodeLookupCache_CacheEntry).offset(index as isize);
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*entry).pc.base.base,
            memory_order_acquire,
        ) != pc
        {
            // For WebAssembly frames we perform a lookup in the handler table.
            // This code ref scope is here to avoid a check failure when looking up
            // the code. It's not actually necessary to keep the code alive as it's
            // currently being executed.
            rt::local!(code_ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(code_ref_scope);
            let _code_ref_scope = rt::guard(code_ref_scope);
            __atomic_base_usize_0::store(&raw mut (*entry).pc.base.base, pc, memory_order_release);
            (*entry).code = WasmCodeManager::LookupCode(GetWasmCodeManager(), pc);
            SafepointEntryBase::Reset(&raw mut (*entry).safepoint_entry.base);
        }
        entry
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiData {
    pub target: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub signature: __Cr_atomic_d8969<*const Signature<MachineType>>,
}

impl FastApiData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            target: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1(),
            signature: __Cr_atomic_d8969::<*const Signature<MachineType>>::__Cr_new_6b459(),
        }
    }
}

/// Sorted, disjoint and non-overlapping memory regions. A region is of the
/// form [start, end). So there's no [start, end), [end, other_end),
/// because that should have been reduced to [start, other_end).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjointAllocationPool {
    pub regions_: set_AddressRegion_StartAddressLess,
}

impl rt::Destroy for DisjointAllocationPool {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisjointAllocationPool) { DisjointAllocationPool::dtor(this) }
}

impl DisjointAllocationPool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_AddressRegion_StartAddressLess::__Cr_dtor_573f9(&raw mut (*this).regions_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_AddressRegion_StartAddressLess::ctor(&raw mut (*this).regions_); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_AddressRegion(this: *mut Self, region: AddressRegion) {
        set_AddressRegion_StartAddressLess::ctor_initializer_list_AddressRegion(
            &raw mut (*this).regions_,
            initializer_list::<AddressRegion> {
                __begin_: &[region] as *const [AddressRegion; 1] as *const AddressRegion,
                __size_: 1,
            },
            rt::zeroed!(AddressRegion_StartAddressLess),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        set_AddressRegion_StartAddressLess::__Cr_empty_const_bcfa1(&raw const (*this).regions_)
    }

    #[inline]
    pub unsafe fn regions(this: *const Self) -> *const set_AddressRegion_StartAddressLess {
        &raw const (*this).regions_
    }
}

pub const kInvalidWasmCodePointer: WasmCodePointer = WasmCodePointer { value_: u32::MAX };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCode {
    pub native_module_: *mut NativeModule,
    pub instructions_: *mut u8,
    pub signature_hash_: usize,
    /// {meta_data_} contains several byte vectors concatenated into one:
    ///  - trapping instructions data of size {trapping_instructions_size_}
    ///  - relocation info of size {reloc_info_size_}
    ///  - source positions of size {source_positions_size_}
    ///  - deopt data of size {deopt_data_size_}
    /// Note that the trapping instructions come first to ensure alignment.
    pub meta_data_: unique_ptr_const_u8_array,
    pub instructions_size_: u32,
    pub reloc_info_size_: u32,
    pub source_positions_size_: u32,
    pub inlining_positions_size_: u32,
    pub deopt_data_size_: u32,
    pub trapping_instructions_size_: u32,
    /// The wasm function-index within the module.
    pub index_: i32,
    pub constant_pool_offset_: i32,
    pub stack_slots_: i32,
    pub ool_spills_: i32,
    /// Number and position of tagged parameters passed to this function via the
    /// stack, packed into a single uint32. These values are used by the stack
    /// walker (e.g. GC) to find references.
    pub tagged_parameter_slots_: u32,
    /// We care about safepoint data for wasm-to-js functions, since there may be
    /// stack/register tagged values for large number conversions.
    pub safepoint_table_offset_: i32,
    pub handler_table_offset_: i32,
    pub code_comments_offset_: i32,
    pub jump_table_info_offset_: i32,
    pub unpadded_binary_size_: i32,
    pub trap_handler_index_: i32,
    pub effect_handlers_size_: u32,
    /// Bit field, see below.
    pub flags_: u8,
    pub ref_count_bitfield_: __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
}

pub type WasmCode_Kind = u32;
impl WasmCode {
    pub const kWasmFunction: WasmCode_Kind = 0;
    pub const kWasmToCapiWrapper: WasmCode_Kind = 1;
    pub const kWasmToJsWrapper: WasmCode_Kind = 2;
    pub const kWasmStackEntryWrapper: WasmCode_Kind = 3;
    pub const kJumpTable: WasmCode_Kind = 4;

    #[inline]
    pub unsafe fn GetRecordWriteBuiltin(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            save_fp_regs_mode::kIgnore => return builtin::RecordWriteIgnoreFP,
            save_fp_regs_mode::kSave => return builtin::RecordWriteSaveFP,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> base_Vector_02473<u8> {
        base_VectorOf_T_usize_249_a1b3f::<u8>((*this).instructions_, (*this).instructions_size_ as usize)
    }

    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize { (*this).instructions_ as usize }

    #[inline]
    pub unsafe fn instructions_size(this: *const Self) -> usize { (*this).instructions_size_ as usize }

    #[inline]
    pub unsafe fn reloc_info(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(
            Self::trapping_instructions_data(this).end(),
            (*this).reloc_info_size_ as usize,
        )
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(Self::reloc_info(this).end(), (*this).source_positions_size_ as usize)
    }

    #[inline]
    pub unsafe fn inlining_positions(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(
            Self::source_positions(this).end(),
            (*this).inlining_positions_size_ as usize,
        )
    }

    #[inline]
    pub unsafe fn deopt_data(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(Self::inlining_positions(this).end(), (*this).deopt_data_size_ as usize)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }

    /// Anonymous functions are functions that don't carry an index.
    #[inline]
    pub unsafe fn IsAnonymous(this: *const Self) -> bool { (*this).index_ == kAnonymousFuncIndex }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> WasmCode_Kind {
        BitField_u32_0_3_u8::base_decode_u8_ce2d7::<{ BitField_u32_0_3_u8::base_kMask_b70f5 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule { (*this).native_module_ }

    #[inline]
    pub unsafe fn tier(this: *const Self) -> ExecutionTier {
        BitField_ExecutionTier_3_2_u8::base_decode_u8_f8263::<
            { BitField_ExecutionTier_3_2_u8::base_kMask_18895 },
            { base_kShift_26d4c },
        >((*this).flags_)
    }

    #[inline]
    pub unsafe fn constant_pool_offset(this: *const Self) -> i32 { (*this).constant_pool_offset_ }

    #[inline]
    pub unsafe fn safepoint_table_offset(this: *const Self) -> i32 { (*this).safepoint_table_offset_ }

    #[inline]
    pub unsafe fn handler_table_offset(this: *const Self) -> i32 { (*this).handler_table_offset_ }

    #[inline]
    pub unsafe fn code_comments_offset(this: *const Self) -> i32 { (*this).code_comments_offset_ }

    #[inline]
    pub unsafe fn jump_table_info_offset(this: *const Self) -> i32 { (*this).jump_table_info_offset_ }

    #[inline]
    pub unsafe fn unpadded_binary_size(this: *const Self) -> i32 { (*this).unpadded_binary_size_ }

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> i32 { (*this).stack_slots_ }

    #[inline]
    pub unsafe fn ool_spills(this: *const Self) -> i32 { (*this).ool_spills_ }

    #[inline]
    pub unsafe fn signature_hash(this: *const Self) -> usize { (*this).signature_hash_ }

    #[inline]
    pub unsafe fn first_tagged_parameter_slot(this: *const Self) -> u16 {
        ((*this).tagged_parameter_slots_ >> 16) as u16
    }

    #[inline]
    pub unsafe fn num_tagged_parameter_slots(this: *const Self) -> u16 {
        ((*this).tagged_parameter_slots_ & 0xFFFF) as u16
    }

    #[inline]
    pub unsafe fn raw_tagged_parameter_slots_for_serialization(this: *const Self) -> u32 {
        (*this).tagged_parameter_slots_
    }

    #[inline]
    pub unsafe fn is_liftoff(this: *const Self) -> bool { Self::tier(this) == execution_tier::kLiftoff }

    #[inline]
    pub unsafe fn is_turbofan(this: *const Self) -> bool { Self::tier(this) == execution_tier::kTurbofan }

    #[inline]
    pub unsafe fn contains(this: *const Self, pc: usize) -> bool {
        (*this).instructions_ as usize <= pc
            && pc < (*this).instructions_.offset((*this).instructions_size_ as isize) as usize
    }

    /// Only Liftoff code that was generated for debugging can be inspected
    /// (otherwise debug side table positions would not match up).
    #[inline]
    pub unsafe fn is_inspectable(this: *const Self) -> bool { Self::is_liftoff(this) && Self::for_debugging(this) != 0 }

    #[inline]
    pub unsafe fn trapping_instructions_data(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize((*this).meta_data_.get(), (*this).trapping_instructions_size_ as usize)
    }

    #[inline]
    pub unsafe fn trapping_instructions(this: *const Self) -> base_Vector_d161b<TrappingInstructionData> {
        base_Vector_d161b::<TrappingInstructionData>::base_cast_T_189_b8b93::<u8>(Self::trapping_instructions_data(
            this,
        ))
    }

    #[inline]
    pub unsafe fn effect_handlers(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(Self::deopt_data(this).end(), (*this).effect_handlers_size_ as usize)
    }

    #[inline]
    pub unsafe fn IncRef(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
            &raw mut (*this).ref_count_bitfield_.base,
            1,
            memory_order_acq_rel,
        );
    }

    /// Returns true if the refcount was incremented, false if {this->is_dying()}.
    #[inline]
    pub unsafe fn IncRefIfNotDying(this: *mut Self) -> bool {
        let mut old_field = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).ref_count_bitfield_.base.base,
            memory_order_acquire,
        );
        loop {
            if Self::is_dying(old_field) {
                return false;
            }
            if __atomic_base_ForceState_0::compare_exchange_weak(
                &raw mut (*this).ref_count_bitfield_.base.base,
                &raw mut old_field,
                old_field.wrapping_add(1),
                memory_order_acq_rel,
            ) {
                return true;
            }
        }
    }

    /// Decrement the ref count. Returns whether this code becomes dead and needs
    /// to be freed.
    #[inline]
    pub unsafe fn DecRef(this: *mut Self) -> bool {
        let mut old_field = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).ref_count_bitfield_.base.base,
            memory_order_acquire,
        );
        loop {
            if Self::refcount(old_field) == 1 {
                if Self::is_dying(old_field) {
                    // The code was already on the path to deletion, only temporary
                    // C++ references to it are left. Decrement the refcount, and
                    // return true if it drops to zero.
                    return Self::DecRefOnDeadCode(this);
                }
                // Otherwise, the code enters the path to destruction now.
                if __atomic_base_ForceState_0::compare_exchange_weak(
                    &raw mut (*this).ref_count_bitfield_.base.base,
                    &raw mut old_field,
                    old_field | Self::kIsDyingMask,
                    memory_order_acq_rel,
                ) {
                    // No other thread got in the way. Commit to the decision.
                    Self::DecRefOnPotentiallyDeadCode(this);
                    return false;
                }
                // Another thread interfered. Re-evaluate what to do.
                continue;
            }
            if __atomic_base_ForceState_0::compare_exchange_weak(
                &raw mut (*this).ref_count_bitfield_.base.base,
                &raw mut old_field,
                old_field.wrapping_sub(1),
                memory_order_acq_rel,
            ) {
                return false;
            }
        }
    }

    /// Decrement the ref count on code that is known to be in use (i.e. the ref
    /// count cannot drop to zero here).
    #[inline]
    pub unsafe fn DecRefOnLiveCode(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<u32>::fetch_sub_u32(
            &raw mut (*this).ref_count_bitfield_.base,
            1,
            memory_order_acq_rel,
        );
    }

    /// Decrement the ref count on code that is known to be dead, even though there
    /// might still be C++ references. Returns whether this drops the last
    /// reference and the code needs to be freed.
    #[inline]
    pub unsafe fn DecRefOnDeadCode(this: *mut Self) -> bool {
        let old_bitfield_value = __Cr___atomic_base_b8bb1::<u32>::fetch_sub_u32(
            &raw mut (*this).ref_count_bitfield_.base,
            1,
            memory_order_acq_rel,
        );
        Self::refcount(old_bitfield_value) == 1
    }

    /// Returns whether this code was generated for debugging. If this returns
    /// {kForDebugging}, but {tier()} is not {kLiftoff}, then Liftoff compilation
    /// bailed out.
    #[inline]
    pub unsafe fn for_debugging(this: *const Self) -> ForDebugging {
        BitField_ForDebugging_5_2_u8::base_decode_u8_f8263::<
            { BitField_ForDebugging_5_2_u8::base_kMask_c8daf },
            { base_kShift_aba77 },
        >((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_dying_const(this: *const Self) -> bool {
        Self::is_dying(__atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).ref_count_bitfield_.base.base,
            memory_order_acquire,
        ))
    }

    #[inline]
    pub unsafe fn is_dying(bit_field_value: u32) -> bool { (bit_field_value & Self::kIsDyingMask) != 0 }

    #[inline]
    pub unsafe fn refcount(bit_field_value: u32) -> u32 { bit_field_value & !Self::kIsDyingMask }

    /// Returns {true} for Liftoff code that sets up a feedback vector slot in its
    /// stack frame.
    /// TODO(jkummerow): This can be dropped when we ship Wasm inlining.
    #[inline]
    pub unsafe fn frame_has_feedback_slot(this: *const Self) -> bool {
        BitField_bool_7_1_u8::base_decode_u8_9a98b::<{ BitField_bool_7_1_u8::base_kMask_96ccf }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        native_module: *mut NativeModule,
        index: i32,
        instructions: base_Vector_02473<u8>,
        stack_slots: i32,
        ool_spills: i32,
        tagged_parameter_slots: u32,
        safepoint_table_offset: i32,
        handler_table_offset: i32,
        constant_pool_offset: i32,
        code_comments_offset: i32,
        jump_table_info_offset: i32,
        unpadded_binary_size: i32,
        trapping_instructions_data: base_Vector_d161b<u8>,
        reloc_info: base_Vector_d161b<u8>,
        source_position_table: base_Vector_d161b<u8>,
        inlining_positions: base_Vector_d161b<u8>,
        deopt_data: base_Vector_d161b<u8>,
        kind: WasmCode_Kind,
        tier: ExecutionTier,
        for_debugging: ForDebugging,
        signature_hash: usize,
        effect_handlers: base_Vector_d161b<u8>,
        frame_has_feedback_slot: bool,
    ) {
        (*this).native_module_ = native_module;
        (*this).instructions_ = instructions.begin();
        (*this).signature_hash_ = signature_hash;
        (*this).meta_data_ = Self::ConcatenateBytes(
            this,
            initializer_list::<base_Vector_d161b<u8>> {
                __begin_: &[
                    trapping_instructions_data,
                    reloc_info,
                    source_position_table,
                    inlining_positions,
                    deopt_data,
                    effect_handlers,
                ] as *const [base_Vector_d161b<u8>; 6] as *const base_Vector_d161b<u8>,
                __size_: 6,
            },
        );
        (*this).instructions_size_ = instructions.size() as u32;
        (*this).reloc_info_size_ = reloc_info.size() as u32;
        (*this).source_positions_size_ = source_position_table.size() as u32;
        (*this).inlining_positions_size_ = inlining_positions.size() as u32;
        (*this).deopt_data_size_ = deopt_data.size() as u32;
        (*this).trapping_instructions_size_ = trapping_instructions_data.size() as u32;
        (*this).index_ = index;
        (*this).constant_pool_offset_ = constant_pool_offset;
        (*this).stack_slots_ = stack_slots;
        (*this).ool_spills_ = ool_spills;
        (*this).tagged_parameter_slots_ = tagged_parameter_slots;
        (*this).safepoint_table_offset_ = safepoint_table_offset;
        (*this).handler_table_offset_ = handler_table_offset;
        (*this).code_comments_offset_ = code_comments_offset;
        (*this).jump_table_info_offset_ = jump_table_info_offset;
        (*this).unpadded_binary_size_ = unpadded_binary_size;
        (*this).trap_handler_index_ = -1;
        (*this).effect_handlers_size_ = effect_handlers.size() as u32;
        (*this).flags_ = BitField_u32_0_3_u8::base_encode_T_c45f1(kind)
            | BitField_ExecutionTier_3_2_u8::base_encode_T_7926f::<{ base_kShift_26d4c }>(tier)
            | BitField_ForDebugging_5_2_u8::base_encode_T_7926f::<{ base_kShift_aba77 }>(for_debugging)
            | BitField_bool_7_1_u8::base_encode_bool_14005::<{ base_kShift_0b8df }>(frame_has_feedback_slot);
        (*this).ref_count_bitfield_ = __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(1);
    }

    /// Code objects that have been registered with the global trap
    /// handler within this process, will have a {trap_handler_index} associated
    /// with them.
    #[inline]
    pub unsafe fn trap_handler_index(this: *const Self) -> i32 {
        rt::check!(Self::has_trap_handler_index(this), V8_Fatal, c"has_trap_handler_index()");
        (*this).trap_handler_index_
    }

    #[inline]
    pub unsafe fn set_trap_handler_index(this: *mut Self, value: i32) {
        rt::check!(!Self::has_trap_handler_index(this), V8_Fatal, c"!has_trap_handler_index()");
        (*this).trap_handler_index_ = value;
    }

    #[inline]
    pub unsafe fn has_trap_handler_index(this: *const Self) -> bool { (*this).trap_handler_index_ >= 0 }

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
    pub const kIsDyingMask: u32 = 0x8000_0000;
}

/// Unpublished code is still tied to the assumptions made when generating this
/// code; those will be checked right before publishing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnpublishedWasmCode {
    pub code: unique_ptr_WasmCode,
    pub assumptions: unique_ptr_AssumptionsJournal,
    pub for_deopt: bool,
}

impl rt::Destroy for UnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnpublishedWasmCode) { UnpublishedWasmCode::dtor(this) }
}

impl UnpublishedWasmCode {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            code: unique_ptr_WasmCode::new(&raw mut (*p1).code),
            assumptions: unique_ptr_AssumptionsJournal::new(&raw mut (*p1).assumptions),
            for_deopt: (*p1).for_deopt,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(&raw mut (*this).code, &raw mut (*p1).code);
        unique_ptr_AssumptionsJournal::op_assign_unique_ptr_AssumptionsJournal_ref(
            &raw mut (*this).assumptions,
            &raw mut (*p1).assumptions,
        );
        (*this).for_deopt = (*p1).for_deopt;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AssumptionsJournal::__Cr_dtor_ca6b9(&raw mut (*this).assumptions);
        unique_ptr_WasmCode::__Cr_dtor_3f796(&raw mut (*this).code);
    }
}

pub static UnpublishedWasmCode_kNoAssumptions: rt::Const<*mut AssumptionsJournal> =
    rt::Const::new(std::ptr::null_mut::<AssumptionsJournal>());

/// Manages the code reservations and allocations of a single {NativeModule} or
/// the {WasmImportWrapperCache}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeAllocator {
    //
    // These fields are protected by the mutex in {NativeModule}.
    /// Code space that was reserved and is available for allocations
    /// (subset of {owned_code_space_}).
    pub free_code_space_: DisjointAllocationPool,
    /// Code space that was allocated before but is dead now. Full
    /// pages within this region are discarded. It's still a subset of
    /// {owned_code_space_}.
    pub freed_code_space_: DisjointAllocationPool,
    pub owned_code_space_: vector_VirtualMemory,
    // End of fields protected by {mutex_}.
    //
    pub committed_code_space_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub generated_code_size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub freed_code_size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub counter_updates_: *mut DelayedCounterUpdates,
}

impl WasmCodeAllocator {
    #[inline]
    pub unsafe fn committed_code_space(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).committed_code_space_.base.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn generated_code_size(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).generated_code_size_.base.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn freed_code_size(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).freed_code_size_.base.base,
            memory_order_acquire,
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
    pub engine_scope_: OperationsBarrier_Token,
    /// Features enabled for this module. We keep a copy of the features that
    /// were enabled at the time of the creation of this native module,
    /// to be consistent across asynchronous compilations later.
    pub enabled_features_: WasmEnabledFeatures,
    /// Compile-time imports requested for this module.
    pub compile_imports_: CompileTimeImports,
    /// The decoded module, stored in a shared_ptr such that background compile
    /// tasks can keep this alive.
    pub module_: shared_ptr<WasmModule, *const WasmModule>,
    /// Wire bytes, held in a shared_ptr so they can be kept alive by the
    /// {WireBytesStorage}, held by background compile tasks.
    pub wire_bytes_: shared_ptr_UniqueArray_const_u8,
    /// The first allocated jump table. Always used by external calls (from JS).
    /// Wasm calls might use one of the other jump tables stored in
    /// {code_space_data_}.
    pub main_jump_table_: *mut WasmCode,
    /// The first allocated far jump table.
    pub main_far_jump_table_: *mut WasmCode,
    /// Lazy compile stub table, containing entries to jump to the
    /// {WasmCompileLazy} builtin, passing the function index.
    pub lazy_compile_table_: *mut WasmCode,
    /// The compilation state keeps track of compilation tasks for this module.
    /// Note that its destructor blocks until all tasks are finished/aborted and
    /// hence needs to be destructed first when this native module dies.
    pub compilation_state_: unique_ptr_CompilationState,
    /// Array to handle number of function calls.
    pub tiering_budgets_: unique_ptr_atomic_u32_array,
    /// This mutex protects concurrent calls to {AddCode} and friends.
    /// TODO(dlehmann): Revert this to a regular {Mutex} again.
    /// This needs to be a {RecursiveMutex} only because of {CodeSpaceWriteScope}
    /// usages, which are (1) either at places that already hold the
    /// {allocation_mutex_} or (2) because of multiple open {CodeSpaceWriteScope}s
    /// in the call hierarchy. Both are fixable.
    pub allocation_mutex_: RecursiveMutex,
    //
    // Protected by {allocation_mutex_}:
    /// Holds allocated code objects for fast lookup and deletion. For lookup based
    /// on pc, the key is the instruction start address of the value. Filled lazily
    /// from {new_owned_code_} (below).
    pub owned_code_: map_usize_unique_ptr_WasmCode,
    /// Holds owned code which is not inserted into {owned_code_} yet. It will be
    /// inserted on demand. This has much better performance than inserting
    /// individual code objects.
    pub new_owned_code_: vector_unique_ptr_WasmCode,
    /// Table of the latest code object per function, updated on initial
    /// compilation and tier up. The number of entries is
    /// {WasmModule::num_declared_functions}, i.e. there are no entries for
    /// imported functions.
    pub code_table_: unique_ptr_WasmCode_ptr_array,
    /// CodePointerTable handles for all declared functions. The entries are
    /// initialized to point to the lazy compile table and will later be updated to
    /// point to the compiled code.
    pub code_pointer_handles_: unique_ptr_WasmCodePointer_array,
    /// The size will usually be num_declared_functions, except that we sometimes
    /// allocate larger arrays for testing.
    pub code_pointer_handles_size_: usize,
    /// Data (especially jump table) per code space.
    pub code_space_data_: vector_CodeSpaceData,
    /// Debug information for this module. You only need to hold the allocation
    /// mutex while getting the {DebugInfo} pointer, or initializing this field.
    /// Further accesses to the {DebugInfo} do not need to be protected by the
    /// mutex.
    pub debug_info_: unique_ptr_DebugInfo,
    pub source_map_: unique_ptr_WasmModuleSourceMap,
    pub names_provider_: unique_ptr_NamesProvider,
    /// {WasmCodeAllocator} manages all code reservations and allocations for this
    /// {NativeModule}. It must be declared after {owned_code_} so that its
    /// destructor runs before {owned_code_}, removing memory ranges from the
    /// global {WasmCodeManager::lookup_map_} before code objects are freed.
    pub code_allocator_: WasmCodeAllocator,
    pub debug_state_: DebugState,
    // End of fields protected by {allocation_mutex_}.
    //
    pub lazy_compile_frozen_: bool,
    pub liftoff_bailout_count_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Whether the next instantiation should trigger repeated output of PGO data
    /// (if --wasm-pgo-to-file is enabled).
    pub should_pgo_data_be_written_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    /// A lock-free quick-access flag to indicate whether code for this
    /// NativeModule might need to be logged in any isolate. This is updated by the
    /// {WasmEngine}, which keeps the source of truth. After checking this flag,
    /// you would typically call into {WasmEngine::LogCode} which then checks
    /// (under a mutex) which isolate needs logging.
    pub log_code_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub fast_api_data_: shared_ptr_FastApiData_array,
    pub coverage_data_: shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData>,
    /// The native module does not belong to an isolate, so we cannot immediately
    /// update counters in an isolate. Store them here instead and publish them the
    /// next time we get hold of an isolate.
    pub counter_updates_: DelayedCounterUpdates,
    /// The stack wrappers are compiled lazily and shared across modules, but the
    /// cache itself only holds weak pointers. Keep strong pointers in the module
    /// to keep them alive.
    pub stack_wrapper_mutex_: Mutex,
    pub stack_entry_wrappers_: unordered_set_shared_ptr_WasmWrapperHandle,
}

impl NativeModule {
    pub const kTypeID: ManagedTypeId = managed_type_id::kWasmNativeModule;

    pub const kNeedsFarJumpsBetweenCodeSpaces: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModule_JumpTablesRef {
    pub jump_table_start: usize,
    pub far_jump_table_start: usize,
}

impl NativeModule_JumpTablesRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { jump_table_start: kNullAddress, far_jump_table_start: kNullAddress } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.far_jump_table_start != kNullAddress }
}

impl NativeModule {
    #[inline]
    pub unsafe fn jump_table_start(this: *const Self) -> usize {
        if !(*this).main_jump_table_.is_null() {
            WasmCode::instruction_start((*this).main_jump_table_)
        } else {
            kNullAddress
        }
    }

    #[inline]
    pub unsafe fn compilation_state(this: *const Self) -> *mut CompilationState { (*this).compilation_state_.get() }

    #[inline]
    pub unsafe fn num_functions(this: *const Self) -> u32 {
        (*(*this).module_.op_arrow())
            .num_declared_functions
            .wrapping_add((*(*this).module_.op_arrow()).num_imported_functions)
    }

    #[inline]
    pub unsafe fn num_imported_functions(this: *const Self) -> u32 {
        (*(*this).module_.op_arrow()).num_imported_functions
    }

    #[inline]
    pub unsafe fn num_declared_functions(this: *const Self) -> u32 {
        (*(*this).module_.op_arrow()).num_declared_functions
    }

    #[inline]
    pub unsafe fn set_lazy_compile_frozen(this: *mut Self, frozen: bool) { (*this).lazy_compile_frozen_ = frozen; }

    #[inline]
    pub unsafe fn wire_bytes(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::base_new_T_59_857cb(UniqueArray::<u8, *const u8>::base_as_span_const_38485(
            rt::scoped(atomic_load_UniqueArray_const_u8(&raw const (*this).wire_bytes_)).0.op_arrow(),
        ))
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *const WasmModule { (*this).module_.get() }

    #[inline]
    pub unsafe fn shared_module(this: *const Self) -> shared_ptr<WasmModule, *const WasmModule> {
        shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_d58d3((*this).module_)
    }

    #[inline]
    pub unsafe fn committed_code_space(this: *const Self) -> usize {
        WasmCodeAllocator::committed_code_space(&raw const (*this).code_allocator_)
    }

    #[inline]
    pub unsafe fn generated_code_size(this: *const Self) -> usize {
        WasmCodeAllocator::generated_code_size(&raw const (*this).code_allocator_)
    }

    #[inline]
    pub unsafe fn liftoff_bailout_count(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).liftoff_bailout_count_.base.base,
            memory_order_relaxed,
        )
    }

    /// Scheduling a repeated task to write out PGO data is only
    /// needed once per module, not per instantiation.
    #[inline]
    pub unsafe fn ShouldPgoDataBeWritten(this: *mut Self) -> bool {
        __atomic_base_bool_0::exchange(&raw mut (*this).should_pgo_data_be_written_.base, false, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn HasWireBytes(this: *const Self) -> bool {
        let mut wire_bytes = atomic_load_UniqueArray_const_u8(&raw const (*this).wire_bytes_);
        let _wire_bytes = rt::guard(&raw mut wire_bytes);
        wire_bytes.__Cr_to_bool_const_8afed() && !UniqueArray::<u8, *const u8>::empty(wire_bytes.op_arrow())
    }

    #[inline]
    pub unsafe fn AddLiftoffBailout(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).liftoff_bailout_count_.base,
            1,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn enabled_features(this: *const Self) -> WasmEnabledFeatures { (*this).enabled_features_ }

    #[inline]
    pub unsafe fn compile_imports(this: *const Self) -> *const CompileTimeImports {
        &raw const (*this).compile_imports_
    }

    /// Check whether this modules is in debug state.
    #[inline]
    pub unsafe fn IsInDebugState(this: *const Self) -> DebugState {
        let _lock = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            &raw mut (*(this as *mut Self)).allocation_mutex_,
        ));
        (*this).debug_state_
    }
}

pub type NativeModule_RemoveFilter = i32;
pub mod native_module_remove_filter {
    pub const kRemoveDebugCode: i32 = 0;
    pub const kRemoveNonDebugCode: i32 = 1;
    pub const kRemoveLiftoffCode: i32 = 2;
    pub const kRemoveTurbofanCode: i32 = 3;
    pub const kRemoveAllCode: i32 = 4;
}

impl NativeModule {
    #[inline]
    pub unsafe fn tiering_budget_array(
        this: *const Self,
    ) -> *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>> {
        (*this).tiering_budgets_.get()
    }

    #[inline]
    pub unsafe fn log_code(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).log_code_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn EnableCodeLogging(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).log_code_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn DisableCodeLogging(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).log_code_.base, false, memory_order_relaxed);
    }
}

pub type NativeModule_JumpTableType = i32;
pub mod native_module_jump_table_type {
    pub const kJumpTable: i32 = 0;
    pub const kFarJumpTable: i32 = 1;
    pub const kLazyCompileTable: i32 = 2;
}

impl NativeModule {
    /// This function tries to set the fast API call target of function import
    /// `index`. If the call target has been set before with a different value,
    /// then this function returns false, and this import will be marked as not
    /// suitable for well-known imports, i.e. all existing compiled code of the
    /// module gets flushed, and future calls to this import will not use fast API
    /// calls.
    #[inline]
    pub unsafe fn TrySetFastApiCallTarget(this: *mut Self, func_index: i32, target: usize) -> bool {
        let mut old_val = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).fast_api_data_.op_index(func_index as isize)).target.base.base,
            memory_order_relaxed,
        );
        if old_val == target {
            return true;
        }
        if old_val != kNullAddress {
            // If already a different target is stored, then there are conflicting
            // targets and fast api calls are not possible. In that case the import
            // will be marked as not suitable for well-known imports, and the
            // `fast_api_target` of this import will never be used anymore in the
            // future.
            return false;
        }
        if __atomic_base_usize_0::compare_exchange_strong(
            &raw mut (*(*this).fast_api_data_.op_index(func_index as isize)).target.base.base,
            &raw mut old_val,
            target,
            memory_order_relaxed,
        ) {
            return true;
        }
        // If a concurrent call to `TrySetFastAPICallTarget` set the call target to
        // the same value as this call, we consider also this call successful.
        old_val == target
    }

    #[inline]
    pub unsafe fn fast_api_data(this: *const Self) -> *const shared_ptr_FastApiData_array {
        &raw const (*this).fast_api_data_
    }

    /// Stores the signature of the C++ call target of an imported web API
    /// function. The signature got copied from the `FunctionTemplateInfo` object
    /// of the web API function into the `signature_storage` of the `WasmModule` so
    /// that it stays alive as long as the `WasmModule` exists.
    #[inline]
    pub unsafe fn set_fast_api_signature(this: *mut Self, func_index: i32, sig: *const Signature<MachineType>) {
        __Cr_atomic_d8969::<*const Signature<MachineType>>::op_assign(
            &raw mut (*(*this).fast_api_data_.op_index(func_index as isize)).signature,
            sig,
        );
    }

    #[inline]
    pub unsafe fn has_fast_api_signature(this: *mut Self, index: i32) -> bool {
        !__atomic_base_const_MachineSignature_ptr_0::to_MachineSignature_ptr(
            &raw const (*(*this).fast_api_data_.op_index(index as isize)).signature.base,
        )
        .is_null()
    }

    #[inline]
    pub unsafe fn coverage_data(
        this: *const Self,
    ) -> *const shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData> {
        &raw const (*this).coverage_data_
    }

    #[inline]
    pub unsafe fn counter_updates(this: *mut Self) -> *mut DelayedCounterUpdates { &raw mut (*this).counter_updates_ }

    #[inline]
    pub unsafe fn RegisterStackEntryWrapper(
        this: *mut Self,
        mut wrapper: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) {
        let _wrapper = rt::guard(&raw mut wrapper);
        let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).stack_wrapper_mutex_));
        unordered_set_shared_ptr_WasmWrapperHandle::insert_shared_ptr_WasmWrapperHandle_ref(
            &raw mut (*this).stack_entry_wrappers_,
            &raw mut wrapper,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModule_CodeSpaceData {
    pub region: AddressRegion,
    pub jump_table: *mut WasmCode,
    pub far_jump_table: *mut WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeManager {
    pub max_committed_code_space_: usize,
    pub total_committed_code_space_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// If the committed code space exceeds {critical_committed_code_space_}, then
    /// we trigger a GC before creating the next module. This value is set to the
    /// currently committed space plus 50% of the available code space on creation
    /// and updated after each GC.
    pub critical_committed_code_space_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub native_modules_mutex_: Mutex,
    //
    // Protected by {native_modules_mutex_}:
    pub lookup_map_: map_usize_6abe,
    // End of fields protected by {native_modules_mutex_}.
    //
    /// We remember the end address of the last allocated code space and use that
    /// as a hint for the next code space. As the WasmCodeManager is shared by the
    /// whole process this ensures that Wasm code spaces are allocated next to each
    /// other with a high likelyhood. This improves the performance of cross-module
    /// calls as the branch predictor can only predict indirect call targets within
    /// a certain range around the call instruction.
    pub next_code_space_hint_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

impl WasmCodeManager {
    #[inline]
    pub unsafe fn committed_code_space(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).total_committed_code_space_.base.base,
            memory_order_seq_cst,
        )
    }
}

/// {WasmCodeRefScope}s form a perfect stack. New {WasmCode} pointers generated
/// by e.g. creating new code or looking up code by its address are added to the
/// top-most {WasmCodeRefScope}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeRefScope {
    pub previous_scope_: *mut WasmCodeRefScope,
    pub code_ptrs_: vector_WasmCode_ptr,
}

impl rt::Destroy for WasmCodeRefScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeRefScope) { WasmCodeRefScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeLookupCache {
    pub cache_: [WasmCodeLookupCache_CacheEntry; WasmCodeLookupCache::kWasmCodeLookupCacheSize as usize],
}

impl WasmCodeLookupCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(
            &raw mut (*this).cache_ as *mut WasmCodeLookupCache_CacheEntry,
            rt::len(&raw const (*this).cache_),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).cache_ as *mut WasmCodeLookupCache_CacheEntry,
            rt::len(&raw const (*this).cache_),
            |e_1| *e_1 = WasmCodeLookupCache_CacheEntry::new(),
        );
        Self::Flush(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeLookupCache_CacheEntry {
    pub pc: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub code: *mut WasmCode,
    pub safepoint_entry: SafepointEntry,
}

impl rt::Destroy for WasmCodeLookupCache_CacheEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeLookupCache_CacheEntry) { WasmCodeLookupCache_CacheEntry::dtor(this) }
}

impl WasmCodeLookupCache_CacheEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SafepointEntry::dtor(&raw mut (*this).safepoint_entry); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            pc: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1(),
            code: std::ptr::null_mut::<WasmCode>(),
            safepoint_entry: SafepointEntry::new(),
        }
    }
}

impl WasmCodeLookupCache {
    pub const kWasmCodeLookupCacheSize: i32 = 1024;
}
