// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-printers.h

use crate::include::cppgc::member::BasicMember;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::Task;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, nullopt_t, optional};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::set::{SetI32Allocator, SetUsizeAllocator, set};
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::{GetValue, __tree, __tree_const_iterator, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::{get_copy_tuple_7, tuple, tuple_1_2};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::flags::Flags;
use crate::src::base::logging::Shl;
use crate::src::base::platform::time::Time;
use crate::src::base::string_format::PrintArrayType;
use crate::src::base::strong_alias::{SharedFlag, StrongAlias};
use crate::src::base::template_utils::GetOperation;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, LanguageMode, ScopeType, VariableAllocationInfo,
};
use crate::src::compiler::backend::instruction::{Instruction, ParallelMove};
use crate::src::compiler::backend::instruction_codes::{AddressingMode, ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::compiler::backend::register_allocator::LiveRange;
use crate::src::compiler::common_operator::{DeoptimizeParameters, IfValueParameters};
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::loop_analysis::LoopTreeLoop;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty, PrintOpcode};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOpKind, ConstantOp, LoadOp, Operation, ReturnOp, SelectOp, ShiftOp, StructGetOp,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType, print_type};
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::{large_page, normal_page};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::large_spaces::OldLargeObjectSpace;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::OldSpace;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::maglev::maglev_basic_block;
use crate::src::maglev::maglev_ir::{AllocationBlock, Float64Add, LoadDataViewByteLength};
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::print_object;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedReadOnly, TaggedUnion};
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapSnapshot};
use crate::src::regexp::regexp_nodes;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::googletest::src::googletest::src::gtest_printers::print_bytes_in_object_to;
use rt::offset_of;
#[cfg(feature = "testing")]
use crate::lib::filesystem::path;
#[cfg(feature = "testing")]
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    appropriate_resolution_f32, appropriate_resolution_f64, format_for_comparison_failure_message_f32,
    print_to_string_bool, print_to_string_f64, print_to_string_i8, print_to_string_mutrtcvoid, universal_print_string,
    universal_print_wstring,
};
#[cfg(feature = "testing")]
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_printers::{print_string_to, print_wide_string_to};
#[cfg(feature = "tests")]
use crate::src::torque::source_positions::SourcePosition;
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMemberCompactableGCed;
#[cfg(feature = "unittests")]
use crate::lib::map::MapI32UseCounterFeature;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleIsolateLocal, TupleTask, TupleUniquePtr, get_copy_local_1, get_copy_source_location_0,
    get_copy_source_location_1,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::threaded_list_unittest::ThreadedListTestNode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::{js_operator_unittest, machine_operator_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::graph_reducer_unittest::TestOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::Get_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, BinaryOperation, LoadWithToInt64Extension, MemoryAccess, OverflowBinopOp,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleMachineRepresentationMachineRepresentation, TupleMachineRepresentationMachineType,
    TupleValueTypeSharedFlagSharedFlagTag,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinterArray, UniversalPrinterRef, print_to_canonical_type_index, print_to_compactable_g_ced,
    print_to_compile_type, print_to_detail_level, print_to_displacement_mode, print_to_flag1, print_to_heap_entry_type,
    print_to_heap_graph_edge_type, print_to_heap_object, print_to_i32_map, print_to_i32_pair, print_to_i32_span,
    print_to_i32_span_2, print_to_i32_vector, print_to_i32_vector_2, print_to_i8_array, print_to_i8_vector,
    print_to_independent_heap_type, print_to_independent_value_type, print_to_instruction_operand_kind,
    print_to_large_sampled_object, print_to_memory_reducer_id, print_to_node_inputs, print_to_node_uses,
    print_to_number, print_to_object, print_to_operator_property, print_to_operator_property_flags, print_to_option,
    print_to_parse_restriction, print_to_promise_state, print_to_register_representation, print_to_rounding_mode,
    print_to_scope_info_flags, print_to_snapshot_scope_id, print_to_source_location, print_to_string_i8_ptr,
    print_to_string_machine_representation, print_to_string_object, print_to_string_smi, print_to_string_stack_slot,
    print_to_string_str, print_to_string_string, print_to_string_string_view, print_to_string_u8,
    print_to_string_u8_ptr, print_to_string_unordered_set, print_to_string_value_type, print_to_string_vector,
    print_to_string_void, print_to_sub_class, print_to_super_class, print_to_test_flag, print_to_trap_handler_style,
    print_to_u32, print_to_u32_bit_mask, print_to_u32_flag_value, print_to_use_counter_feature,
    print_to_use_counter_feature_map, print_to_usize_atomic, print_to_usize_bit_mask, print_to_variable_location,
    print_to_void, print_to_void_set, print_to_wasm_debug_symbols_type, print_tuple_to_task_3, print_tuple_to_usize,
    print_with_fallback_foo, print_with_fallback_gc_info, print_with_fallback_stack_slot, universal_print_u8,
    universal_terse_print_f32, universal_terse_print_f64, universal_terse_print_i32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, ephemeron_pair_unittest, garbage_collected_unittest, marker_unittest, member_unittest,
    object_size_trait_unittest, persistent_family_unittest, sweeper_unittest, visitor_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    LargeNormalObject, LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, SampledObject,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{GCedMixin, GCedMixinApplication};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::TraceableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::list_unittest::TestChunk;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap_statistics::DetailLevel;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::gc_info::GCInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::{DisabledCheckingPolicy, StrongPersistentPolicy};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::visitor::Visitor;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::PromiseState;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::ios_base;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapI32I32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::OptionalStringBasicString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetVoid;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{CharTraitsI8, wstring};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tuple_1_4;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_set::UnorderedSetString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorI32PairI32;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::division_by_constant::MagicNumbersForDivision;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::platform::platform::StackSlot;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::Vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::x64::assembler_x64::RoundingMode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{ParseRestriction, VariableLocation};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::InstructionOperandKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::{NodeInputs, NodeUses};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node_matchers::DisplacementMode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::FlagValue;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_reducer::MemoryReducerId;
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_operands::OperandScale;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::scope_info::ScopeInfoFlags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::swiss_hash_table_helpers::BitMask;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{TaggedHeapObject, TaggedSmi};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::Number;
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{CanonicalTypeIndex, IndependentHeapType, IndependentValueType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::WasmDebugSymbolsType;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::Slices;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::Get;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    FormatForComparisonFailureMessage, FormatForComparisonFailureMessageI8,
};
#[cfg(feature = "wasm_api")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::wasm_api::wasm::{Instance, Module, Ref, Trap};

/// Used to print an STL-style container when the user doesn't define
/// a PrintTo() for it.
///
/// NOTE: Since std::span does not have const_iterator until C++23, it would
/// fail IsContainerTest before C++23. However, IsContainerTest only uses
/// the presence of const_iterator to avoid treating iterators as containers
/// because of iterator::iterator. Which means std::span satisfies the *intended*
/// condition of IsContainerTest.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter {
    pub _empty: u8,
}

impl ContainerPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value<T: Copy>(container: *const T, os: *mut ostream)
    where
        T: Begin<*const T, __wrap_iter<*const u8>> + End<*const T, __wrap_iter<*const u8>>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            <T as Begin<*const T, __wrap_iter<*const u8>>>::begin(container).__i,
            <T as End<*const T, __wrap_iter<*const u8>>>::end(container).__i,
        ) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_u8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_set<T: Copy, U: Copy>(
        container: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
        os: *mut ostream,
    ) where
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<
                *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
                __tree_const_iterator<T, *mut U>,
            > + End<
                *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
                __tree_const_iterator<T, *mut U>,
            >,
        U: GetValue<T>,
        ostream: Shl<T>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = <set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>> as Begin<
            *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
            __tree_const_iterator<T, *mut U>,
        >>::begin(container);
        let end = <set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>> as End<
            *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
            __tree_const_iterator<T, *mut U>,
        >>::end(container);
        while ne_tree_const_iterator::<T, U>(begin, end) {
            let elem = __tree_const_iterator::<T, *mut U>::deref::<T>(&raw const begin);
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print::<T>(*elem, os);
            count = count.wrapping_add(1);
            __tree_const_iterator::<T, *mut U>::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_vector<T: Copy>(container: *const vector<T, allocator<T>>, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in
            rt::each(vector::<T, allocator<T>>::begin(container).__i, vector::<T, allocator<T>>::end(container).__i)
        {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print::<T>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn print_value_2<T: Copy, U: Copy>(container: *const T, os: *mut ostream)
    where
        T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            <T as Begin<*const T, *const *mut U>>::begin(container),
            <T as End<*const T, *const *mut U>>::end(container),
        ) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".as_ptr());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_ptr::<*mut U, U>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintValueWithValue<*const vector<T, allocator<T>>, vector<T, allocator<T>>> for ContainerPrinter
where
    ostream: Shl<T>,
{
    #[inline(always)]
    unsafe fn print_value(container: *const vector<T, allocator<T>>, os: *mut ostream) {
        ContainerPrinter::print_value_vector::<T>(container, os)
    }
}

/// Used to print a pointer that is neither a char pointer nor a member
/// pointer, when the user doesn't define PrintTo() for it.  (A member
/// variable pointer or member function pointer doesn't really point to
/// a location in the address space.  Their representation is
/// implementation-defined.  Therefore they will be printed as raw
/// bytes.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionPointerPrinter {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionPointerPrinter as PrintValue<unsafe fn(*mut Visitor, *const rt::c_void)>: print_value(p: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: *mut ostream) = Self::print_value);
#[cfg(feature = "unittests")]
rt::forward!(FunctionPointerPrinter as PrintValue<unsafe fn(*mut rt::c_void)>: print_value(p: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) = Self::print_value_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerPrinter {
    pub _empty: u8,
}

impl PointerPrinter {
    #[inline]
    pub unsafe fn print_value<T: Copy>(p: *mut T, os: *mut ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::shl_void(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn print_value_const<T: Copy>(p: *const T, os: *mut ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::shl_void(os, p as *const rt::c_void);
        }
    }
}

impl<T: Copy> PrintValueTestBodyElem<*mut T, T> for PointerPrinter {
    #[inline(always)]
    unsafe fn print_value(p: *mut T, os: *mut ostream) { PointerPrinter::print_value::<T>(p, os) }
}

impl<T: Copy> PrintValueTestBodyElem<*const T, T> for PointerPrinter {
    #[inline(always)]
    unsafe fn print_value(p: *const T, os: *mut ostream) { PointerPrinter::print_value_const::<T>(p, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamPrinter {
    pub _empty: u8,
}

impl StreamPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_5<T: Copy>(value: *const T, os: *mut ostream)
    where
        T: ToDerivedGCedPtr,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(os, <T as ToDerivedGCedPtr>::to_derived_g_ced_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_2<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
    where
        T: ToGCedPtr<U>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(os, <T as ToGCedPtr<U>>::to_g_ced_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_3<T: Copy>(value: T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <ostream as Shl<T>>::shl(os, value);
    }

    #[inline]
    pub unsafe fn print_value_7<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *mut ostream: PrintGcEpoch<T, U, V>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut ostream as PrintGcEpoch<T, U, V>>::print_gc_epoch(os, value);
    }

    #[inline]
    pub unsafe fn print_value<T: Copy>(value: T, os: *mut ostream)
    where
        *mut ostream: PrintOpcode<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut ostream as PrintOpcode<T>>::print_opcode(os, value);
    }

    #[inline]
    pub unsafe fn print_value_flags<T: Copy>(value: Flags<T, u32, u32>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_u32(os, value.to_u32());
    }

    #[inline]
    pub unsafe fn print_value_4<T: Copy, U: Copy>(value: T, os: *mut ostream)
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut ostream as PrintArrayType<T, U>>::print_array_type(os, value);
    }

    #[inline]
    pub unsafe fn print_value_t_node<T: Copy>(value: TNode<T>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(os, value.to_node_ptr() as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_tagged<T: Copy>(value: Tagged<T>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base.base));
    }

    #[inline]
    pub unsafe fn print_value_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base.base.base));
    }

    #[inline]
    pub unsafe fn print_value_9<T: Copy>(value: *const T, os: *mut ostream)
    where
        *mut ostream: PrintOpcode<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut ostream as PrintOpcode<T>>::print_opcode(os, *value);
    }

    #[inline]
    pub unsafe fn print_value_6<T: Copy>(value: *const T, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_type(os, value as *const Type);
    }

    #[inline]
    pub unsafe fn print_value_8(value: u32, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_10<T: Copy>(value: *const T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <ostream as Shl<T>>::shl(os, rt::load_volatile(value));
    }
}

#[cfg(feature = "unittests")]
pub trait ToDerivedGCedPtr: Sized {
    unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed;
}

pub trait ToGCedPtr<T>: Sized {
    unsafe fn to_g_ced_ptr(this: *const Self) -> *mut T;
}

pub trait PrintGcEpoch<T, TagType, UnderlyingType>: Sized {
    unsafe fn print_gc_epoch(stream: *mut ostream, alias: *const T) -> *mut ostream;
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> PrintValueWithValue<T, U> for StreamPrinter
where
    *mut ostream: PrintOpcode<T>,
{
    #[inline(always)]
    unsafe fn print_value(value: T, os: *mut ostream) { StreamPrinter::print_value::<T>(value, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertibleToIntegerPrinter {
    pub _empty: u8,
}

impl ConvertibleToIntegerPrinter {
    /// Since T has no << operator or PrintTo() but can be implicitly
    /// converted to intmax_t, we print it as an intmax_t.
    ///
    /// Most likely T is an enum type (either named or unnamed), in which
    /// case printing it as an integer is the desired behavior.  In case
    /// T is not an enum, printing it as an integer is the best we can do
    /// given that it has no user-defined printer.
    #[inline]
    pub unsafe fn print_value(value: isize, os: *mut ostream) { ostream::shl_isize(os, value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawBytesPrinter {
    pub _empty: u8,
}

impl RawBytesPrinter {
    /// SFINAE on `sizeof` to make sure we have a complete type.
    #[inline]
    pub unsafe fn print_value<T: Copy>(value: *const T, os: *mut ostream) {
        // Load bearing cast to void* to support iOS
        print_bytes_in_object_to(value as *const u8, size_of::<T>(), os);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait PrintValueWithValue<T, T_2>: Sized {
    unsafe fn print_value(value: T, os: *mut ostream);
}

pub trait PrintValue<T>: Sized {
    unsafe fn print_value(p: Option<T>, os: *mut ostream);
}

pub trait PrintValueTestBodyElem<T, T_2>: Sized {
    unsafe fn print_value(p: T, os: *mut ostream);
}

/// Select the best printer in the following order:
///  - Print containers (they have begin/end/etc).
///  - Print function pointers.
///  - Print object pointers.
///  - Print protocol buffers.
///  - Use the stream operator, if available.
///  - Print types convertible to intmax_t.
///  - Print types convertible to StringView, if available.
///  - Fallback to printing the raw bytes of the object.
pub unsafe fn print_with_fallback_ptr<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    PointerPrinter: PrintValueTestBodyElem<T, U>,
{
    <PointerPrinter as PrintValueTestBodyElem<T, U>>::print_value(value, os);
}

pub unsafe fn print_with_fallback<T: Copy>(value: *const T, os: *mut ostream) {
    RawBytesPrinter::print_value::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_with_fallback_6<T: Copy>(value: *const T, os: *mut ostream)
where
    T: ToDerivedGCedPtr,
{
    StreamPrinter::print_value_5::<T>(value, os);
}

pub unsafe fn print_with_fallback_3<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    T: ToGCedPtr<U>,
{
    StreamPrinter::print_value_2::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_4<T: Copy>(value: T, os: *mut ostream)
where
    ostream: Shl<T>,
{
    StreamPrinter::print_value_3::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_with_fallback_8<T: Copy>(value: *const T, os: *mut ostream)
where
    T: Begin<*const T, __wrap_iter<*const u8>> + End<*const T, __wrap_iter<*const u8>>,
{
    ContainerPrinter::print_value::<T>(value, os);
}

pub unsafe fn print_with_fallback_9<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
where
    *mut ostream: PrintGcEpoch<T, U, V>,
{
    StreamPrinter::print_value_7::<T, U, V>(value, os);
}

pub unsafe fn print_with_fallback_set<T: Copy, U: Copy>(
    value: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    os: *mut ostream,
) where
    set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>
        + End<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>,
    U: GetValue<T>,
    ostream: Shl<T>,
{
    ContainerPrinter::print_value_set::<T, U>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_with_fallback_2<T: Copy, U: Copy, T_2: Copy>(value: T, os: *mut ostream)
where
    U: PrintValueWithValue<T, T_2>,
{
    <U as PrintValueWithValue<T, T_2>>::print_value(value, os);
}

pub unsafe fn print_with_fallback_flags<T: Copy>(value: Flags<T, u32, u32>, os: *mut ostream) {
    StreamPrinter::print_value_flags::<T>(value, os);
}

pub unsafe fn print_with_fallback_5<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    *mut ostream: PrintArrayType<T, U>,
{
    StreamPrinter::print_value_4::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_t_node<T: Copy>(value: TNode<T>, os: *mut ostream) {
    StreamPrinter::print_value_t_node::<T>(value, os);
}

pub unsafe fn print_with_fallback_tagged<T: Copy>(value: Tagged<T>, os: *mut ostream) {
    StreamPrinter::print_value_tagged::<T>(value, os);
}

pub unsafe fn print_with_fallback_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, os: *mut ostream) {
    StreamPrinter::print_value_read_only::<T>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_with_fallback_10<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
{
    ContainerPrinter::print_value_2::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_12<T: Copy>(value: *const T, os: *mut ostream)
where
    *mut ostream: PrintOpcode<T>,
{
    StreamPrinter::print_value_9::<T>(value, os);
}

pub unsafe fn print_with_fallback_7<T: Copy>(value: *const T, os: *mut ostream) {
    StreamPrinter::print_value_6::<T>(value, os);
}

pub unsafe fn print_with_fallback_11(value: u32, os: *mut ostream) { StreamPrinter::print_value_8(value, os); }

pub unsafe fn print_with_fallback_fn<T: Copy>(value: Option<T>, os: *mut ostream)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    <FunctionPointerPrinter as PrintValue<T>>::print_value(value, os);
}

pub unsafe fn print_with_fallback_13<T: Copy>(value: *const T, os: *mut ostream)
where
    ostream: Shl<T>,
{
    StreamPrinter::print_value_10::<T>(value, os);
}

#[cfg(feature = "unittests")]
rt::forward!(*const *mut Foo as PrintWithFallback<*mut Foo>: print_with_fallback(value: Self, os: *mut ostream) = print_with_fallback_foo);
#[cfg(feature = "unittests")]
rt::forward!(*const [GCInfo; 0] as PrintWithFallback<[GCInfo; 0]>: print_with_fallback(value: Self, os: *mut ostream) = print_with_fallback_gc_info);
#[cfg(feature = "unittests")]
rt::forward!(StackSlot as PrintWithFallback<StackSlot>: print_with_fallback(value: Self, os: *mut ostream) = print_with_fallback_stack_slot);

// FormatForComparison<ToPrint, OtherOperand>::Format(value) formats a
// value of type ToPrint that is an operand of a comparison assertion
// (e.g. ASSERT_EQ).  OtherOperand is the type of the other operand in
// the comparison, and is used to help determine the best way to
// format the value.  In particular, when the value is a C string
// (char pointer) and the other operand is an STL string object, we
// want to format the C string as a string, since we know it is
// compared by value with the string object.  If the value is a char
// pointer but the other operand is not an STL string object, we don't
// know whether the pointer is supposed to point to a NUL-terminated
// string, and thus want to print it as a pointer to be safe.
//
// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

#[cfg(not(feature = "libv8.so"))]
/// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl FormatForComparison {
    #[inline]
    pub unsafe fn format<ToPrint: Copy, T: Copy>(ret: *mut string, value: *const ToPrint)
    where
        PointerPrinter: PrintValueTestBodyElem<ToPrint, T>,
    {
        print_to_string_ptr::<ToPrint, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_3<ToPrint: Copy>(ret: *mut string, value: *const ToPrint) {
        print_to_string_4::<ToPrint>(ret, value);
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_bool(ret: *mut string, value: *const bool) { print_to_string_bool(ret, value); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_i8(ret: *mut string, value: *const i8) { print_to_string_i8(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_str(ret: *mut string, value: *const *const u8) { print_to_string_str(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_void_2(ret: *mut string, value: *const *const rt::c_void) { print_to_string_void(ret, value); }

    #[inline]
    pub unsafe fn format_4<ToPrint: Copy, T: Copy>(ret: *mut string, value: *const ToPrint)
    where
        T: Print<ToPrint>,
    {
        print_to_string_3::<ToPrint, UniversalTersePrinter, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_2<T: Copy>(ret: *mut string, value: T)
    where
        *mut string: PrintToString<T>,
    {
        <*mut string as PrintToString<T>>::print_to_string(ret, value);
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_f64(ret: *mut string, value: *const f64) { print_to_string_f64(ret, value); }

    #[inline]
    pub unsafe fn format_5<ToPrint: Copy>(ret: *mut string, value: *const ToPrint)
    where
        ostream: Shl<ToPrint>,
    {
        print_to_string_2::<ToPrint>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_i8_2(ret: *mut string, value: *const i8) { gtest_printers::print_to_string_i8(ret, value); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_mutrtcvoid(ret: *mut string, value: *const *mut rt::c_void) {
        print_to_string_mutrtcvoid(ret, value);
    }

    #[inline]
    pub unsafe fn format_optional<T: Copy>(ret: *mut string, value: *const optional<T>)
    where
        ostream: Shl<T>,
    {
        print_to_string_optional::<T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_6<ToPrint: Copy, T: Copy, U: Copy>(ret: *mut string, value: *const ToPrint)
    where
        *const ToPrint: PrintToWithPtr<T, U>,
    {
        print_to_string_5::<ToPrint, T, U>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_string_view(ret: *mut string, value: *const string_view) {
        print_to_string_string_view(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_u8_ptr(ret: *mut string, value: *const *mut u8) { print_to_string_u8_ptr(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_u8(ret: *mut string, value: *const u8) { print_to_string_u8(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_stack_slot(ret: *mut string, value: *const StackSlot) {
        print_to_string_stack_slot(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_object(ret: *mut string, value: *const TaggedObject) { print_to_string_object(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_smi(ret: *mut string, value: *const TaggedSmi) { print_to_string_smi(ret, value); }

    #[inline]
    pub unsafe fn format_7(ret: *mut string, value: *const u32) { print_to_string_8(ret, value); }

    #[inline]
    pub unsafe fn format_fn<T: Copy>(ret: *mut string, value: *const Option<T>)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        print_to_string_fn::<T>(ret, value);
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_void(ret: *mut string, value: *const *mut rt::c_void) {
        crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::print_to_string_void(ret, value);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait PrintToString<T>: Sized {
    unsafe fn print_to_string(ret: *mut string, value: T);
}

#[cfg(not(feature = "libv8.so"))]
impl<ToPrint: Copy, T: Copy> Format<*const ToPrint, T> for FormatForComparison
where
    PointerPrinter: PrintValueTestBodyElem<ToPrint, T>,
{
    #[inline(always)]
    unsafe fn format(ret: *mut string, value: *const ToPrint) { FormatForComparison::format::<ToPrint, T>(ret, value) }
}

/// Array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonArray<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(ToPrint, OtherOperand)>,
}

impl<const N: usize, OtherOperand: Copy> FormatForComparisonArray<[i8; N], OtherOperand> {
    #[inline]
    pub unsafe fn format<T: Copy>(ret: *mut string, value: *const i8)
    where
        T: Format<*const i8, ()>,
    {
        <T as Format<*const i8, ()>>::format(ret, value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<OtherOperand: Copy> FormatForComparisonArray<[i32; 3], OtherOperand> {
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *const i32) {
        FormatForComparison::format::<*const i32, i32>(ret, &raw const value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize, OtherOperand: Copy> FormatForComparisonArray<[u8; N], OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *const u8) { FormatForComparison::format_str(ret, &raw const value); }
}

pub trait Format<T, U>: Sized {
    unsafe fn format(ret: *mut string, value: T);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonPtrI8<OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<OtherOperand>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> Format<*mut i8, ()> for FormatForComparisonPtrI8<*mut T> {
    #[inline(always)]
    unsafe fn format(ret: *mut string, value: *mut i8) { FormatForComparisonPtrI8::<*mut T>::format(ret, value) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonPtrI8<*mut T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *mut i8) { print_to_string_void(ret, &(value as *const rt::c_void)); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonPtr<OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<OtherOperand>,
}

#[cfg(feature = "unittests")]
impl<OtherOperand: Copy> Format<*const i8, ()> for FormatForComparisonPtr<OtherOperand> {
    #[inline(always)]
    unsafe fn format(ret: *mut string, value: *const i8) { FormatForComparisonPtr::<OtherOperand>::format(ret, value) }
}

#[cfg(not(feature = "libv8.so"))]
impl<OtherOperand: Copy> FormatForComparisonPtr<OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *const i8) {
        print_to_string_void(ret, &(value as *const rt::c_void));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonI8 {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
rt::forward!(FormatForComparisonI8 as Format<*mut i8, ()>: format(ret: *mut string, value: *mut i8) = Self::format);

#[cfg(not(feature = "libv8.so"))]
impl FormatForComparisonI8 {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *mut i8) { print_to_string_i8_ptr(ret, &raw const value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonStr {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
rt::forward!(FormatForComparisonStr as Format<*const i8, ()>: format(ret: *mut string, value: *const i8) = Self::format);

#[cfg(not(feature = "libv8.so"))]
impl FormatForComparisonStr {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut string, value: *const i8) {
        print_to_string_3::<*const i8, UniversalTersePrinterStr, ()>(ret, &raw const value);
    }
}

/// Formats a comparison assertion (e.g. ASSERT_EQ, EXPECT_LT, and etc)
/// operand to be used in a failure message.  The type (but not value)
/// of the other operand may affect the format.  This allows us to
/// print a char* as a raw pointer when it is compared against another
/// char* or void*, and print it as a C string when it is compared
/// against an std::string object, for example.
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn format_for_comparison_failure_message<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut string,
    value: T,
    p2: U,
) where
    V: Format<T, W>,
{
    <V as Format<T, W>>::format(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_5<T1: Copy, T2: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) {
    FormatForComparison::format_3::<T1>(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_bool<T2: Copy>(
    ret: *mut string,
    value: *const bool,
    p2: *const T2,
) {
    FormatForComparison::format_bool(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_i8_2<T2: Copy>(ret: *mut string, value: *const i8, p2: *const T2) {
    FormatForComparison::format_i8(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_i8_array<const N: usize, T2: Copy, T: Copy>(
    ret: *mut string,
    value: *const [i8; N],
    p2: *const T2,
) where
    T: Format<*const i8, ()>,
{
    FormatForComparisonArray::<[i8; N], T2>::format::<T>(ret, value as *const i8);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_str<T2: Copy>(
    ret: *mut string,
    value: *const *const u8,
    p2: *const T2,
) {
    FormatForComparison::format_str(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_void_2<T2: Copy>(
    ret: *mut string,
    value: *const *const rt::c_void,
    p2: *const T2,
) {
    FormatForComparison::format_void_2(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_2<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    T: Print<T1>,
{
    FormatForComparison::format_4::<T1, T>(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_3<T: Copy, U: Copy>(ret: *mut string, value: T, p2: U)
where
    *mut string: PrintToString<T>,
{
    FormatForComparison::format_2::<T>(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_f64<T2: Copy>(ret: *mut string, value: *const f64, p2: *const T2) {
    FormatForComparison::format_f64(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_4<T1: Copy, T2: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    ostream: Shl<T1>,
{
    FormatForComparison::format_5::<T1>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_i32<T2: Copy>(
    ret: *mut string,
    value: *const [i32; 3],
    p2: *const T2,
) {
    FormatForComparisonArray::<[i32; 3], T2>::format(ret, value as *const i32);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_i8<T2: Copy>(ret: *mut string, value: *const i8, p2: *const T2) {
    FormatForComparison::format_i8_2(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_mutrtcvoid<T2: Copy>(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const T2,
) {
    FormatForComparison::format_mutrtcvoid(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_optional<T: Copy, U: Copy>(
    ret: *mut string,
    value: *const optional<T>,
    p2: U,
) where
    ostream: Shl<T>,
{
    FormatForComparison::format_optional::<T>(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_6<T1: Copy, T2: Copy, T: Copy, U: Copy>(
    ret: *mut string,
    value: *const T1,
    p2: *const T2,
) where
    *const T1: PrintToWithPtr<T, U>,
{
    FormatForComparison::format_6::<T1, T, U>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_string_view<T2: Copy>(
    ret: *mut string,
    value: *const string_view,
    p2: *const T2,
) {
    FormatForComparison::format_string_view(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8_ptr<T2: Copy>(
    ret: *mut string,
    value: *const *mut u8,
    p2: *const T2,
) {
    FormatForComparison::format_u8_ptr(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8<T2: Copy>(ret: *mut string, value: *const u8, p2: *const T2) {
    FormatForComparison::format_u8(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8_array<const N: usize, T2: Copy>(
    ret: *mut string,
    value: *const [u8; N],
    p2: *const T2,
) {
    FormatForComparisonArray::<[u8; N], T2>::format(ret, value as *const u8);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_stack_slot<T2: Copy>(
    ret: *mut string,
    value: *const StackSlot,
    p2: *const T2,
) {
    FormatForComparison::format_stack_slot(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_object<T2: Copy>(
    ret: *mut string,
    value: *const TaggedObject,
    p2: *const T2,
) {
    FormatForComparison::format_object(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_smi<T2: Copy>(
    ret: *mut string,
    value: *const TaggedSmi,
    p2: *const T2,
) {
    FormatForComparison::format_smi(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_7<T2: Copy>(ret: *mut string, value: *const u32, p2: *const T2) {
    FormatForComparison::format_7(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_fn<T: Copy, U: Copy>(
    ret: *mut string,
    value: *const Option<T>,
    p2: U,
) where
    FunctionPointerPrinter: PrintValue<T>,
{
    FormatForComparison::format_fn::<T>(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_void<T2: Copy>(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const T2,
) {
    FormatForComparison::format_void(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const *mut *mut T, *const *mut U, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut *mut T, p2: *const *mut U) {
        format_for_comparison_failure_message::<*const *mut *mut T, *const *mut U, FormatForComparison, *mut T>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    FormatForComparisonFailureMessage<*const *mut DoublyThreadedListTestBasicTestTestTestBodyElem, *const *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
        p2: *const *mut T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            *const *mut T,
            FormatForComparison,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut DoublyThreadedListTestIteratorTestTestTestBodyElem, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut DoublyThreadedListTestIteratorTestTestTestBodyElem, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut DoublyThreadedListTestIteratorTestTestTestBodyElem, *const *mut rt::c_void, FormatForComparison, DoublyThreadedListTestIteratorTestTestTestBodyElem>);

#[cfg(feature = "unittests")]
impl FormatForComparisonFailureMessage<*const *mut LargeNormalObject, *const *mut rt::c_void, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut LargeNormalObject,
        p2: *const *mut rt::c_void,
    ) {
        format_for_comparison_failure_message::<
            *const *mut LargeNormalObject,
            *const *mut rt::c_void,
            FormatForComparison,
            LargeNormalObject,
        >(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*mut i8, *const T, U> for *mut string
where
    U: Format<*mut i8, ()>,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *mut i8, p2: *const T) {
        format_for_comparison_failure_message::<*mut i8, *const T, U, ()>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const i8, *const [i8; 1], ()>: format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const [i8; 1]) = format_for_comparison_failure_message::<*const i8, *const [i8; 1], FormatForComparisonPtr<[i8; 1]>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const i8, *const *const i8, ()>: format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const *const i8) = format_for_comparison_failure_message::<*const i8, *const *const i8, FormatForComparisonPtr<*const i8>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const i8, *const string, ()>: format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const string) = format_for_comparison_failure_message::<*const i8, *const string, FormatForComparisonStr, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const i8, *const string_view, ()>: format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const string_view) = format_for_comparison_failure_message::<*const i8, *const string_view, FormatForComparisonPtr<string_view>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const GCed, *const *const GCed, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const GCed, p2: *const *const GCed) = format_for_comparison_failure_message::<*const *const GCed, *const *const GCed, FormatForComparison, GCed>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const persistent_family_unittest::GCed, *const *mut persistent_family_unittest::GCed, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const persistent_family_unittest::GCed, p2: *const *mut persistent_family_unittest::GCed) = format_for_comparison_failure_message::<*const *const persistent_family_unittest::GCed, *const *mut persistent_family_unittest::GCed, FormatForComparison, persistent_family_unittest::GCed>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const BaseSpace, *const *mut BaseSpace, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const BaseSpace, p2: *const *mut BaseSpace) = format_for_comparison_failure_message::<*const *const BaseSpace, *const *mut BaseSpace, FormatForComparison, BaseSpace>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const HeapObjectHeader, *const *const HeapObjectHeader, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const HeapObjectHeader, p2: *const *const HeapObjectHeader) = format_for_comparison_failure_message::<*const *const HeapObjectHeader, *const *const HeapObjectHeader, FormatForComparison, HeapObjectHeader>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const i32, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const i32, p2: *const T) {
        format_for_comparison_failure_message::<*const *const i32, *const T, FormatForComparison, i32>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const SnapshotSourceScopeData, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *const SnapshotSourceScopeData,
        p2: *const T,
    ) {
        format_for_comparison_failure_message::<
            *const *const SnapshotSourceScopeData,
            *const T,
            FormatForComparison,
            SnapshotSourceScopeData,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const VariableDefinition, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const VariableDefinition, p2: *const T) {
        format_for_comparison_failure_message::<
            *const *const VariableDefinition,
            *const T,
            FormatForComparison,
            VariableDefinition,
        >(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const HeapEntry, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const HeapEntry, p2: *const T) {
        format_for_comparison_failure_message::<*const *const HeapEntry, *const T, FormatForComparison, HeapEntry>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const HeapGraphEdge, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const HeapGraphEdge, p2: *const T) {
        format_for_comparison_failure_message::<*const *const HeapGraphEdge, *const T, FormatForComparison, HeapGraphEdge>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const MemoryChunk, *const *mut MemoryChunk, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const MemoryChunk, p2: *const *mut MemoryChunk) = format_for_comparison_failure_message::<*const *const MemoryChunk, *const *mut MemoryChunk, FormatForComparison, MemoryChunk>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const Instruction, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const Instruction, p2: *const T) {
        format_for_comparison_failure_message::<*const *const Instruction, *const T, FormatForComparison, Instruction>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const Operator, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const Operator, p2: *const T) {
        format_for_comparison_failure_message::<*const *const Operator, *const T, FormatForComparison, Operator>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ParallelMove, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ParallelMove, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ParallelMove, *const *mut rt::c_void, FormatForComparison, ParallelMove>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const ChangeOp, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const ChangeOp, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *const ChangeOp, *const *mut T, FormatForComparison, ChangeOp>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ComparisonOp, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ComparisonOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ComparisonOp, *const *mut rt::c_void, FormatForComparison, ComparisonOp>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ConstantOp, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ConstantOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ConstantOp, *const *mut rt::c_void, FormatForComparison, ConstantOp>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *const LoadOp, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const LoadOp, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *const LoadOp, *const *mut T, FormatForComparison, LoadOp>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ReturnOp, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ReturnOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ReturnOp, *const *mut rt::c_void, FormatForComparison, ReturnOp>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const SelectOp, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const SelectOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const SelectOp, *const *mut rt::c_void, FormatForComparison, SelectOp>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const ShiftOp, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const ShiftOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const ShiftOp, *const *mut rt::c_void, FormatForComparison, ShiftOp>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *const StructGetOp, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *const StructGetOp, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *const StructGetOp, *const *mut rt::c_void, FormatForComparison, StructGetOp>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut CompactableGCed, *const BasicMemberCompactableGCed, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut CompactableGCed, p2: *const BasicMemberCompactableGCed) = format_for_comparison_failure_message::<*const *mut CompactableGCed, *const BasicMemberCompactableGCed, FormatForComparison, CompactableGCed>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut member_unittest::DerivedGCed, *const *mut GCed, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut member_unittest::DerivedGCed, p2: *const *mut GCed) = format_for_comparison_failure_message::<*const *mut member_unittest::DerivedGCed, *const *mut GCed, FormatForComparison, member_unittest::DerivedGCed>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut DerivedGCed, *const *mut persistent_family_unittest::GCed, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut DerivedGCed, p2: *const *mut persistent_family_unittest::GCed) = format_for_comparison_failure_message::<*const *mut DerivedGCed, *const *mut persistent_family_unittest::GCed, FormatForComparison, DerivedGCed>);

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut persistent_family_unittest::GCed, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut persistent_family_unittest::GCed,
        p2: T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut persistent_family_unittest::GCed,
            T,
            FormatForComparison,
            persistent_family_unittest::GCed,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut visitor_unittest::GCed, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut visitor_unittest::GCed,
        p2: *const T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut visitor_unittest::GCed,
            *const T,
            FormatForComparison,
            visitor_unittest::GCed,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut garbage_collected_unittest::GCed, *const *const rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut garbage_collected_unittest::GCed, p2: *const *const rt::c_void) = format_for_comparison_failure_message::<*const *mut garbage_collected_unittest::GCed, *const *const rt::c_void, FormatForComparison, garbage_collected_unittest::GCed>);

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut GCed, T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut GCed, p2: T) {
        format_for_comparison_failure_message::<*const *mut GCed, T, FormatForComparison, GCed>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut ephemeron_pair_unittest::GCed, *const *mut ephemeron_pair_unittest::GCed, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut ephemeron_pair_unittest::GCed, p2: *const *mut ephemeron_pair_unittest::GCed) = format_for_comparison_failure_message::<*const *mut ephemeron_pair_unittest::GCed, *const *mut ephemeron_pair_unittest::GCed, FormatForComparison, ephemeron_pair_unittest::GCed>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut marker_unittest::GCed, SentinelPointer, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut marker_unittest::GCed, p2: SentinelPointer) = format_for_comparison_failure_message::<*const *mut marker_unittest::GCed, SentinelPointer, FormatForComparison, marker_unittest::GCed>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut concurrent_marking_unittest::GCed, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut concurrent_marking_unittest::GCed, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut concurrent_marking_unittest::GCed, *const *mut rt::c_void, FormatForComparison, concurrent_marking_unittest::GCed>);

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    FormatForComparisonFailureMessage<*const *mut sweeper_unittest::GCed<N>, *const *mut T, ()> for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut sweeper_unittest::GCed<N>,
        p2: *const *mut T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut sweeper_unittest::GCed<N>,
            *const *mut T,
            FormatForComparison,
            sweeper_unittest::GCed<N>,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut GCedMixin, *const *mut GCedMixin, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut GCedMixin, p2: *const *mut GCedMixin) = format_for_comparison_failure_message::<*const *mut GCedMixin, *const *mut GCedMixin, FormatForComparison, GCedMixin>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut GCedMixinApplication, *const *const rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut GCedMixinApplication, p2: *const *const rt::c_void) = format_for_comparison_failure_message::<*const *mut GCedMixinApplication, *const *const rt::c_void, FormatForComparison, GCedMixinApplication>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut GCedWithMixin, *const *const rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut GCedWithMixin, p2: *const *const rt::c_void) = format_for_comparison_failure_message::<*const *mut GCedWithMixin, *const *const rt::c_void, FormatForComparison, GCedWithMixin>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut object_size_trait_unittest::GCedWithMixin, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut object_size_trait_unittest::GCedWithMixin, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut object_size_trait_unittest::GCedWithMixin, *const *mut rt::c_void, FormatForComparison, object_size_trait_unittest::GCedWithMixin>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LargeObjectCheckingPayloadForZeroMemory, *const *mut LargeObjectCheckingPayloadForZeroMemory, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LargeObjectCheckingPayloadForZeroMemory, p2: *const *mut LargeObjectCheckingPayloadForZeroMemory) = format_for_comparison_failure_message::<*const *mut LargeObjectCheckingPayloadForZeroMemory, *const *mut LargeObjectCheckingPayloadForZeroMemory, FormatForComparison, LargeObjectCheckingPayloadForZeroMemory>);

#[cfg(feature = "unittests")]
impl FormatForComparisonFailureMessage<*const *mut LargeSampledObject, *const *mut rt::c_void, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut LargeSampledObject,
        p2: *const *mut rt::c_void,
    ) {
        format_for_comparison_failure_message::<
            *const *mut LargeSampledObject,
            *const *mut rt::c_void,
            FormatForComparison,
            LargeSampledObject,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Mixin, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Mixin, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut Mixin, *const *mut rt::c_void, FormatForComparison, Mixin>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut PointsBack, *const *mut PointsBack, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut PointsBack, p2: *const *mut PointsBack) = format_for_comparison_failure_message::<*const *mut PointsBack, *const *mut PointsBack, FormatForComparison, PointsBack>);

#[cfg(feature = "unittests")]
impl FormatForComparisonFailureMessage<*const *mut SampledObject, *const *mut rt::c_void, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut SampledObject,
        p2: *const *mut rt::c_void,
    ) {
        format_for_comparison_failure_message::<
            *const *mut SampledObject,
            *const *mut rt::c_void,
            FormatForComparison,
            SampledObject,
        >(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut SuperClass, *const *mut SuperClass, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut SuperClass, p2: *const *mut SuperClass) = format_for_comparison_failure_message::<*const *mut SuperClass, *const *mut SuperClass, FormatForComparison, SuperClass>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut TraceableGCed, *const *const rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut TraceableGCed, p2: *const *const rt::c_void) = format_for_comparison_failure_message::<*const *mut TraceableGCed, *const *const rt::c_void, FormatForComparison, TraceableGCed>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut BasePage, *const *mut BasePage, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut BasePage, p2: *const *mut BasePage) = format_for_comparison_failure_message::<*const *mut BasePage, *const *mut BasePage, FormatForComparison, BasePage>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut BaseSpace, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut BaseSpace, p2: *const T) {
        format_for_comparison_failure_message::<*const *mut BaseSpace, *const T, FormatForComparison, BaseSpace>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapBase, *const *mut HeapBase, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapBase, p2: *const *mut HeapBase) = format_for_comparison_failure_message::<*const *mut HeapBase, *const *mut HeapBase, FormatForComparison, HeapBase>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapObjectHeader, *const *mut HeapObjectHeader, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapObjectHeader, p2: *const *mut HeapObjectHeader) = format_for_comparison_failure_message::<*const *mut HeapObjectHeader, *const *mut HeapObjectHeader, FormatForComparison, HeapObjectHeader>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LargePage, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LargePage, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut LargePage, *const *mut rt::c_void, FormatForComparison, LargePage>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut NormalPage, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut NormalPage, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut NormalPage, *const *mut rt::c_void, FormatForComparison, NormalPage>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut PageMemoryRegion, *const *mut PageMemoryRegion, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut PageMemoryRegion, p2: *const *mut PageMemoryRegion) = format_for_comparison_failure_message::<*const *mut PageMemoryRegion, *const *mut PageMemoryRegion, FormatForComparison, PageMemoryRegion>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut RawHeap, *const *mut RawHeap, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut RawHeap, p2: *const *mut RawHeap) = format_for_comparison_failure_message::<*const *mut RawHeap, *const *mut RawHeap, FormatForComparison, RawHeap>);
#[cfg(feature = "testing")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut SomeObject, *const *mut SomeObject, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut SomeObject, p2: *const *mut SomeObject) = format_for_comparison_failure_message::<*const *mut SomeObject, *const *mut SomeObject, FormatForComparison, SomeObject>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut i32, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut i32, p2: *const T) {
        format_for_comparison_failure_message::<*const *mut i32, *const T, FormatForComparison, i32>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut string, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Self, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut string, *const *mut T, FormatForComparison, string>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut usize, *const *mut usize, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut usize, p2: *const *mut usize) = format_for_comparison_failure_message::<*const *mut usize, *const *mut usize, FormatForComparison, usize>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Task, *const *mut Task, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Task, p2: *const *mut Task) = format_for_comparison_failure_message::<*const *mut Task, *const *mut Task, FormatForComparison, Task>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut NonTrivial, *const *mut NonTrivial, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut NonTrivial, p2: *const *mut NonTrivial) = format_for_comparison_failure_message::<*const *mut NonTrivial, *const *mut NonTrivial, FormatForComparison, NonTrivial>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut AtomicValue<*mut rt::c_void>, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut AtomicValue<*mut rt::c_void>, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut AtomicValue<*mut rt::c_void>, *const *mut rt::c_void, FormatForComparison, AtomicValue<*mut rt::c_void>>);

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut ThreadedListTestNode, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut ThreadedListTestNode,
        p2: *const *mut T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut ThreadedListTestNode,
            *const *mut T,
            FormatForComparison,
            ThreadedListTestNode,
        >(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut BitVector, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut BitVector, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut BitVector, *const *mut T, FormatForComparison, BitVector>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut unified_heap_snapshot_unittest::CompactableGCed, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut unified_heap_snapshot_unittest::CompactableGCed, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut unified_heap_snapshot_unittest::CompactableGCed, *const *mut rt::c_void, FormatForComparison, unified_heap_snapshot_unittest::CompactableGCed>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapEntry, *const *const HeapEntry, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapEntry, p2: *const *const HeapEntry) = format_for_comparison_failure_message::<*const *mut HeapEntry, *const *const HeapEntry, FormatForComparison, HeapEntry>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut HeapSnapshot, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut HeapSnapshot, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut HeapSnapshot, *const *mut rt::c_void, FormatForComparison, HeapSnapshot>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut large_page::LargePage, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut large_page::LargePage, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut large_page::LargePage, *const *mut rt::c_void, FormatForComparison, large_page::LargePage>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut MemoryChunk, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut MemoryChunk, p2: *const T) {
        format_for_comparison_failure_message::<*const *mut MemoryChunk, *const T, FormatForComparison, MemoryChunk>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut MicrotaskQueue, *const *mut MicrotaskQueue, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut MicrotaskQueue, p2: *const *mut MicrotaskQueue) = format_for_comparison_failure_message::<*const *mut MicrotaskQueue, *const *mut MicrotaskQueue, FormatForComparison, MicrotaskQueue>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut MutablePage, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut MutablePage, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut MutablePage, *const *mut T, FormatForComparison, MutablePage>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut normal_page::NormalPage, *const *mut T, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const *mut normal_page::NormalPage,
        p2: *const *mut T,
    ) {
        format_for_comparison_failure_message::<
            *const *mut normal_page::NormalPage,
            *const *mut T,
            FormatForComparison,
            normal_page::NormalPage,
        >(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut OldLargeObjectSpace, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut OldLargeObjectSpace, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut OldLargeObjectSpace, *const *mut rt::c_void, FormatForComparison, OldLargeObjectSpace>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut OldSpace, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut OldSpace, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut OldSpace, *const *mut rt::c_void, FormatForComparison, OldSpace>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut BasicBlock, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut BasicBlock, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut BasicBlock, *const *mut T, FormatForComparison, BasicBlock>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut CallDescriptor, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut CallDescriptor, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut CallDescriptor, *const *mut rt::c_void, FormatForComparison, CallDescriptor>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut LiveRange, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut LiveRange, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut LiveRange, *const *mut T, FormatForComparison, LiveRange>(
            ret, value, p2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LoopTreeLoop, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LoopTreeLoop, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut LoopTreeLoop, *const *mut rt::c_void, FormatForComparison, LoopTreeLoop>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut Node, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut Node, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut Node, *const *mut T, FormatForComparison, Node>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut TestOperator, *const *const Operator, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut TestOperator, p2: *const *const Operator) = format_for_comparison_failure_message::<*const *mut TestOperator, *const *const Operator, FormatForComparison, TestOperator>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut Operation, *const *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut Operation, p2: *const *const T) {
        format_for_comparison_failure_message::<*const *mut Operation, *const *const T, FormatForComparison, Operation>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut TestChunk, *const *mut TestChunk, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut TestChunk, p2: *const *mut TestChunk) = format_for_comparison_failure_message::<*const *mut TestChunk, *const *mut TestChunk, FormatForComparison, TestChunk>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut AllocationBlock, *const *mut AllocationBlock, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut AllocationBlock, p2: *const *mut AllocationBlock) = format_for_comparison_failure_message::<*const *mut AllocationBlock, *const *mut AllocationBlock, FormatForComparison, AllocationBlock>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut maglev_basic_block::BasicBlock, *const *mut maglev_basic_block::BasicBlock, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut maglev_basic_block::BasicBlock, p2: *const *mut maglev_basic_block::BasicBlock) = format_for_comparison_failure_message::<*const *mut maglev_basic_block::BasicBlock, *const *mut maglev_basic_block::BasicBlock, FormatForComparison, maglev_basic_block::BasicBlock>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Float64Add, *const *mut Float64Add, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Float64Add, p2: *const *mut Float64Add) = format_for_comparison_failure_message::<*const *mut Float64Add, *const *mut Float64Add, FormatForComparison, Float64Add>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut LoadDataViewByteLength, *const *mut LoadDataViewByteLength, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut LoadDataViewByteLength, p2: *const *mut LoadDataViewByteLength) = format_for_comparison_failure_message::<*const *mut LoadDataViewByteLength, *const *mut LoadDataViewByteLength, FormatForComparison, LoadDataViewByteLength>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut regexp_nodes::Node, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut regexp_nodes::Node, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut regexp_nodes::Node, *const *mut rt::c_void, FormatForComparison, regexp_nodes::Node>);
#[cfg(feature = "wasm_api_tests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Instance, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Instance, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut Instance, *const *mut rt::c_void, FormatForComparison, Instance>);
#[cfg(feature = "wasm_api_tests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const *mut Module, *const *mut rt::c_void, ()>: format_for_comparison_failure_message(ret: Self, value: *const *mut Module, p2: *const *mut rt::c_void) = format_for_comparison_failure_message::<*const *mut Module, *const *mut rt::c_void, FormatForComparison, Module>);

#[cfg(feature = "wasm_api_tests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut Ref, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut Ref, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut Ref, *const *mut T, FormatForComparison, Ref>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "wasm_api_tests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const *mut Trap, *const *mut T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut Trap, p2: *const *mut T) {
        format_for_comparison_failure_message::<*const *mut Trap, *const *mut T, FormatForComparison, Trap>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "testing")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const bool, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const bool, p2: *const T2) {
        format_for_comparison_failure_message_bool::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const i8, *const i8, ()>: format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const i8) = format_for_comparison_failure_message_i8_2::<i8>);
#[cfg(feature = "testing")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const i8, *const i32, ()>: format_for_comparison_failure_message(ret: Self, value: *const i8, p2: *const i32) = format_for_comparison_failure_message_i8_2::<i32>);

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize, T2: Copy, T: Copy> FormatForComparisonFailureMessageI8<i8, N, T2, [i8; N], T> for *mut string
where
    T: Format<*const i8, ()>,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const [i8; N], p2: *const T2) {
        format_for_comparison_failure_message_i8_array::<N, T2, T>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const *const rt::c_void, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *const rt::c_void, p2: *const T2) {
        format_for_comparison_failure_message_void_2::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const DetailLevel, *const DetailLevel, ()>: format_for_comparison_failure_message(ret: Self, value: *const DetailLevel, p2: *const DetailLevel) = format_for_comparison_failure_message_2::<DetailLevel, DetailLevel, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const nullopt_t, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const nullopt_t, p2: *const T) {
        format_for_comparison_failure_message_2::<nullopt_t, T, UniversalPrinterNulloptT>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const PromiseState, *const PromiseState, ()>: format_for_comparison_failure_message(ret: Self, value: *const PromiseState, p2: *const PromiseState) = format_for_comparison_failure_message_2::<PromiseState, PromiseState, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const SourceLocation, *const bool, ()>: format_for_comparison_failure_message(ret: Self, value: *const SourceLocation, p2: *const bool) = format_for_comparison_failure_message_2::<SourceLocation, bool, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const Flag1, *const i32, ()>: format_for_comparison_failure_message(ret: Self, value: *const Flag1, p2: *const i32) = format_for_comparison_failure_message_2::<Flag1, i32, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const TestFlag, *const TestFlag, ()>: format_for_comparison_failure_message(ret: Self, value: *const TestFlag, p2: *const TestFlag) = format_for_comparison_failure_message_2::<TestFlag, TestFlag, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const Option_, *const i32, ()>: format_for_comparison_failure_message(ret: Self, value: *const Option_, p2: *const i32) = format_for_comparison_failure_message_2::<Option_, i32, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const AddressRegion, *const AddressRegion, ()>: format_for_comparison_failure_message(ret: Self, value: *const AddressRegion, p2: *const AddressRegion) = format_for_comparison_failure_message_2::<AddressRegion, AddressRegion, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy> FormatForComparisonFailureMessage<*const Flags<T, U, U>, *const V, ()> for *mut string
where
    Flags<T, U, U>: PrintTo,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Flags<T, U, U>, p2: *const V) {
        format_for_comparison_failure_message_2::<Flags<T, U, U>, V, UniversalPrinter>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const AllocationSpace, *const AllocationSpace, ()>: format_for_comparison_failure_message(ret: Self, value: *const AllocationSpace, p2: *const AllocationSpace) = format_for_comparison_failure_message_2::<AllocationSpace, AllocationSpace, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const AtomicMemoryOrder, *const AtomicMemoryOrder, ()>: format_for_comparison_failure_message(ret: Self, value: *const AtomicMemoryOrder, p2: *const AtomicMemoryOrder) = format_for_comparison_failure_message_2::<AtomicMemoryOrder, AtomicMemoryOrder, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const BranchHint, *const BranchHint, ()>: format_for_comparison_failure_message(ret: Self, value: *const BranchHint, p2: *const BranchHint) = format_for_comparison_failure_message_2::<BranchHint, BranchHint, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ElementsKind, *const ElementsKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const ElementsKind, p2: *const ElementsKind) = format_for_comparison_failure_message_2::<ElementsKind, ElementsKind, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ExtendedMapKind, *const ExtendedMapKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const ExtendedMapKind, p2: *const ExtendedMapKind) = format_for_comparison_failure_message_2::<ExtendedMapKind, ExtendedMapKind, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const FlagValue<u32>, *const f64, ()>: format_for_comparison_failure_message(ret: Self, value: *const FlagValue<u32>, p2: *const f64) = format_for_comparison_failure_message_2::<FlagValue<u32>, f64, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const FunctionSyntaxKind, *const FunctionSyntaxKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const FunctionSyntaxKind, p2: *const FunctionSyntaxKind) = format_for_comparison_failure_message_2::<FunctionSyntaxKind, FunctionSyntaxKind, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const HeapEntryType, *const HeapEntryType, ()>: format_for_comparison_failure_message(ret: Self, value: *const HeapEntryType, p2: *const HeapEntryType) = format_for_comparison_failure_message_2::<HeapEntryType, HeapEntryType, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const HeapGraphEdgeType, *const HeapGraphEdgeType, ()>: format_for_comparison_failure_message(ret: Self, value: *const HeapGraphEdgeType, p2: *const HeapGraphEdgeType) = format_for_comparison_failure_message_2::<HeapGraphEdgeType, HeapGraphEdgeType, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const InstanceType, *const InstanceType, ()>: format_for_comparison_failure_message(ret: Self, value: *const InstanceType, p2: *const InstanceType) = format_for_comparison_failure_message_2::<InstanceType, InstanceType, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const LanguageMode, *const LanguageMode, ()>: format_for_comparison_failure_message(ret: Self, value: *const LanguageMode, p2: *const LanguageMode) = format_for_comparison_failure_message_2::<LanguageMode, LanguageMode, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const MachineRepresentation, *const MachineRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const MachineRepresentation, p2: *const MachineRepresentation) = format_for_comparison_failure_message_2::<MachineRepresentation, MachineRepresentation, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const MachineType, *const MachineType, ()>: format_for_comparison_failure_message(ret: Self, value: *const MachineType, p2: *const MachineType) = format_for_comparison_failure_message_2::<MachineType, MachineType, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> FormatForComparisonFailureMessage<*const MemoryReducerId, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const MemoryReducerId, p2: *const T) {
        format_for_comparison_failure_message_2::<MemoryReducerId, T, UniversalPrinter>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ParseRestriction, *const ParseRestriction, ()>: format_for_comparison_failure_message(ret: Self, value: *const ParseRestriction, p2: *const ParseRestriction) = format_for_comparison_failure_message_2::<ParseRestriction, ParseRestriction, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const RoundingMode, *const i32, ()>: format_for_comparison_failure_message(ret: Self, value: *const RoundingMode, p2: *const i32) = format_for_comparison_failure_message_2::<RoundingMode, i32, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const FunctionId, *const FunctionId, ()>: format_for_comparison_failure_message(ret: Self, value: *const FunctionId, p2: *const FunctionId) = format_for_comparison_failure_message_2::<FunctionId, FunctionId, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ScopeInfoFlags, *const ScopeInfoFlags, ()>: format_for_comparison_failure_message(ret: Self, value: *const ScopeInfoFlags, p2: *const ScopeInfoFlags) = format_for_comparison_failure_message_2::<ScopeInfoFlags, ScopeInfoFlags, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const ScopeType, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const ScopeType, p2: *const T) {
        format_for_comparison_failure_message_2::<ScopeType, T, UniversalPrinter>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const Tagged<T>, *const U, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Tagged<T>, p2: *const U) {
        format_for_comparison_failure_message_2::<Tagged<T>, U, UniversalPrinter>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const TaggedHeapObject, *const TaggedHeapObject, ()>: format_for_comparison_failure_message(ret: Self, value: *const TaggedHeapObject, p2: *const TaggedHeapObject) = format_for_comparison_failure_message_2::<TaggedHeapObject, TaggedHeapObject, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const TaggedReadOnly<ReadOnly<T>, Tagged<T>>, *const U, ()>
    for *mut string
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(
        ret: Self,
        value: *const TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
        p2: *const U,
    ) {
        format_for_comparison_failure_message_2::<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, U, UniversalPrinter>(
            ret, value, p2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const TaggedUnion<Number, TaggedObject>, *const TaggedSmi, ()>: format_for_comparison_failure_message(ret: Self, value: *const TaggedUnion<Number, TaggedObject>, p2: *const TaggedSmi) = format_for_comparison_failure_message_2::<TaggedUnion<Number, TaggedObject>, TaggedSmi, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const VariableAllocationInfo, *const VariableAllocationInfo, ()>: format_for_comparison_failure_message(ret: Self, value: *const VariableAllocationInfo, p2: *const VariableAllocationInfo) = format_for_comparison_failure_message_2::<VariableAllocationInfo, VariableAllocationInfo, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const VariableLocation, *const VariableLocation, ()>: format_for_comparison_failure_message(ret: Self, value: *const VariableLocation, p2: *const VariableLocation) = format_for_comparison_failure_message_2::<VariableLocation, VariableLocation, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const DisplacementMode, *const DisplacementMode, ()>: format_for_comparison_failure_message(ret: Self, value: *const DisplacementMode, p2: *const DisplacementMode) = format_for_comparison_failure_message_2::<DisplacementMode, DisplacementMode, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const InstructionOperandKind, *const InstructionOperandKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const InstructionOperandKind, p2: *const InstructionOperandKind) = format_for_comparison_failure_message_2::<InstructionOperandKind, InstructionOperandKind, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const IrOpcodeValue, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const IrOpcodeValue, p2: *const T) {
        format_for_comparison_failure_message_2::<IrOpcodeValue, T, UniversalPrinter>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const NumberOperationHint, *const NumberOperationHint, ()>: format_for_comparison_failure_message(ret: Self, value: *const NumberOperationHint, p2: *const NumberOperationHint) = format_for_comparison_failure_message_2::<NumberOperationHint, NumberOperationHint, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const OperatorProperty, *const Flags<OperatorProperty, u8>, ()>: format_for_comparison_failure_message(ret: Self, value: *const OperatorProperty, p2: *const Flags<OperatorProperty, u8>) = format_for_comparison_failure_message_2::<OperatorProperty, Flags<OperatorProperty, u8>, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const StoreRepresentation, *const StoreRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const StoreRepresentation, p2: *const StoreRepresentation) = format_for_comparison_failure_message_2::<StoreRepresentation, StoreRepresentation, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const WriteBarrierKind, *const WriteBarrierKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const WriteBarrierKind, p2: *const WriteBarrierKind) = format_for_comparison_failure_message_2::<WriteBarrierKind, WriteBarrierKind, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const BlockIndex, *const BlockIndex, ()>: format_for_comparison_failure_message(ret: Self, value: *const BlockIndex, p2: *const BlockIndex) = format_for_comparison_failure_message_2::<BlockIndex, BlockIndex, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const ComparisonOpKind, *const ComparisonOpKind, ()>: format_for_comparison_failure_message(ret: Self, value: *const ComparisonOpKind, p2: *const ComparisonOpKind) = format_for_comparison_failure_message_2::<ComparisonOpKind, ComparisonOpKind, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const MemoryRepresentation, *const MemoryRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const MemoryRepresentation, p2: *const MemoryRepresentation) = format_for_comparison_failure_message_2::<MemoryRepresentation, MemoryRepresentation, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const OpIndex, *const OpIndex, ()>: format_for_comparison_failure_message(ret: Self, value: *const OpIndex, p2: *const OpIndex) = format_for_comparison_failure_message_2::<OpIndex, OpIndex, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const RegisterRepresentation, *const RegisterRepresentation, ()>: format_for_comparison_failure_message(ret: Self, value: *const RegisterRepresentation, p2: *const RegisterRepresentation) = format_for_comparison_failure_message_2::<RegisterRepresentation, RegisterRepresentation, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const CanonicalTypeIndex, *const CanonicalTypeIndex, ()>: format_for_comparison_failure_message(ret: Self, value: *const CanonicalTypeIndex, p2: *const CanonicalTypeIndex) = format_for_comparison_failure_message_2::<CanonicalTypeIndex, CanonicalTypeIndex, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const IndependentHeapType, *const ValueType, ()>: format_for_comparison_failure_message(ret: Self, value: *const IndependentHeapType, p2: *const ValueType) = format_for_comparison_failure_message_2::<IndependentHeapType, ValueType, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const IndependentValueType, *const ValueType, ()>: format_for_comparison_failure_message(ret: Self, value: *const IndependentValueType, p2: *const ValueType) = format_for_comparison_failure_message_2::<IndependentValueType, ValueType, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const LiftoffRegList, *const LiftoffRegList, ()>: format_for_comparison_failure_message(ret: Self, value: *const LiftoffRegList, p2: *const LiftoffRegList) = format_for_comparison_failure_message_2::<LiftoffRegList, LiftoffRegList, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonFailureMessage<*const ValueType, *const T, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const ValueType, p2: *const T) {
        format_for_comparison_failure_message_2::<ValueType, T, UniversalPrinter>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const WasmDebugSymbolsType, *const WasmDebugSymbolsType, ()>: format_for_comparison_failure_message(ret: Self, value: *const WasmDebugSymbolsType, p2: *const WasmDebugSymbolsType) = format_for_comparison_failure_message_2::<WasmDebugSymbolsType, WasmDebugSymbolsType, UniversalPrinter>);

#[cfg(feature = "testing")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const f64, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const f64, p2: *const T2) {
        format_for_comparison_failure_message_f64::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut string as FormatForComparisonFailureMessage<*const f32, *const f32, ()>: format_for_comparison_failure_message(ret: Self, value: *const f32, p2: *const f32) = format_for_comparison_failure_message_f32);

#[cfg(not(feature = "libv8.so"))]
impl<T2: Copy> FormatForComparisonFailureMessageI8<i32, 3, T2, [i32; 3], ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const [i32; 3], p2: *const T2) {
        format_for_comparison_failure_message_i32::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const string_view, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const string_view, p2: *const T2) {
        format_for_comparison_failure_message_string_view::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const *mut u8, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut u8, p2: *const T2) {
        format_for_comparison_failure_message_u8_ptr::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T2: Copy> FormatForComparisonFailureMessageI8<u8, N, T2, [u8; N], ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const [u8; N], p2: *const T2) {
        format_for_comparison_failure_message_u8_array::<N, T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const StackSlot, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const StackSlot, p2: *const T2) {
        format_for_comparison_failure_message_stack_slot::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const TaggedObject, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const TaggedObject, p2: *const T2) {
        format_for_comparison_failure_message_object::<T2>(ret, value, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const TaggedSmi, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const TaggedSmi, p2: *const T2) {
        format_for_comparison_failure_message_smi::<T2>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T2: Copy> FormatForComparisonFailureMessage<*const u32, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const u32, p2: *const T2) {
        format_for_comparison_failure_message_7::<T2>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> FormatForComparisonFailureMessage<*const Option<T>, U, ()> for *mut string
where
    FunctionPointerPrinter: PrintValue<T>,
{
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const Option<T>, p2: U) {
        format_for_comparison_failure_message_fn::<T, U>(ret, value, p2)
    }
}

#[cfg(feature = "testing")]
impl<T2: Copy> FormatForComparisonFailureMessage<*const *mut rt::c_void, *const T2, ()> for *mut string {
    #[inline(always)]
    unsafe fn format_for_comparison_failure_message(ret: Self, value: *const *mut rt::c_void, p2: *const T2) {
        format_for_comparison_failure_message_void::<T2>(ret, value, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait PrintWithFallback<T>: Sized {
    unsafe fn print_with_fallback(value: Self, os: *mut ostream);
}

/// Prints the given value using the << operator if it has one;
/// otherwise prints the bytes in it.  This is what
/// UniversalPrinter<T>::Print() does when PrintTo() is not specialized
/// or overloaded for type T.
///
/// A user can override this behavior for a class type Foo by defining
/// an overload of PrintTo() in the namespace where Foo is defined.  We
/// give the user this option as sometimes defining a << operator for
/// Foo is not desirable (e.g. the coding style may prevent doing it,
/// or there is already a << operator but it doesn't do what the user
/// wants).
pub unsafe fn print_to_ptr<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    PointerPrinter: PrintValueTestBodyElem<T, U>,
{
    print_with_fallback_ptr::<T, U>(value, os);
}

pub unsafe fn print_to_10<T: Copy>(value: *const T, os: *mut ostream) { print_with_fallback::<T>(value, os); }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_13<T: Copy, T_2: Copy>(value: T, os: *mut ostream)
where
    T: PrintWithFallback<T_2>,
{
    <T as PrintWithFallback<T_2>>::print_with_fallback(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_3<T: Copy>(value: *const T, os: *mut ostream)
where
    T: ToDerivedGCedPtr,
{
    print_with_fallback_6::<T>(value, os);
}

pub unsafe fn print_to_2<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    T: ToGCedPtr<U>,
{
    print_with_fallback_3::<T, U>(value, os);
}

pub unsafe fn print_to_11<T: Copy>(value: T, os: *mut ostream)
where
    ostream: Shl<T>,
{
    print_with_fallback_4::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_5<T: Copy>(value: *const T, os: *mut ostream)
where
    T: Begin<*const T, __wrap_iter<*const u8>> + End<*const T, __wrap_iter<*const u8>>,
{
    print_with_fallback_8::<T>(value, os);
}

pub unsafe fn print_to_6<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
where
    *mut ostream: PrintGcEpoch<T, U, V>,
{
    print_with_fallback_9::<T, U, V>(value, os);
}

pub unsafe fn print_to_set<T: Copy, U: Copy>(
    value: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    os: *mut ostream,
) where
    set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>
        + End<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>,
    U: GetValue<T>,
    ostream: Shl<T>,
{
    print_with_fallback_set::<T, U>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to<T: Copy, U: Copy, T_2: Copy>(value: T, os: *mut ostream)
where
    U: PrintValueWithValue<T, T_2>,
{
    print_with_fallback_2::<T, U, T_2>(value, os);
}

pub unsafe fn print_to_flags<T: Copy>(value: Flags<T, u32, u32>, os: *mut ostream) {
    print_with_fallback_flags::<T>(value, os);
}

pub unsafe fn print_to_12<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    *mut ostream: PrintArrayType<T, U>,
{
    print_with_fallback_5::<T, U>(value, os);
}

pub unsafe fn print_to_t_node<T: Copy>(value: TNode<T>, os: *mut ostream) {
    print_with_fallback_t_node::<T>(value, os);
}

pub unsafe fn print_to_tagged<T: Copy>(value: Tagged<T>, os: *mut ostream) {
    print_with_fallback_tagged::<T>(value, os);
}

pub unsafe fn print_to_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, os: *mut ostream) {
    print_with_fallback_read_only::<T>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_7<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
{
    print_with_fallback_10::<T, U>(value, os);
}

pub unsafe fn print_to_8<T: Copy>(value: *const T, os: *mut ostream)
where
    *mut ostream: PrintOpcode<T>,
{
    print_with_fallback_12::<T>(value, os);
}

pub unsafe fn print_to_4<T: Copy>(value: *const T, os: *mut ostream) { print_with_fallback_7::<T>(value, os); }

pub unsafe fn print_to_14(value: u32, os: *mut ostream) { print_with_fallback_11(value, os); }

pub unsafe fn print_to_fn<T: Copy>(value: Option<T>, os: *mut ostream)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    print_with_fallback_fn::<T>(value, os);
}

pub unsafe fn print_to_9<T: Copy>(value: *const T, os: *mut ostream)
where
    ostream: Shl<T>,
{
    print_with_fallback_13::<T>(value, os);
}

#[cfg(feature = "unittests")]
rt::forward!(DetailLevel as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_detail_level);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicCrossThreadPersistent<DerivedGCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) {
        print_to_3::<BasicCrossThreadPersistent<DerivedGCed, T>>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicPersistent<DerivedGCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_3::<BasicPersistent<DerivedGCed, T>>(value, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) {
        print_to_2::<BasicCrossThreadPersistent<persistent_family_unittest::GCed, T>, persistent_family_unittest::GCed>(
            value, os,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy> PrintTo for *const BasicMember<T, U, V> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_2::<BasicMember<T, U, V>, T>(value, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicPersistent<persistent_family_unittest::GCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) {
        print_to_2::<BasicPersistent<persistent_family_unittest::GCed, T>, persistent_family_unittest::GCed>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const BasicMemberCompactableGCed as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_compactable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(*const BasicPersistent<LargeSampledObject, StrongPersistentPolicy> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_large_sampled_object);
#[cfg(feature = "unittests")]
rt::forward!(*const BasicPersistent<SubClass, StrongPersistentPolicy> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_sub_class);
#[cfg(feature = "unittests")]
rt::forward!(*const BasicPersistent<SuperClass, StrongPersistentPolicy> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_super_class);
#[cfg(feature = "unittests")]
rt::forward!(*const array<i8, 4> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i8_array);

#[cfg(feature = "unittests")]
impl<const N: usize> PrintTo for *const array<u8, N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_5::<array<u8, N>>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(*const vector<u8, allocator<u8>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_5::<vector<u8, allocator<u8>>>);
#[cfg(feature = "unittests")]
rt::forward!(*const atomic<usize, AtomicBaseTrue<usize>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_usize_atomic);
#[cfg(feature = "unittests")]
rt::forward!(*const path as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_6::<path, i8, CharTraitsI8>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTo for *const StrongAlias<T, u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_6::<StrongAlias<T, u32>, T, u32>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(*const MapI32I32Allocator as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i32_map);
#[cfg(feature = "unittests")]
rt::forward!(*const MapI32UseCounterFeature as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_use_counter_feature_map);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const SetI32Allocator as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_set::<i32, __tree_node_2<i32>>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const SetUsizeAllocator as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_set::<usize, __tree_node<usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(*const SetVoid as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_void_set);
#[cfg(feature = "unittests")]
rt::forward!(*const span<i32, *const i32> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i32_span);
#[cfg(feature = "unittests")]
rt::forward!(*const span<i32> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i32_span_2);
#[cfg(feature = "unittests")]
rt::forward!(*const UnorderedSetString as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_string_unordered_set);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const vector<i32, allocator<i32>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const vector<i32, allocator<i32>>, ContainerPrinter, vector<i32, allocator<i32>>>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const vector<u32, allocator<u32>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const vector<u32, allocator<u32>>, ContainerPrinter, vector<u32, allocator<u32>>>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const vector<u16, allocator<u16>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const vector<u16, allocator<u16>>, ContainerPrinter, vector<u16, allocator<u16>>>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(AddressRegion as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<AddressRegion, StreamPrinter, AddressRegion>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(SharedFlag as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<SharedFlag, StreamPrinter, SharedFlag>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const Time as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const Time, StreamPrinter, Time>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(AllocationSpace as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<AllocationSpace, StreamPrinter, AllocationSpace>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(AtomicMemoryOrder as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<AtomicMemoryOrder, StreamPrinter, AtomicMemoryOrder>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(BranchHint as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<BranchHint, StreamPrinter, BranchHint>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ElementsKind as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<ElementsKind, StreamPrinter, ElementsKind>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExtendedMapKind as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<ExtendedMapKind, StreamPrinter, ExtendedMapKind>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExternalReference as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<ExternalReference, StreamPrinter, ExternalReference>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(FunctionSyntaxKind as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<FunctionSyntaxKind, StreamPrinter, FunctionSyntaxKind>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(InstanceType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<InstanceType, StreamPrinter, InstanceType>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(LanguageMode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<LanguageMode, StreamPrinter, LanguageMode>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(MachineRepresentation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<MachineRepresentation, StreamPrinter, MachineRepresentation>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(MachineType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<MachineType, StreamPrinter, MachineType>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(FunctionId as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<FunctionId, StreamPrinter, FunctionId>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ScopeType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<ScopeType, StreamPrinter, ScopeType>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(VariableAllocationInfo as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<VariableAllocationInfo, StreamPrinter, VariableAllocationInfo>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const AddressingMode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const AddressingMode, StreamPrinter, AddressingMode>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const ArchOpcode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const ArchOpcode, StreamPrinter, ArchOpcode>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const ElementAccess as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const ElementAccess, StreamPrinter, ElementAccess>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const FieldAccess as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const FieldAccess, StreamPrinter, FieldAccess>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const FlagsCondition as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const FlagsCondition, StreamPrinter, FlagsCondition>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const FlagsMode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const FlagsMode, StreamPrinter, FlagsMode>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const FrameStateInfo as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const FrameStateInfo, StreamPrinter, FrameStateInfo>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const IfValueParameters as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const IfValueParameters, StreamPrinter, IfValueParameters>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(IrOpcodeValue as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<IrOpcodeValue, StreamPrinter, IrOpcodeValue>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(NumberOperationHint as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<NumberOperationHint, StreamPrinter, NumberOperationHint>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(StoreRepresentation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<StoreRepresentation, StreamPrinter, StoreRepresentation>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const WasmTypeCheckConfig as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const WasmTypeCheckConfig, StreamPrinter, WasmTypeCheckConfig>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(WriteBarrierKind as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<WriteBarrierKind, StreamPrinter, WriteBarrierKind>);
#[cfg(feature = "unittests")]
rt::forward!(*const SharedOperator as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const SharedOperator, StreamPrinter, SharedOperator>);
#[cfg(feature = "unittests")]
rt::forward!(*const js_operator_unittest::SharedOperator as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const js_operator_unittest::SharedOperator, StreamPrinter, js_operator_unittest::SharedOperator>);
#[cfg(feature = "unittests")]
rt::forward!(*const PureOperator as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const PureOperator, StreamPrinter, PureOperator>);
#[cfg(feature = "unittests")]
rt::forward!(BinaryOperation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<BinaryOperation, StreamPrinter, BinaryOperation>);
#[cfg(feature = "unittests")]
rt::forward!(LoadWithToInt64Extension as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<LoadWithToInt64Extension, StreamPrinter, LoadWithToInt64Extension>);
#[cfg(feature = "unittests")]
rt::forward!(MemoryAccess as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<MemoryAccess, StreamPrinter, MemoryAccess>);
#[cfg(feature = "unittests")]
rt::forward!(*const AddOrSub128 as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const AddOrSub128, StreamPrinter, AddOrSub128>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(BlockIndex as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<BlockIndex, StreamPrinter, BlockIndex>);
#[cfg(feature = "unittests")]
rt::forward!(*const BoundedLoop as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const BoundedLoop, StreamPrinter, BoundedLoop>);
#[cfg(feature = "unittests")]
rt::forward!(*const BoundedPartialLoop as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const BoundedPartialLoop, StreamPrinter, BoundedPartialLoop>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ComparisonOpKind as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<ComparisonOpKind, StreamPrinter, ComparisonOpKind>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(MemoryRepresentation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<MemoryRepresentation, StreamPrinter, MemoryRepresentation>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(OpIndex as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<OpIndex, StreamPrinter, OpIndex>);
#[cfg(feature = "unittests")]
rt::forward!(*const OverflowBinopOp as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const OverflowBinopOp, StreamPrinter, OverflowBinopOp>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const Type as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const Type, StreamPrinter, Type>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const Bytecode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const Bytecode, StreamPrinter, Bytecode>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const OperandScale as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<*const OperandScale, StreamPrinter, OperandScale>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(AddressType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<AddressType, StreamPrinter, AddressType>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(LiftoffRegList as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<LiftoffRegList, StreamPrinter, LiftoffRegList>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ValueType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to::<ValueType, StreamPrinter, ValueType>);
#[cfg(feature = "unittests")]
rt::forward!(*const VectorI32PairI32 as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i32_pair);
#[cfg(feature = "unittests")]
rt::forward!(*const vector<string, allocator<string>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_string_vector);
#[cfg(feature = "unittests")]
rt::forward!(*const vector<SnapshotScopeId, allocator<SnapshotScopeId>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(*const vector<TaggedObject, allocator<TaggedObject>> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_object);
#[cfg(feature = "unittests")]
rt::forward!(UseCounterFeature as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_use_counter_feature);
#[cfg(feature = "unittests")]
rt::forward!(PromiseState as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_promise_state);
#[cfg(feature = "unittests")]
rt::forward!(SourceLocation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_source_location);
#[cfg(feature = "unittests")]
rt::forward!(Flag1 as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_flag1);
#[cfg(feature = "unittests")]
rt::forward!(TestFlag as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_test_flag);
#[cfg(feature = "unittests")]
rt::forward!(Option_ as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_option);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTo for Flags<T, u32, u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_flags::<T>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(Flags<OperatorProperty, u8> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_operator_property_flags);
#[cfg(feature = "unittests")]
rt::forward!(*const ConstVector<i8> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i8_vector);
#[cfg(feature = "unittests")]
rt::forward!(*const ConstVector<i32> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(*const ConstVector<u8> as PrintTo: print_to(value: Self, os: *mut ostream) = gtest_printers::print_to_u8);
#[cfg(feature = "unittests")]
rt::forward!(*const Vector<i32> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_i32_vector_2);
#[cfg(feature = "unittests")]
rt::forward!(FlagValue<u32> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_u32_flag_value);
#[cfg(feature = "unittests")]
rt::forward!(HeapEntryType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_heap_entry_type);
#[cfg(feature = "unittests")]
rt::forward!(HeapGraphEdgeType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_heap_graph_edge_type);
#[cfg(feature = "unittests")]
rt::forward!(MemoryReducerId as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_memory_reducer_id);
#[cfg(feature = "unittests")]
rt::forward!(ParseRestriction as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_parse_restriction);
#[cfg(feature = "unittests")]
rt::forward!(RoundingMode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_rounding_mode);
#[cfg(feature = "unittests")]
rt::forward!(ScopeInfoFlags as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_scope_info_flags);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTo for TNode<T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_t_node::<T>(value, os) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTo for Tagged<T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_tagged::<T>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObject as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_heap_object);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTo for TaggedReadOnly<ReadOnly<T>, Tagged<T>> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_read_only::<T>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedUnion<Number, TaggedObject> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_number);
#[cfg(feature = "unittests")]
rt::forward!(VariableLocation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_variable_location);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTo for *const ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_7::<ZoneVector<*mut T>, T>(value, os) }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const BasicBlock as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_7::<BasicBlock, Node>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const DeoptimizeParameters as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_8::<DeoptimizeParameters>);
#[cfg(feature = "unittests")]
rt::forward!(*const SourcePosition as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_8::<SourcePosition>);
#[cfg(feature = "unittests")]
rt::forward!(DisplacementMode as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_displacement_mode);
#[cfg(feature = "unittests")]
rt::forward!(InstructionOperandKind as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_instruction_operand_kind);
#[cfg(feature = "unittests")]
rt::forward!(*const NodeInputs as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_node_inputs);
#[cfg(feature = "unittests")]
rt::forward!(*const NodeUses as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_node_uses);
#[cfg(feature = "unittests")]
rt::forward!(OperatorProperty as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_operator_property);

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> PrintTo for *const FloatType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_4::<FloatType<N>>(value, os) }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> PrintTo for *const WordType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_4::<WordType<N>>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(RegisterRepresentation as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_register_representation);
#[cfg(feature = "unittests")]
rt::forward!(*const BitMask<u32, 16> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_u32_bit_mask);
#[cfg(feature = "unittests")]
rt::forward!(*const BitMask<usize, 8, 3> as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_usize_bit_mask);
#[cfg(feature = "unittests")]
rt::forward!(CanonicalTypeIndex as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_canonical_type_index);
#[cfg(feature = "unittests")]
rt::forward!(CompileType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_compile_type);
#[cfg(feature = "unittests")]
rt::forward!(IndependentHeapType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_independent_heap_type);
#[cfg(feature = "unittests")]
rt::forward!(IndependentValueType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_independent_value_type);
#[cfg(feature = "unittests")]
rt::forward!(TrapHandlerStyle as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_trap_handler_style);
#[cfg(feature = "unittests")]
rt::forward!(WasmDebugSymbolsType as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_wasm_debug_symbols_type);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const u32 as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_9::<u32>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*const usize as PrintTo: print_to(value: Self, os: *mut ostream) = print_to_9::<usize>);

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_i8(c: i8, os: *mut ostream) {
    // When printing a plain char, we always treat it as unsigned.  This
    // way, the output won't be affected by whether the compiler thinks
    // char is signed or not.
    crate::third_party::googletest::src::googletest::src::gtest_printers::print_to(c as u8, os);
}

/// Overloads for other simple built-in types.
#[inline]
pub unsafe fn print_to_bool(x: bool, os: *mut ostream) {
    print_str(os, if x { c"true".as_ptr() } else { c"false".as_ptr() });
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_f32(f: f32, os: *mut ostream) {
    let old_precision = ios_base::precision(rt::virtual_base::<ostream, ios_base>(os, -3));
    ios_base::precision_with_prec(
        rt::virtual_base::<ostream, ios_base>(os, -3),
        appropriate_resolution_f32(f) as isize,
    );
    ostream::shl_f32(os, f);
    ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(os, -3), old_precision);
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_f64(d: f64, os: *mut ostream) {
    let old_precision = ios_base::precision(rt::virtual_base::<ostream, ios_base>(os, -3));
    ios_base::precision_with_prec(
        rt::virtual_base::<ostream, ios_base>(os, -3),
        appropriate_resolution_f64(d) as isize,
    );
    ostream::shl_f64(os, d);
    ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(os, -3), old_precision);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_i8_ptr(s: *mut i8, os: *mut ostream) {
    crate::third_party::googletest::src::googletest::src::gtest_printers::print_to_str(s, os);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_str(s: *const u8, os: *mut ostream) { print_to_void(s as *const rt::c_void, os); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_u8(s: *mut u8, os: *mut ostream) { print_to_void(s as *const rt::c_void, os); }

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_string_(s: *const string, os: *mut ostream) { print_string_to(string::to_string_view(s), os); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_string_view(s: string_view, os: *mut ostream) { print_string_to(s, os); }

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_wstring(s: *const wstring, os: *mut ostream) {
    print_wide_string_to(wstring::to_wstring_view(s), os);
}

#[inline]
pub unsafe fn print_to_mutrtcvoid(p1: *mut rt::c_void, os: *mut ostream) { print_str(os, c"(nullptr)".as_ptr()); }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_smart_pointer<T: Copy, U: Copy>(ptr: *const unique_ptr<T, U>, os: *mut ostream, p3: i32) {
    if eq_unique_ptr::<T, U>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        print_str(os, c"(nullptr)".as_ptr());
    } else {
        print_str(
            ostream::shl_void(print_str(os, c"(ptr = ".as_ptr()), (*ptr).get() as *const rt::c_void),
            c", value = ".as_ptr(),
        );
        UniversalPrinter::print_2::<T>((*ptr).deref(), os);
        print_str(os, c")".as_ptr());
    }
}

pub unsafe fn print_to_unique_ptr<T: Copy, D: Copy>(ptr: *const unique_ptr<T, D>, os: *mut ostream) {
    print_smart_pointer::<T, D>(ptr, os, 0);
}

impl<T: Copy, D: Copy> PrintToWithPtr<T, D> for *const unique_ptr<T, D> {
    #[inline(always)]
    unsafe fn print_to(ptr: Self, os: *mut ostream) { print_to_unique_ptr::<T, D>(ptr, os) }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_tuple_to_tuple_1_2<T: Copy, U: Copy>(t: *const T, p2: integral_constant<usize>, os: *mut ostream)
where
    *const T: GetOperation<*const U, U>,
{
    UniversalPrinter::print_2::<U>(<*const T as GetOperation<*const U, U>>::get(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_unique_ptr_1<T: Copy>(
    t: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    UniversalPrinter::print_4::<unique_ptr<T, default_delete<T>>, T, default_delete<T>>(
        get_copy_source_location_0::<T>(t),
        os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_unique_ptr_2<T: Copy>(
    t: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_unique_ptr_1::<T>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinterRef::print(get_copy_source_location_1::<T>(t), os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_tuple_to<T: Copy, U: Copy, V: Copy>(t: *const T, p2: integral_constant<usize>, os: *mut ostream)
where
    *const T: Get<*mut U, 0, *mut U, V>,
{
    UniversalPrinter::print_ptr::<*mut U, U>(*<*const T as Get<*mut U, 0, *mut U, V>>::get(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_isolate<T: Copy>(
    t: *const TupleIsolateLocal<Local<T>>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to::<TupleIsolateLocal<Local<T>>, Isolate, Local<T>>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_2::<Local<T>>(get_copy_local_1::<T>(t), os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_tuple_to_ptr<T: Copy>(t: *const tuple_1_2<*mut T>, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print_ptr::<*mut T, T>(*get_copy_tuple_7::<T>(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_tuple_1<T: Copy, U: Copy, V: Copy>(
    t: *const T,
    p2: integral_constant<usize>,
    os: *mut ostream,
) where
    U: PrintTo,
    *const T: machine_operator_unittest::Get<U, V>,
{
    UniversalPrinter::print_3::<U>(*<*const T as machine_operator_unittest::Get<U, V>>::get(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_tuple_2<T: Copy, U: Copy, V: Copy>(
    t: *const T,
    p2: integral_constant<usize>,
    os: *mut ostream,
) where
    U: PrintTo,
    *const T: machine_operator_unittest::Get<U, V> + Get_2<V, U>,
    V: PrintTo,
{
    print_tuple_to_tuple_1::<T, U, V>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_3::<V>(*<*const T as Get_2<V, U>>::get(t), os);
}

#[cfg(feature = "unittests")]
rt::forward!(*const TupleTask as PrintTupleTo<3, (), ()>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut ostream) = print_tuple_to_task_3);
#[cfg(feature = "unittests")]
rt::forward!(*const tuple_1_4 as PrintTupleTo<1, (), ()>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut ostream) = print_tuple_to_usize);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintTupleTo<1, (), ()> for *const tuple_1_2<*mut T> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut ostream) {
        print_tuple_to_ptr::<T>(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> PrintTupleTo<2, U, V> for *const T
where
    U: PrintTo,
    Self: machine_operator_unittest::Get<U, V> + Get_2<V, U>,
    V: PrintTo,
{
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut ostream) {
        print_tuple_to_tuple_2::<T, U, V>(t, p2, os)
    }
}

pub trait PrintTupleTo<const I: usize, T, U>: Sized {
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut ostream);
}

pub unsafe fn print_to_tuple_2<T: Copy, Types0: Copy>(t: *const T, os: *mut ostream)
where
    *const T: GetOperation<*const Types0, Types0>,
{
    print_str(os, c"(".as_ptr());
    print_tuple_to_tuple_1_2::<T, Types0>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_tuple_unique_ptr<T: Copy>(
    t: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    os: *mut ostream,
) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_unique_ptr_2::<T>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple<T: Copy, const N: usize, U: Copy, V: Copy>(t: *const T, os: *mut ostream)
where
    *const T: PrintTupleTo<N, U, V>,
{
    print_str(os, c"(".as_ptr());
    <*const T as PrintTupleTo<N, U, V>>::print_tuple_to(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_tuple_isolate<T: Copy>(t: *const TupleIsolateLocal<Local<T>>, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_isolate::<T>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

#[cfg(not(feature = "libv8.so"))]
/// Overload for std::pair.
pub unsafe fn print_to_pair_i32(value: *const pair<i32, i32>, os: *mut ostream) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print::<i32>((*value).first, os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print::<i32>((*value).second, os);
    print_i8(os, b')' as i8);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_pair<T1: Copy>(value: *const pair<T1, i32>, os: *mut ostream)
where
    T1: PrintTo,
{
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print_3::<T1>((*value).first, os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print::<i32>((*value).second, os);
    print_i8(os, b')' as i8);
}

impl PrintToWithPtr<i32, i32> for *const pair<i32, i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut ostream) { print_to_pair_i32(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(*const pair<UseCounterFeature, i32> as PrintToWithPtr<UseCounterFeature, i32>: print_to(value: Self, os: *mut ostream) = print_to_pair::<UseCounterFeature>);
rt::forward!(*const pair<VariableAllocationInfo, i32> as PrintToWithPtr<VariableAllocationInfo, i32>: print_to(value: Self, os: *mut ostream) = print_to_pair::<VariableAllocationInfo>);
#[cfg(feature = "unittests")]
rt::forward!(*const pair<u32, u8> as PrintToWithPtr<u32, u8>: print_to(value: Self, os: *mut ostream) = print_to_u32);

#[cfg(not(feature = "libv8.so"))]
/// Implements printing a non-reference type T by letting the compiler
/// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UniversalPrinter {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_ptr<T: Copy, U: Copy>(value: T, os: *mut ostream)
    where
        PointerPrinter: PrintValueTestBodyElem<T, U>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_ptr::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_2<T: Copy>(value: *const T, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_10::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<T: Copy>(value: T, os: *mut ostream)
    where
        T: PrintTo,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <T as PrintTo>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_6<T: Copy, T_2: Copy>(value: T, os: *mut ostream)
    where
        T: PrintWithFallback<T_2>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_13::<T, T_2>(value, os);
    }

    #[inline]
    pub unsafe fn print<T: Copy>(value: T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_11::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_4<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintToWithPtr<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <*const T as PrintToWithPtr<U, V>>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple_2<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: GetOperation<*const U, U>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_2::<T, U>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_unique_ptr<T: Copy>(
        value: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_unique_ptr::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<T: Copy, const N: usize, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintTupleTo<N, U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple::<T, N, U, V>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_isolate_ostream<T: Copy>(value: *const TupleIsolateLocal<Local<T>>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_isolate::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<T: Copy, U: Copy>(value: T, os: *mut ostream)
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_12::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_7(value: u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_14(value, os);
    }

    #[inline]
    pub unsafe fn print_fn<T: Copy>(value: Option<T>, os: *mut ostream)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_fn::<T>(value, os);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait PrintTo: Sized {
    unsafe fn print_to(value: Self, os: *mut ostream);
}

pub trait PrintToWithPtr<T, D>: Sized {
    unsafe fn print_to(ptr: Self, os: *mut ostream);
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> Print<T> for UniversalPrinter
where
    T: PrintTo,
{
    #[inline(always)]
    unsafe fn print(value: T, os: *mut ostream) { UniversalPrinter::print_3::<T>(value, os) }
}

/// Printer for std::optional
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterOptional<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> UniversalPrinterOptional<optional<T>> {
    #[inline]
    pub unsafe fn print(value: *const optional<T>, os: *mut ostream) {
        if !(*value).to_bool() {
            universal_print_2::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_4::<T>(optional::<T>::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_optional(value: *const optional<T>, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        if !(*value).to_bool() {
            universal_print_2::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print::<T>(*optional::<T>::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }
}

impl<T: Copy> Print<*const optional<T>> for UniversalPrinterOptional<optional<T>> {
    #[inline(always)]
    unsafe fn print(value: *const optional<T>, os: *mut ostream) {
        UniversalPrinterOptional::<optional<T>>::print(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinterOptional<OptionalStringBasicString> as Print<*const OptionalStringBasicString>: print(value: *const OptionalStringBasicString, os: *mut ostream) = UniversalPrinterOptional::<OptionalStringBasicString>::print);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterNulloptT {
    pub _empty: u8,
}

impl UniversalPrinterNulloptT {
    #[inline]
    pub unsafe fn print(p1: nullopt_t, os: *mut ostream) { print_str(os, c"(nullopt)".as_ptr()); }
}

rt::forward!(UniversalPrinterNulloptT as Print<nullopt_t>: print(p1: nullopt_t, os: *mut ostream) = Self::print);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinterArray as Print<*const [u32; 4]>: print(a: *const [u32; 4], os: *mut ostream) = Self::print);

// Prints a value tersely: for a reference type, the referenced value
// (but not the address) is printed; for a (const) char pointer, the
// NUL-terminated string (but not the pointer) is printed.

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn print_ptr<T: Copy, U: Copy>(value: T, os: *mut ostream)
    where
        PointerPrinter: PrintValueTestBodyElem<T, U>,
    {
        universal_print_ptr::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<T: Copy>(value: *const T, os: *mut ostream) { universal_print_4::<T>(value, os); }

    #[inline]
    pub unsafe fn print<T: Copy, U: Copy>(value: T, os: *mut ostream)
    where
        U: Print<T>,
    {
        universal_print_2::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_4<T: Copy, T_2: Copy>(value: T, os: *mut ostream)
    where
        T: PrintWithFallback<T_2>,
    {
        universal_print_6::<T, T_2>(value, os);
    }

    #[inline]
    pub unsafe fn print_2<T: Copy>(value: T, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        universal_print::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_optional<T: Copy>(value: *const optional<T>, os: *mut ostream)
    where
        ostream: Shl<T>,
    {
        universal_print_optional::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_6<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        *const T: PrintToWithPtr<U, V>,
    {
        universal_print_3::<T, U, V>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_tuple<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
    where
        U: PrintTo,
        *const T: machine_operator_unittest::Get<U, V> + Get_2<V, U>,
        V: PrintTo,
    {
        universal_print_tuple::<T, 2, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<T: Copy, U: Copy>(value: T, os: *mut ostream)
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        universal_print_5::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_7(value: u32, os: *mut ostream) { universal_print_7(value, os); }

    #[inline]
    pub unsafe fn print_fn<T: Copy>(value: Option<T>, os: *mut ostream)
    where
        FunctionPointerPrinter: PrintValue<T>,
    {
        universal_print_fn::<T>(value, os);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> Print_2<T, U> for UniversalTersePrinter
where
    U: Print<T>,
{
    #[inline(always)]
    unsafe fn print(value: T, os: *mut ostream) { UniversalTersePrinter::print::<T, U>(value, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinterStr {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UniversalTersePrinterStr {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print(str_: *const i8, os: *mut ostream) {
        if str_.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            universal_print_string(&rt::scoped(string::with_s(str_, rt::zeroed!(allocator<i8>))).0, os);
        }
    }
}

#[cfg(feature = "testing")]
rt::forward!(UniversalTersePrinterStr as Print_2<*const i8, ()>: print(str_: *const i8, os: *mut ostream) = Self::print);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinterI32 {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UniversalTersePrinterI32 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print(str_: *const i32, os: *mut ostream) {
        if str_.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            universal_print_wstring(&rt::scoped(wstring::with_s(str_, rt::zeroed!(allocator<i32>))).0, os);
        }
    }
}

#[cfg(feature = "testing")]
rt::forward!(UniversalTersePrinterI32 as Print_2<*const i32, ()>: print(str_: *const i32, os: *mut ostream) = Self::print);
#[cfg(feature = "unittests")]
rt::forward!(f64 as UniversalTersePrint: universal_terse_print(value: Self, os: *mut ostream) = universal_terse_print_f64);
#[cfg(feature = "unittests")]
rt::forward!(f32 as UniversalTersePrint: universal_terse_print(value: Self, os: *mut ostream) = universal_terse_print_f32);
#[cfg(feature = "unittests")]
rt::forward!(i32 as UniversalTersePrint: universal_terse_print(value: Self, os: *mut ostream) = universal_terse_print_i32);

pub trait Print<T>: Sized {
    unsafe fn print(value: T, os: *mut ostream);
}

// Google Test - The Google C++ Testing and Mocking Framework
//
// This file implements a universal value printer that can print a
// value of any type T:
//
//   void ::testing::internal::UniversalPrinter<T>::Print(value, ostream_ptr);
//
// A user can teach this function how to print a class type T by
// defining either operator<<() or PrintTo() in the namespace that
// defines T.  More specifically, the FIRST defined function in the
// following list will be used (assuming T is defined in namespace
// foo):
//
//   1. foo::PrintTo(const T&, ostream*)
//   2. operator<<(ostream&, const T&) defined in either foo or the
//      global namespace.
// * Prefer AbslStringify(..) to operator<<(..), per https://abseil.io/tips/215.
// * Define foo::PrintTo(..) if the type already has AbslStringify(..), but an
//   alternative presentation in test results is of interest.
//
// However if T is an STL-style container then it is printed element-wise
// unless foo::PrintTo(const T&, ostream*) is defined. Note that
// operator<<() is ignored for container types.
//
// If none of the above is defined, it will print the debug string of
// the value if it is a protocol buffer, or print the raw bytes in the
// value otherwise.
//
// To aid debugging: when T is a reference type, the address of the
// value is also printed; when T is a (const) char pointer, both the
// pointer value and the NUL-terminated string it points to are
// printed.
//
// We also provide some convenient wrappers:
//
//   // Prints a value to a string.  For a (const or not) char
//   // pointer, the NUL-terminated string (but not the pointer) is
//   // printed.
//   std::string ::testing::PrintToString(const T& value);
//
//   // Prints a value tersely: for a reference type, the referenced
//   // value (but not the address) is printed; for a (const or not) char
//   // pointer, the NUL-terminated string (but not the pointer) is
//   // printed.
//   void ::testing::internal::UniversalTersePrint(const T& value, ostream*);
//
//   // Prints value using the type inferred by the compiler.  The difference
//   // from UniversalTersePrint() is that this function prints both the
//   // pointer and the NUL-terminated string for a (const or not) char pointer.
//   void ::testing::internal::universal_print(const T& value, ostream*);
//
//   // Prints the fields of a tuple tersely to a string vector, one
//   // element for each field. Tuple support must be enabled in
//   // gtest-port.h.
//   std::vector<string> universal_terse_print_tuple_fields_to_strings(
//       const Tuple& value);
//
// Known limitation:
//
// The print primitives print the elements of an STL-style container
// using the compiler-inferred type of *iter where iter is a
// const_iterator of the container.  When const_iterator is an input
// iterator but not a forward iterator, this inferred type may not
// match value_type, and the print output may be incorrect.  In
// practice, this is rarely a problem as for most containers
// const_iterator is a forward iterator.  We'll fix this if there's an
// actual need for it.  Note that this fix cannot rely on value_type
// being defined as many user-defined container types don't have
// value_type.

// IWYU pragma: private, include "gtest/gtest.h"
// IWYU pragma: friend gtest/.*
// IWYU pragma: friend gmock/.*

// Definitions in the internal* namespaces are subject to change without notice.
// DO NOT USE THEM IN USER CODE!

#[cfg(not(feature = "libv8.so"))]
/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn universal_print_ptr<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    PointerPrinter: PrintValueTestBodyElem<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_ptr::<T, U>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_4<T: Copy>(value: *const T, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_2::<T>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_2<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    U: Print<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    <U as Print<T>>::print(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_6<T: Copy, T_2: Copy>(value: T, os: *mut ostream)
where
    T: PrintWithFallback<T_2>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_6::<T, T_2>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print<T: Copy>(value: T, os: *mut ostream)
where
    ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print::<T>(value, os);
}

pub unsafe fn universal_print_optional<T: Copy>(value: *const optional<T>, os: *mut ostream)
where
    ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinterOptional::<optional<T>>::print_optional(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_3<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
where
    *const T: PrintToWithPtr<U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_4::<T, U, V>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_tuple_2<T: Copy, U: Copy>(value: *const T, os: *mut ostream)
where
    *const T: GetOperation<*const U, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_tuple_2::<T, U>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn universal_print_unique_ptr<T: Copy>(
    value: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_unique_ptr::<T>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_tuple<T: Copy, const N: usize, U: Copy, V: Copy>(value: *const T, os: *mut ostream)
where
    *const T: PrintTupleTo<N, U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_tuple::<T, N, U, V>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn universal_print_isolate<T: Copy>(value: *const TupleIsolateLocal<Local<T>>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_isolate_ostream::<T>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_5<T: Copy, U: Copy>(value: T, os: *mut ostream)
where
    *mut ostream: PrintArrayType<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_5::<T, U>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_7(value: u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_7(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_fn<T: Copy>(value: Option<T>, os: *mut ostream)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_fn::<T>(value, os);
}

pub trait UniversalTersePrint: Sized {
    unsafe fn universal_terse_print(value: Self, os: *mut ostream);
}

pub unsafe fn terse_print_prefix_to_strings<Tuple: Copy, T: Copy>(
    t: *const Tuple,
    p2: integral_constant<usize>,
    strings: *mut vector<string, allocator<string>>,
) where
    T: UniversalTersePrint,
    *const Tuple: GetOperation<*const T, T>,
{
    rt::object!(ss = stringstream::construct());
    <T as UniversalTersePrint>::universal_terse_print(
        *<*const Tuple as GetOperation<*const T, T>>::get(t),
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    {
        rt::temp!(t_2, string);
        stringstream::str(t_2.p(), ss);
        vector::<string, allocator<string>>::push_back(strings, t_2.live());
    }
}

/// Prints the fields of a tuple tersely to a string vector, one
/// element for each field.  See the comment before
/// UniversalTersePrint() for how we define "tersely".
pub unsafe fn universal_terse_print_tuple_fields_to_strings<Tuple: Copy, T: Copy>(
    ret: *mut vector<string, allocator<string>>,
    value: *const Tuple,
) where
    T: UniversalTersePrint,
    *const Tuple: GetOperation<*const T, T>,
{
    *ret = vector::<string, allocator<string>>::new();
    let _result = rt::guard(ret);
    terse_print_prefix_to_strings::<Tuple, T>(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub trait Print_2<T, U>: Sized {
    unsafe fn print(value: T, os: *mut ostream);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_ptr<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    PointerPrinter: PrintValueTestBodyElem<T, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_ptr::<T, U>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_4<T: Copy>(ret: *mut string, value: *const T) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_5::<T>(value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_3<T: Copy, U: Copy, V: Copy>(ret: *mut string, value: *const T)
where
    U: Print_2<T, V>,
{
    rt::object!(ss = stringstream::construct());
    <U as Print_2<T, V>>::print(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_7<T: Copy>(ret: *mut string, value: *const T)
where
    *const T: PrintWithFallback<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_4::<*const T, T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    U: Print<*const T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print::<*const T, U>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_2<T: Copy>(ret: *mut string, value: *const T)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_2::<T>(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_optional<T: Copy>(ret: *mut string, value: *const optional<T>)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_optional::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_5<T: Copy, U: Copy, V: Copy>(ret: *mut string, value: *const T)
where
    *const T: PrintToWithPtr<U, V>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_6::<T, U, V>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_string_tuple<T: Copy, U: Copy, V: Copy>(ret: *mut string, value: *const T)
where
    U: PrintTo,
    *const T: machine_operator_unittest::Get<U, V> + Get_2<V, U>,
    V: PrintTo,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_tuple::<T, U, V>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_6<T: Copy, U: Copy>(ret: *mut string, value: *const T)
where
    *mut ostream: PrintArrayType<*const T, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_3::<*const T, U>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_8(ret: *mut string, value: *const u32) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_7(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_fn<T: Copy>(ret: *mut string, value: *const Option<T>)
where
    FunctionPointerPrinter: PrintValue<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_fn::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const *mut Foo>: print_to_string(ret: Self, value: *const *mut Foo) = print_to_string_7::<*mut Foo>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const [GCInfo; 0]>: print_to_string(ret: Self, value: *const [GCInfo; 0]) = print_to_string_7::<[GCInfo; 0]>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> PrintToString<*const BasicCrossThreadPersistent<T, U>> for *mut string
where
    *const BasicCrossThreadPersistent<T, U>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const BasicCrossThreadPersistent<T, U>) {
        print_to_string::<BasicCrossThreadPersistent<T, U>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy> PrintToString<*const BasicMember<T, U, V, DisabledCheckingPolicy, W>>
    for *mut string
where
    *const BasicMember<T, U, V, DisabledCheckingPolicy, W>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const BasicMember<T, U, V, DisabledCheckingPolicy, W>) {
        print_to_string::<BasicMember<T, U, V, DisabledCheckingPolicy, W>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> PrintToString<*const BasicPersistent<T, U>> for *mut string
where
    *const BasicPersistent<T, U>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const BasicPersistent<T, U>) {
        print_to_string::<BasicPersistent<T, U>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const N: usize> PrintToString<*const array<T, N>> for *mut string
where
    *const array<T, N>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const array<T, N>) {
        print_to_string::<array<T, N>, UniversalPrinter>(ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const atomic<usize, AtomicBaseTrue<usize>>>: print_to_string(ret: Self, value: *const atomic<usize, AtomicBaseTrue<usize>>) = print_to_string::<atomic<usize, AtomicBaseTrue<usize>>, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const path>: print_to_string(ret: Self, value: *const path) = print_to_string::<path, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const MapI32I32Allocator>: print_to_string(ret: Self, value: *const MapI32I32Allocator) = print_to_string::<MapI32I32Allocator, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const OptionalStringBasicString>: print_to_string(ret: Self, value: *const OptionalStringBasicString) = print_to_string::<OptionalStringBasicString, UniversalPrinterOptional<OptionalStringBasicString>>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintToString<*const optional<T>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const optional<T>) {
        print_to_string::<optional<T>, UniversalPrinterOptional<optional<T>>>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintToString<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>> for *mut string
where
    *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(
        ret: Self,
        value: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    ) {
        print_to_string::<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintToString<*const vector<T, allocator<T>>> for *mut string
where
    *const vector<T, allocator<T>>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const vector<T, allocator<T>>) {
        print_to_string::<vector<T, allocator<T>>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintToString<*const StrongAlias<T, u32>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const StrongAlias<T, u32>) {
        print_to_string::<StrongAlias<T, u32>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const Time>: print_to_string(ret: Self, value: *const Time) = print_to_string::<Time, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> PrintToString<*const ConstVector<T>> for *mut string
where
    *const ConstVector<T>: PrintTo,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const ConstVector<T>) {
        print_to_string::<ConstVector<T>, UniversalPrinter>(ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const Vector<i32>>: print_to_string(ret: Self, value: *const Vector<i32>) = print_to_string::<Vector<i32>, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const AddressingMode>: print_to_string(ret: Self, value: *const AddressingMode) = print_to_string::<AddressingMode, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const ArchOpcode>: print_to_string(ret: Self, value: *const ArchOpcode) = print_to_string::<ArchOpcode, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const DeoptimizeParameters>: print_to_string(ret: Self, value: *const DeoptimizeParameters) = print_to_string::<DeoptimizeParameters, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const ElementAccess>: print_to_string(ret: Self, value: *const ElementAccess) = print_to_string::<ElementAccess, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const FlagsCondition>: print_to_string(ret: Self, value: *const FlagsCondition) = print_to_string::<FlagsCondition, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const FlagsMode>: print_to_string(ret: Self, value: *const FlagsMode) = print_to_string::<FlagsMode, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const FrameStateInfo>: print_to_string(ret: Self, value: *const FrameStateInfo) = print_to_string::<FrameStateInfo, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const IfValueParameters>: print_to_string(ret: Self, value: *const IfValueParameters) = print_to_string::<IfValueParameters, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const WasmTypeCheckConfig>: print_to_string(ret: Self, value: *const WasmTypeCheckConfig) = print_to_string::<WasmTypeCheckConfig, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const SharedOperator>: print_to_string(ret: Self, value: *const SharedOperator) = print_to_string::<SharedOperator, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const js_operator_unittest::SharedOperator>: print_to_string(ret: Self, value: *const js_operator_unittest::SharedOperator) = print_to_string::<js_operator_unittest::SharedOperator, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const PureOperator>: print_to_string(ret: Self, value: *const PureOperator) = print_to_string::<PureOperator, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const AddOrSub128>: print_to_string(ret: Self, value: *const AddOrSub128) = print_to_string::<AddOrSub128, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const BoundedLoop>: print_to_string(ret: Self, value: *const BoundedLoop) = print_to_string::<BoundedLoop, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const BoundedPartialLoop>: print_to_string(ret: Self, value: *const BoundedPartialLoop) = print_to_string::<BoundedPartialLoop, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> PrintToString<*const FloatType<N>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const FloatType<N>) {
        print_to_string::<FloatType<N>, UniversalPrinter>(ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const OverflowBinopOp>: print_to_string(ret: Self, value: *const OverflowBinopOp) = print_to_string::<OverflowBinopOp, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const Type>: print_to_string(ret: Self, value: *const Type) = print_to_string::<Type, UniversalPrinter>);

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> PrintToString<*const WordType<N>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const WordType<N>) {
        print_to_string::<WordType<N>, UniversalPrinter>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const Bytecode>: print_to_string(ret: Self, value: *const Bytecode) = print_to_string::<Bytecode, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const OperandScale>: print_to_string(ret: Self, value: *const OperandScale) = print_to_string::<OperandScale, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const SourcePosition>: print_to_string(ret: Self, value: *const SourcePosition) = print_to_string::<SourcePosition, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const u32>: print_to_string(ret: Self, value: *const u32) = print_to_string::<u32, UniversalPrinter>);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(*mut string as PrintToString<*const usize>: print_to_string(ret: Self, value: *const usize) = print_to_string::<usize, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const string>: print_to_string(ret: Self, value: *const string) = print_to_string_string);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const TupleMachineRepresentationMachineRepresentation>: print_to_string(ret: Self, value: *const TupleMachineRepresentationMachineRepresentation) = print_to_string_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const TupleMachineRepresentationMachineType>: print_to_string(ret: Self, value: *const TupleMachineRepresentationMachineType) = print_to_string_tuple::<TupleMachineRepresentationMachineType, MachineRepresentation, MachineType>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const TupleValueTypeSharedFlagSharedFlagTag>: print_to_string(ret: Self, value: *const TupleValueTypeSharedFlagSharedFlagTag) = print_to_string_tuple::<TupleValueTypeSharedFlagSharedFlagTag, ValueType, SharedFlag>);
#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<*const tuple<ValueType, bool, SharedFlag>>: print_to_string(ret: Self, value: *const tuple<ValueType, bool, SharedFlag>) = print_to_string_value_type);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintToString<*const MagicNumbersForDivision<T>> for *mut string
where
    ostream: Shl<T>,
{
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const MagicNumbersForDivision<T>) {
        print_to_string_6::<MagicNumbersForDivision<T>, T>(ret, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> PrintToString<*const Slices<WordType<N>>> for *mut string {
    #[inline(always)]
    unsafe fn print_to_string(ret: Self, value: *const Slices<WordType<N>>) {
        print_to_string_6::<Slices<WordType<N>>, WordType<N>>(ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut string as PrintToString<Option<unsafe fn(*mut Visitor, *const rt::c_void)>>: print_to_string(ret: Self, value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>) = gtest_printers::print_to_string_fn);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/googletest/src/googletest/include/gtest/gtest_printers.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
