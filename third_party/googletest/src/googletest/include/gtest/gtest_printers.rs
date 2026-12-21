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

use crate::include::v8_platform::IdleTask;
use crate::lib::tree;
use crate::lib::array::array;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::functional::less;
use crate::lib::map::{__map_const_iterator, map, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::nullopt_t;
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::set::{SetI32AllocatorI32, SetUsizeAllocator, set};
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::{__tree, __tree_const_iterator, __tree_node, __tree_node_2};
use crate::lib::tuple::{get_copy_tuple_4, tuple, tuple_1};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::opaque::__value_type;
use crate::src::base::string_format;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::logging::Shl;
use crate::src::base::platform::time::Time;
use crate::src::common::globals::{AllocationSpace, ExtendedMapKind, LanguageMode, VariableAllocationInfo};
use crate::src::compiler::operator;
use crate::src::interpreter::bytecodes::Bytecode;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::lib::filesystem::path;
#[cfg(feature = "testing")]
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    appropriate_resolution_f32, appropriate_resolution_f64, print_to_string_ptrrtcvoid, universal_print_string,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_printers;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_printers::{
    print_bytes_in_object_to, print_string_to, print_wide_string_to,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourcePosition;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleIsolateLocal, TupleTask, TupleUniquePtr, get_copy_local_1, get_copy_source_location_0,
    get_copy_source_location_1,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{Get, Get_2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, BinaryOperation, LoadWithToInt64Extension, MemoryAccess, OverflowBinopOp,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleEmbedderStackState, TupleF32, TupleF64, TupleFnFunctionRef, TupleGCConfig,
    TupleI32TestCaseData, TupleIsolateU32, TupleMachineRepresentationMachineRepresentation,
    TupleMachineRepresentationMachineType, TupleMachineRepresentationWriteBarrierKind, TupleParameterType,
    TupleValueTypeSharedFlagSharedFlagTag,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinterArray, UniversalPrinterRef, print_smart_pointer_i32, print_to_pair_u32, print_to_string_i8,
    print_to_string_str, print_to_string_string, print_to_string_u8, print_to_string_u8_ptr, print_tuple_to_f64,
    print_tuple_to_i32_2, print_tuple_to_isolate, print_tuple_to_machine_representation, print_tuple_to_node_1_2,
    print_tuple_to_node_2_2, print_tuple_to_node_3, print_tuple_to_parameter_type_2, print_tuple_to_task_1,
    print_tuple_to_task_3, print_tuple_to_usize, print_tuple_to_value_type_1, print_tuple_to_value_type_3,
    print_with_fallback_foo, print_with_fallback_gc_info, print_with_fallback_stack_slot,
    terse_print_prefix_to_strings_f32, terse_print_prefix_to_strings_f64, universal_print_u8,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Task;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::ios_base;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::eq_unique_ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetVoid;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{CharTraitsI8, wstring};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{get_copy_1_tuple, tuple_0, tuple_1_2, tuple_1_3, tuple_2, tuple_4};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_set::UnorderedSetString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorI32PairI32;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::platform::memory_protection_key::MemoryProtectionKeyPermission;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::platform::platform::StackSlot;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{BranchHint, ParseRestriction, ScopeType, VariableLocation};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::fast_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_operands::OperandScale;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{Inc, Ne};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::heap_statistics::DetailLevel;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::gc_info::GCInfo;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::DisabledCheckingPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::{BasicMember, GetRaw, MemberBase};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::visitor::Visitor;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::PromiseState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::{SharedFlag, StrongAlias};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::x64::assembler_x64::RoundingMode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::InstructionOperandKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction_codes::{AddressingMode, ArchOpcode, FlagsCondition, FlagsMode};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::common_operator::{DeoptimizeParameters, IfValueParameters};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::frame_states::FrameStateInfo;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::machine_operator::StoreRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node_matchers::DisplacementMode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::OperatorProperty;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::ComparisonOpKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType, print_type};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::debug::debug_interface::PropertyIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::FlagValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_reducer::MemoryReducerId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::print_object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::scope_info::ScopeInfoFlags;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::swiss_hash_table_helpers::{BitMask, TrailingZeros};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::Number;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{CanonicalTypeIndex, IndependentHeapType, IndependentValueType, ValueType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::{AddressType, WasmDebugSymbolsType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::GetBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::inspector_protocol::crdtp::status::Status;
#[cfg(feature = "wasm_api")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::wasm_api::wasm::destroyer;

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
    pub unsafe fn print_value_u8_array<const N: usize>(container: Ptr<array<u8, N>>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(container.begin().__i, container.end().__i) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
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
    pub unsafe fn print_value_map<T: Copy, U: Copy>(
        container: Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>,
        os: Ptr<ostream>,
    ) where
        map<T, U, less<T>, allocator<pair<T, U>>>: Begin<T, U, __tree_node_2<__value_type<T, U>, pair<T, U>>>
            + End<T, U, __tree_node_2<__value_type<T, U>, pair<T, U>>>,
        Ptr<pair<T, U>>: PrintTo<T, U>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin = <map<T, U, less<T>, allocator<pair<T, U>>> as Begin<
            T,
            U,
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
        >>::begin(&container);
        let end = <map<T, U, less<T>, allocator<pair<T, U>>> as End<
            T,
            U,
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
        >>::end(&container);
        while ne_tree_const_iterator(begin, end) {
            let elem = begin.deref();
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_4::<_, T, U>(elem, os);
            count = count.wrapping_add(1);
            begin.inc();
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_set<T: Copy, U: Copy>(
        container: Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
        os: Ptr<ostream>,
    ) where
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin_2<T, U> + End_2<T, U>,
        __tree_const_iterator<T, Ptr<U>>: Deref<T>,
        ostream: Shl<T>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin =
            <set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>> as Begin_2<T, U>>::begin(&container);
        let end = <set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>> as End_2<T, U>>::end(&container);
        while tree::ne_tree_const_iterator(begin, end) {
            let elem = <__tree_const_iterator<T, Ptr<U>> as Deref<T>>::deref(&begin);
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_2(*elem, os);
            count = count.wrapping_add(1);
            begin.inc();
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_span(container: Ptr<span<i32>>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(container.begin().__i, container.end().__i) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_2(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value<T: Copy>(container: Ptr<vector<T, allocator<T>>>, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(container.begin().__i, container.end().__i) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_2(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_i32_vector(container: Ptr<Vector<i32>>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(container.begin(), container.end()) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_2(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_zone_vector<T: Copy>(container: Ptr<ZoneVector<Ptr<T>>>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(container.begin(), container.end()) {
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_ptr(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_bit_mask<T: Copy, const N: i32, const M: i32>(
        container: Ptr<BitMask<T, N, M>>,
        os: Ptr<ostream>,
    ) where
        BitMask<T, N, M>: gmock_matchers::End + Ne + TrailingZeros + Inc,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin = container.begin();
        let end = <BitMask<T, N, M> as gmock_matchers::End>::end(&container);
        while <BitMask<T, N, M> as Ne>::ne(begin, end) {
            let elem = begin.deref();
            if count > 0 {
                print_i8(os, b',' as i8);
                if count == max_count {
                    // Enough has been printed.
                    print_str(os, c" ...".p());
                    break;
                }
            }
            print_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            universal_print_2(elem, os);
            count = count.wrapping_add(1);
            <BitMask<T, N, M> as Inc>::inc(&begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }
}

pub trait Deref<T>: Sized {
    unsafe fn deref(&self) -> Ptr<T>;
}

pub trait Begin<_Key, _Tp, T>: Sized {
    unsafe fn begin(&self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>>;
}

pub trait End<_Key, _Tp, T>: Sized {
    unsafe fn end(&self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>>;
}

pub trait Begin_2<_Key, T>: Sized {
    unsafe fn begin(&self) -> __tree_const_iterator<_Key, Ptr<T>>;
}

pub trait End_2<_Key, T>: Sized {
    unsafe fn end(&self) -> __tree_const_iterator<_Key, Ptr<T>>;
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<array<i8, 4>>, array<i8, 4>>: print_value(container: Ptr<array<i8, 4>>, os: Ptr<ostream>) = Self::print_value_i8_array);

#[cfg(feature = "unittests")]
impl<const N: usize> PrintValue<Ptr<array<u8, N>>, array<u8, N>> for ContainerPrinter {
    #[inline(always)]
    unsafe fn print_value(container: Ptr<array<u8, N>>, os: Ptr<ostream>) {
        ContainerPrinter::print_value_u8_array::<N>(container, os)
    }
}

impl<T: Copy, U: Copy>
    PrintValue<Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>, map<T, U, less<T>, allocator<pair<T, U>>>>
    for ContainerPrinter
where
    map<T, U, less<T>, allocator<pair<T, U>>>: Begin<T, U, __tree_node_2<__value_type<T, U>, pair<T, U>>>
        + End<T, U, __tree_node_2<__value_type<T, U>, pair<T, U>>>,
    Ptr<pair<T, U>>: PrintTo<T, U>,
{
    #[inline(always)]
    unsafe fn print_value(container: Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>, os: Ptr<ostream>) {
        ContainerPrinter::print_value_map::<T, U>(container, os)
    }
}

rt::forward!(ContainerPrinter as PrintValue<Ptr<SetI32AllocatorI32>, SetI32AllocatorI32>: print_value(container: Ptr<SetI32AllocatorI32>, os: Ptr<ostream>) = Self::print_value_set::<i32, __tree_node_2<i32>>);
rt::forward!(ContainerPrinter as PrintValue<Ptr<SetUsizeAllocator>, SetUsizeAllocator>: print_value(container: Ptr<SetUsizeAllocator>, os: Ptr<ostream>) = Self::print_value_set::<usize, __tree_node<usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<SetVoid>, SetVoid>: print_value(container: Ptr<SetVoid>, os: Ptr<ostream>) = Self::print_value_void);

impl PrintValue<Ptr<span<i32>>, span<i32>> for ContainerPrinter {
    #[inline(always)]
    unsafe fn print_value(container: Ptr<span<i32>>, os: Ptr<ostream>) {
        ContainerPrinter::print_value_i32_span(container, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<UnorderedSetString>, UnorderedSetString>: print_value(container: Ptr<UnorderedSetString>, os: Ptr<ostream>) = Self::print_value_string_unordered_set);
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>>: print_value(container: Ptr<vector<i32, allocator<i32>>>, os: Ptr<ostream>) = Self::print_value::<i32>);
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<u32, allocator<u32>>>, vector<u32, allocator<u32>>>: print_value(container: Ptr<vector<u32, allocator<u32>>>, os: Ptr<ostream>) = Self::print_value::<u32>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>: print_value(container: Ptr<vector<u16, allocator<u16>>>, os: Ptr<ostream>) = Self::print_value::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<VectorI32PairI32>, VectorI32PairI32>: print_value(container: Ptr<VectorI32PairI32>, os: Ptr<ostream>) = Self::print_value_i32_pair);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<string, allocator<string>>>, vector<string, allocator<string>>>: print_value(container: Ptr<vector<string, allocator<string>>>, os: Ptr<ostream>) = Self::print_value_string_vector);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>: print_value(container: Ptr<vector<u8, allocator<u8>>>, os: Ptr<ostream>) = Self::print_value_u8_vector_2);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<SnapshotScopeId, allocator<SnapshotScopeId>>>, vector<SnapshotScopeId, allocator<SnapshotScopeId>>>: print_value(container: Ptr<vector<SnapshotScopeId, allocator<SnapshotScopeId>>>, os: Ptr<ostream>) = Self::print_value_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<vector<TaggedObject, allocator<TaggedObject>>>, vector<TaggedObject, allocator<TaggedObject>>>: print_value(container: Ptr<vector<TaggedObject, allocator<TaggedObject>>>, os: Ptr<ostream>) = Self::print_value_object);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<Vector<i8>>, Vector<i8>>: print_value(container: Ptr<Vector<i8>>, os: Ptr<ostream>) = Self::print_value_i8_vector);

#[cfg(feature = "unittests")]
impl PrintValue<Ptr<Vector<i32>>, Vector<i32>> for ContainerPrinter {
    #[inline(always)]
    unsafe fn print_value(container: Ptr<Vector<i32>>, os: Ptr<ostream>) {
        ContainerPrinter::print_value_i32_vector(container, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<Vector<u8>>, Vector<u8>>: print_value(container: Ptr<Vector<u8>>, os: Ptr<ostream>) = Self::print_value_u8_vector);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintValue<Ptr<ZoneVector<Ptr<T>>>, ZoneVector<Ptr<T>>> for ContainerPrinter {
    #[inline(always)]
    unsafe fn print_value(container: Ptr<ZoneVector<Ptr<T>>>, os: Ptr<ostream>) {
        ContainerPrinter::print_value_zone_vector::<T>(container, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<BasicBlock>, BasicBlock>: print_value(container: Ptr<BasicBlock>, os: Ptr<ostream>) = Self::print_value_basic_block);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<NodeInputs>, NodeInputs>: print_value(container: Ptr<NodeInputs>, os: Ptr<ostream>) = Self::print_value_node_inputs);
#[cfg(feature = "unittests")]
rt::forward!(ContainerPrinter as PrintValue<Ptr<NodeUses>, NodeUses>: print_value(container: Ptr<NodeUses>, os: Ptr<ostream>) = Self::print_value_node_uses);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32> PrintValue<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>> for ContainerPrinter
where
    BitMask<T, N, M>: gmock_matchers::End + Ne + TrailingZeros + Inc,
{
    #[inline(always)]
    unsafe fn print_value(container: Ptr<BitMask<T, N, M>>, os: Ptr<ostream>) {
        ContainerPrinter::print_value_bit_mask::<T, N, M>(container, os)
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
rt::forward!(FunctionPointerPrinter as PrintValueWithValue<unsafe fn(*mut Visitor, *const rt::c_void)>: print_value(p: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: Ptr<ostream>) = Self::print_value);
#[cfg(feature = "unittests")]
rt::forward!(FunctionPointerPrinter as PrintValueWithValue<unsafe fn(*mut rt::c_void)>: print_value(p: Option<unsafe fn(*mut rt::c_void)>, os: Ptr<ostream>) = Self::print_value_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerPrinter {
    pub _empty: u8,
}

impl PointerPrinter {
    #[inline]
    pub unsafe fn print_value<T: Copy>(p: Ptr<T>, os: Ptr<ostream>) {
        if p.is_null() {
            print_str(os, c"NULL".p());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            os.shl_void(p.cast());
        }
    }

    #[inline]
    pub unsafe fn print_value_void(p: Ptr<rt::c_void>, os: Ptr<ostream>) {
        if p.is_null() {
            print_str(os, c"NULL".p());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            os.shl_void(p);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamPrinter {
    pub _empty: u8,
}

impl StreamPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_basic_cross_thread_persistent<T: Copy, U: Copy>(
        value: Ptr<BasicCrossThreadPersistent<T, U>>,
        os: Ptr<ostream>,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_void(value.to_ptr().cast());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_basic_member<T: Copy, U: Copy, V: Copy, W: Copy>(
        value: Ptr<BasicMember<T, U, V, DisabledCheckingPolicy, W>>,
        os: Ptr<ostream>,
    ) where
        MemberBase<W>: GetRaw,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_void(value.to_ptr().cast());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_basic_persistent<T: Copy, U: Copy>(value: Ptr<BasicPersistent<T, U>>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_void(value.to_ptr().cast());
    }

    #[inline]
    pub unsafe fn print_value_6<T: Copy>(value: T, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <ostream as Shl<T>>::shl(&os, value);
    }

    #[inline]
    pub unsafe fn print_value_3<T: Copy, U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<ostream>: OpShl<T, U, V>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <Ptr<ostream> as OpShl<T, U, V>>::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn print_value<T: Copy>(value: T, os: Ptr<ostream>)
    where
        Ptr<ostream>: operator::OpShl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <Ptr<ostream> as operator::OpShl<T>>::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn print_value_flags<T: Copy>(value: Flags<T, u32, u32>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_u32(value.to_mask_type());
    }

    #[inline]
    pub unsafe fn print_value_7<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
    where
        Ptr<ostream>: string_format::OpShl<T, U>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <Ptr<ostream> as string_format::OpShl<T, U>>::op_shl(os, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_t_node<T: Copy>(value: TNode<T>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_void(value.to_node_ptr().cast());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_tagged<T: Copy>(value: Tagged<T>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base.base));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_read_only<T: Copy>(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base.base.base));
    }

    #[inline]
    pub unsafe fn print_value_4<T: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<ostream>: operator::OpShl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <Ptr<ostream> as operator::OpShl<T>>::op_shl(os, *value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_2<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_type(os, value.cast());
    }

    #[inline]
    pub unsafe fn print_value_8(value: u32, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_5<T: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <ostream as Shl<T>>::shl(&os, rt::load_volatile(value));
    }
}

pub trait OpShl<T, TagType, UnderlyingType>: Sized {
    unsafe fn op_shl(stream: Ptr<ostream>, alias: Ptr<T>) -> Ptr<ostream>;
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<DetailLevel, DetailLevel>: print_value(value: DetailLevel, os: Ptr<ostream>) = Self::print_value_detail_level);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> PrintValue<Ptr<BasicCrossThreadPersistent<T, U>>, BasicCrossThreadPersistent<T, U>>
    for StreamPrinter
{
    #[inline(always)]
    unsafe fn print_value(value: Ptr<BasicCrossThreadPersistent<T, U>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_basic_cross_thread_persistent::<T, U>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    PrintValue<Ptr<BasicMember<T, U, V, DisabledCheckingPolicy, W>>, BasicMember<T, U, V, DisabledCheckingPolicy, W>>
    for StreamPrinter
where
    MemberBase<W>: GetRaw,
{
    #[inline(always)]
    unsafe fn print_value(value: Ptr<BasicMember<T, U, V, DisabledCheckingPolicy, W>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_basic_member::<T, U, V, W>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> PrintValue<Ptr<BasicPersistent<T, U>>, BasicPersistent<T, U>> for StreamPrinter {
    #[inline(always)]
    unsafe fn print_value(value: Ptr<BasicPersistent<T, U>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_basic_persistent::<T, U>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<atomic<usize, __atomic_base<usize>>>, atomic<usize, __atomic_base<usize>>>: print_value(value: Ptr<atomic<usize, __atomic_base<usize>>>, os: Ptr<ostream>) = Self::print_value_usize);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<path>, path>: print_value(value: Ptr<path>, os: Ptr<ostream>) = Self::print_value_3::<path, i8, CharTraitsI8>);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintValue<Ptr<StrongAlias<T, u32>>, StrongAlias<T, u32>> for StreamPrinter
where
    Ptr<ostream>: OpShl<StrongAlias<T, u32>, T, u32>,
{
    #[inline(always)]
    unsafe fn print_value(value: Ptr<StrongAlias<T, u32>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_3::<StrongAlias<T, u32>, T, u32>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<UseCounterFeature, UseCounterFeature>: print_value(value: UseCounterFeature, os: Ptr<ostream>) = Self::print_value_use_counter_feature);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<PromiseState, PromiseState>: print_value(value: PromiseState, os: Ptr<ostream>) = Self::print_value_promise_state);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<SourceLocation, SourceLocation>: print_value(value: SourceLocation, os: Ptr<ostream>) = Self::print_value_source_location);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Flag1, Flag1>: print_value(value: Flag1, os: Ptr<ostream>) = Self::print_value_flag1);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<TestFlag, TestFlag>: print_value(value: TestFlag, os: Ptr<ostream>) = Self::print_value_test_flag);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Option_, Option_>: print_value(value: Option_, os: Ptr<ostream>) = Self::print_value_option);
rt::forward!(StreamPrinter as PrintValue<AddressRegion, AddressRegion>: print_value(value: AddressRegion, os: Ptr<ostream>) = Self::print_value::<AddressRegion>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<SharedFlag, SharedFlag>: print_value(value: SharedFlag, os: Ptr<ostream>) = Self::print_value::<SharedFlag>);
rt::forward!(StreamPrinter as PrintValue<Ptr<Time>, Time>: print_value(value: Ptr<Time>, os: Ptr<ostream>) = Self::print_value::<Ptr<Time>>);
rt::forward!(StreamPrinter as PrintValue<AllocationSpace, AllocationSpace>: print_value(value: AllocationSpace, os: Ptr<ostream>) = Self::print_value::<AllocationSpace>);

impl<T: Copy> PrintValue<T, u8> for StreamPrinter
where
    Ptr<ostream>: operator::OpShl<T>,
{
    #[inline(always)]
    unsafe fn print_value(value: T, os: Ptr<ostream>) { StreamPrinter::print_value::<T>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<BranchHint, BranchHint>: print_value(value: BranchHint, os: Ptr<ostream>) = Self::print_value::<BranchHint>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ElementsKind, ElementsKind>: print_value(value: ElementsKind, os: Ptr<ostream>) = Self::print_value::<ElementsKind>);
rt::forward!(StreamPrinter as PrintValue<ExtendedMapKind, ExtendedMapKind>: print_value(value: ExtendedMapKind, os: Ptr<ostream>) = Self::print_value::<ExtendedMapKind>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ExternalReference, ExternalReference>: print_value(value: ExternalReference, os: Ptr<ostream>) = Self::print_value::<ExternalReference>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<FunctionSyntaxKind, FunctionSyntaxKind>: print_value(value: FunctionSyntaxKind, os: Ptr<ostream>) = Self::print_value::<FunctionSyntaxKind>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<InstanceType, InstanceType>: print_value(value: InstanceType, os: Ptr<ostream>) = Self::print_value::<InstanceType>);
rt::forward!(StreamPrinter as PrintValue<LanguageMode, LanguageMode>: print_value(value: LanguageMode, os: Ptr<ostream>) = Self::print_value::<LanguageMode>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<MachineRepresentation, MachineRepresentation>: print_value(value: MachineRepresentation, os: Ptr<ostream>) = Self::print_value::<MachineRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<MachineType, MachineType>: print_value(value: MachineType, os: Ptr<ostream>) = Self::print_value::<MachineType>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<FunctionId, FunctionId>: print_value(value: FunctionId, os: Ptr<ostream>) = Self::print_value::<FunctionId>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ScopeType, ScopeType>: print_value(value: ScopeType, os: Ptr<ostream>) = Self::print_value::<ScopeType>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<VariableAllocationInfo, VariableAllocationInfo>: print_value(value: VariableAllocationInfo, os: Ptr<ostream>) = Self::print_value::<VariableAllocationInfo>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<AddressingMode>, AddressingMode>: print_value(value: Ptr<AddressingMode>, os: Ptr<ostream>) = Self::print_value::<Ptr<AddressingMode>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<ArchOpcode>, ArchOpcode>: print_value(value: Ptr<ArchOpcode>, os: Ptr<ostream>) = Self::print_value::<Ptr<ArchOpcode>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<ElementAccess>, ElementAccess>: print_value(value: Ptr<ElementAccess>, os: Ptr<ostream>) = Self::print_value::<Ptr<ElementAccess>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<FieldAccess>, FieldAccess>: print_value(value: Ptr<FieldAccess>, os: Ptr<ostream>) = Self::print_value::<Ptr<FieldAccess>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<FlagsCondition>, FlagsCondition>: print_value(value: Ptr<FlagsCondition>, os: Ptr<ostream>) = Self::print_value::<Ptr<FlagsCondition>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<FlagsMode>, FlagsMode>: print_value(value: Ptr<FlagsMode>, os: Ptr<ostream>) = Self::print_value::<Ptr<FlagsMode>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<FrameStateInfo>, FrameStateInfo>: print_value(value: Ptr<FrameStateInfo>, os: Ptr<ostream>) = Self::print_value::<Ptr<FrameStateInfo>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<IfValueParameters>, IfValueParameters>: print_value(value: Ptr<IfValueParameters>, os: Ptr<ostream>) = Self::print_value::<Ptr<IfValueParameters>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<IrOpcodeValue, IrOpcodeValue>: print_value(value: IrOpcodeValue, os: Ptr<ostream>) = Self::print_value::<IrOpcodeValue>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<NumberOperationHint, NumberOperationHint>: print_value(value: NumberOperationHint, os: Ptr<ostream>) = Self::print_value::<NumberOperationHint>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<StoreRepresentation, StoreRepresentation>: print_value(value: StoreRepresentation, os: Ptr<ostream>) = Self::print_value::<StoreRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<WasmTypeCheckConfig>, WasmTypeCheckConfig>: print_value(value: Ptr<WasmTypeCheckConfig>, os: Ptr<ostream>) = Self::print_value::<Ptr<WasmTypeCheckConfig>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<WriteBarrierKind, WriteBarrierKind>: print_value(value: WriteBarrierKind, os: Ptr<ostream>) = Self::print_value::<WriteBarrierKind>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<SharedOperator>, SharedOperator>: print_value(value: Ptr<SharedOperator>, os: Ptr<ostream>) = Self::print_value::<Ptr<SharedOperator>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<js_operator_unittest::SharedOperator>, js_operator_unittest::SharedOperator>: print_value(value: Ptr<js_operator_unittest::SharedOperator>, os: Ptr<ostream>) = Self::print_value::<Ptr<js_operator_unittest::SharedOperator>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<PureOperator>, PureOperator>: print_value(value: Ptr<PureOperator>, os: Ptr<ostream>) = Self::print_value::<Ptr<PureOperator>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<BinaryOperation, BinaryOperation>: print_value(value: BinaryOperation, os: Ptr<ostream>) = Self::print_value::<BinaryOperation>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<LoadWithToInt64Extension, LoadWithToInt64Extension>: print_value(value: LoadWithToInt64Extension, os: Ptr<ostream>) = Self::print_value::<LoadWithToInt64Extension>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<MemoryAccess, MemoryAccess>: print_value(value: MemoryAccess, os: Ptr<ostream>) = Self::print_value::<MemoryAccess>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<AddOrSub128>, AddOrSub128>: print_value(value: Ptr<AddOrSub128>, os: Ptr<ostream>) = Self::print_value::<Ptr<AddOrSub128>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<BlockIndex, BlockIndex>: print_value(value: BlockIndex, os: Ptr<ostream>) = Self::print_value::<BlockIndex>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<BoundedLoop>, BoundedLoop>: print_value(value: Ptr<BoundedLoop>, os: Ptr<ostream>) = Self::print_value::<Ptr<BoundedLoop>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<BoundedPartialLoop>, BoundedPartialLoop>: print_value(value: Ptr<BoundedPartialLoop>, os: Ptr<ostream>) = Self::print_value::<Ptr<BoundedPartialLoop>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ComparisonOpKind, ComparisonOpKind>: print_value(value: ComparisonOpKind, os: Ptr<ostream>) = Self::print_value::<ComparisonOpKind>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<MemoryRepresentation, MemoryRepresentation>: print_value(value: MemoryRepresentation, os: Ptr<ostream>) = Self::print_value::<MemoryRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<OpIndex, OpIndex>: print_value(value: OpIndex, os: Ptr<ostream>) = Self::print_value::<OpIndex>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<OverflowBinopOp>, OverflowBinopOp>: print_value(value: Ptr<OverflowBinopOp>, os: Ptr<ostream>) = Self::print_value::<Ptr<OverflowBinopOp>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<Type>, Type>: print_value(value: Ptr<Type>, os: Ptr<ostream>) = Self::print_value::<Ptr<Type>>);
rt::forward!(StreamPrinter as PrintValue<Ptr<Bytecode>, Bytecode>: print_value(value: Ptr<Bytecode>, os: Ptr<ostream>) = Self::print_value::<Ptr<Bytecode>>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<AddressType, AddressType>: print_value(value: AddressType, os: Ptr<ostream>) = Self::print_value::<AddressType>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<LiftoffRegList, LiftoffRegList>: print_value(value: LiftoffRegList, os: Ptr<ostream>) = Self::print_value::<LiftoffRegList>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ValueType, ValueType>: print_value(value: ValueType, os: Ptr<ostream>) = Self::print_value::<ValueType>);

impl<T: Copy> PrintValue<Flags<T, u32, u32>, Flags<T, u32, u32>> for StreamPrinter {
    #[inline(always)]
    unsafe fn print_value(value: Flags<T, u32, u32>, os: Ptr<ostream>) {
        StreamPrinter::print_value_flags::<T>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>: print_value(value: Flags<OperatorProperty, u8>, os: Ptr<ostream>) = Self::print_value_operator_property_flags);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<MemoryProtectionKeyPermission, MemoryProtectionKeyPermission>: print_value(value: MemoryProtectionKeyPermission, os: Ptr<ostream>) = Self::print_value_memory_protection_key_permission);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<FlagValue<u32>, FlagValue<u32>>: print_value(value: FlagValue<u32>, os: Ptr<ostream>) = Self::print_value_u32);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<HeapEntryType, HeapEntryType>: print_value(value: HeapEntryType, os: Ptr<ostream>) = Self::print_value_heap_entry_type);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<HeapGraphEdgeType, HeapGraphEdgeType>: print_value(value: HeapGraphEdgeType, os: Ptr<ostream>) = Self::print_value_heap_graph_edge_type);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<MemoryReducerId, MemoryReducerId>: print_value(value: MemoryReducerId, os: Ptr<ostream>) = Self::print_value_memory_reducer_id);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ParseRestriction, ParseRestriction>: print_value(value: ParseRestriction, os: Ptr<ostream>) = Self::print_value_parse_restriction);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<RoundingMode, RoundingMode>: print_value(value: RoundingMode, os: Ptr<ostream>) = Self::print_value_rounding_mode);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<ScopeInfoFlags, ScopeInfoFlags>: print_value(value: ScopeInfoFlags, os: Ptr<ostream>) = Self::print_value_scope_info_flags);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintValue<TNode<T>, TNode<T>> for StreamPrinter {
    #[inline(always)]
    unsafe fn print_value(value: TNode<T>, os: Ptr<ostream>) { StreamPrinter::print_value_t_node::<T>(value, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintValue<Tagged<T>, Tagged<T>> for StreamPrinter {
    #[inline(always)]
    unsafe fn print_value(value: Tagged<T>, os: Ptr<ostream>) { StreamPrinter::print_value_tagged::<T>(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<TaggedHeapObject, TaggedHeapObject>: print_value(value: TaggedHeapObject, os: Ptr<ostream>) = Self::print_value_heap_object);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintValue<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, TaggedReadOnly<ReadOnly<T>, Tagged<T>>>
    for StreamPrinter
{
    #[inline(always)]
    unsafe fn print_value(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_read_only::<T>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<TaggedUnion<Number, TaggedObject>, TaggedUnion<Number, TaggedObject>>: print_value(value: TaggedUnion<Number, TaggedObject>, os: Ptr<ostream>) = Self::print_value_number);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<VariableLocation, VariableLocation>: print_value(value: VariableLocation, os: Ptr<ostream>) = Self::print_value_variable_location);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<DeoptimizeParameters>, DeoptimizeParameters>: print_value(value: Ptr<DeoptimizeParameters>, os: Ptr<ostream>) = Self::print_value_4::<DeoptimizeParameters>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<Ptr<SourcePosition>, SourcePosition>: print_value(value: Ptr<SourcePosition>, os: Ptr<ostream>) = Self::print_value_4::<SourcePosition>);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<DisplacementMode, DisplacementMode>: print_value(value: DisplacementMode, os: Ptr<ostream>) = Self::print_value_displacement_mode);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<InstructionOperandKind, InstructionOperandKind>: print_value(value: InstructionOperandKind, os: Ptr<ostream>) = Self::print_value_instruction_operand_kind);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<OperatorProperty, OperatorProperty>: print_value(value: OperatorProperty, os: Ptr<ostream>) = Self::print_value_operator_property);

#[cfg(feature = "unittests")]
impl<const N: usize> PrintValue<Ptr<FloatType<N>>, FloatType<N>> for StreamPrinter {
    #[inline(always)]
    unsafe fn print_value(value: Ptr<FloatType<N>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_2::<FloatType<N>>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> PrintValue<Ptr<WordType<N>>, WordType<N>> for StreamPrinter {
    #[inline(always)]
    unsafe fn print_value(value: Ptr<WordType<N>>, os: Ptr<ostream>) {
        StreamPrinter::print_value_2::<WordType<N>>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<RegisterRepresentation, RegisterRepresentation>: print_value(value: RegisterRepresentation, os: Ptr<ostream>) = Self::print_value_register_representation);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<CanonicalTypeIndex, CanonicalTypeIndex>: print_value(value: CanonicalTypeIndex, os: Ptr<ostream>) = Self::print_value_canonical_type_index);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<CompileType, CompileType>: print_value(value: CompileType, os: Ptr<ostream>) = Self::print_value_compile_type);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<IndependentHeapType, IndependentHeapType>: print_value(value: IndependentHeapType, os: Ptr<ostream>) = Self::print_value_independent_heap_type);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<IndependentValueType, IndependentValueType>: print_value(value: IndependentValueType, os: Ptr<ostream>) = Self::print_value_independent_value_type);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<TrapHandlerStyle, TrapHandlerStyle>: print_value(value: TrapHandlerStyle, os: Ptr<ostream>) = Self::print_value_trap_handler_style);
#[cfg(feature = "unittests")]
rt::forward!(StreamPrinter as PrintValue<WasmDebugSymbolsType, WasmDebugSymbolsType>: print_value(value: WasmDebugSymbolsType, os: Ptr<ostream>) = Self::print_value_wasm_debug_symbols_type);
rt::forward!(StreamPrinter as PrintValue<Ptr<u32>, u32>: print_value(value: Ptr<u32>, os: Ptr<ostream>) = Self::print_value_5::<u32>);
rt::forward!(StreamPrinter as PrintValue<Ptr<usize>, usize>: print_value(value: Ptr<usize>, os: Ptr<ostream>) = Self::print_value_5::<usize>);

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
    pub unsafe fn print_value(value: isize, os: Ptr<ostream>) { os.shl_isize(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawBytesPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl RawBytesPrinter {
    /// SFINAE on `sizeof` to make sure we have a complete type.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print_value<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
        // Load bearing cast to void* to support iOS
        print_bytes_in_object_to(value.cast(), size_of::<T>(), os);
    }
}

pub trait PrintValue<T, T_2>: Sized {
    unsafe fn print_value(value: T, os: Ptr<ostream>);
}

pub trait PrintValueWithValue<T>: Sized {
    unsafe fn print_value(p: Option<T>, os: Ptr<ostream>);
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
pub unsafe fn print_with_fallback_ptr<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
    PointerPrinter::print_value(value, os);
}

#[cfg(feature = "testing")]
pub unsafe fn print_with_fallback_2<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
    RawBytesPrinter::print_value(value, os);
}

pub unsafe fn print_with_fallback_void(value: Ptr<rt::c_void>, os: Ptr<ostream>) {
    PointerPrinter::print_value_void(value, os);
}

pub unsafe fn print_with_fallback<T_2: Copy, T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    U: PrintValue<T, T_2>,
{
    <U as PrintValue<T, T_2>>::print_value(value, os);
}

pub unsafe fn print_with_fallback_3<T: Copy>(value: T, os: Ptr<ostream>)
where
    ostream: Shl<T>,
{
    StreamPrinter::print_value_6(value, os);
}

pub unsafe fn print_with_fallback_4<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    Ptr<ostream>: string_format::OpShl<T, U>,
{
    StreamPrinter::print_value_7::<_, U>(value, os);
}

pub unsafe fn print_with_fallback_5(value: u32, os: Ptr<ostream>) { StreamPrinter::print_value_8(value, os); }

pub unsafe fn print_with_fallback_fn<T: Copy>(value: Option<T>, os: Ptr<ostream>)
where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    <FunctionPointerPrinter as PrintValueWithValue<T>>::print_value(value, os);
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<Foo>> as PrintWithFallback<Ptr<Foo>>: print_with_fallback(value: Self, os: Ptr<ostream>) = print_with_fallback_foo);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<[GCInfo; 0]> as PrintWithFallback<[GCInfo; 0]>: print_with_fallback(value: Self, os: Ptr<ostream>) = print_with_fallback_gc_info);
#[cfg(feature = "unittests")]
rt::forward!(StackSlot as PrintWithFallback<StackSlot>: print_with_fallback(value: Self, os: Ptr<ostream>) = print_with_fallback_stack_slot);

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
    pub unsafe fn format<T: Copy>(ret: Ptr<string>, value: Ptr<Ptr<T>>) { print_to_string_ptr(ret, value); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_4<ToPrint: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>) { print_to_string_4(ret, value); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_2<ToPrint: Copy, T: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        T: gmock_spec_builders::Print<ToPrint>,
    {
        print_to_string::<_, UniversalTersePrinter, T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_str(ret: Ptr<string>, value: Ptr<Ptr<u8>>) { print_to_string_str(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_3<T: Copy, U: Copy>(ret: Ptr<string>, value: T)
    where
        U: gmock_spec_builders::Print<T>,
    {
        print_to_string_3::<T, U>(ret, value);
    }

    #[inline]
    pub unsafe fn format_5<ToPrint: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        ostream: Shl<ToPrint>,
    {
        print_to_string_2(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_i8(ret: Ptr<string>, value: Ptr<i8>) { print_to_string_i8(ret, value); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn format_ptrrtcvoid(ret: Ptr<string>, value: Ptr<Ptr<rt::c_void>>) {
        print_to_string_ptrrtcvoid(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_optional<T: Copy>(ret: Ptr<string>, value: Ptr<optional_2<T>>)
    where
        ostream: Shl<T>,
    {
        print_to_string_optional(ret, value);
    }

    #[inline]
    pub unsafe fn format_6<ToPrint: Copy, T: Copy, U: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        Ptr<ToPrint>: PrintTo<T, U>,
    {
        print_to_string_5::<_, T, U>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_string(ret: Ptr<string>, value: Ptr<string>) { print_to_string_string(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_u8_ptr(ret: Ptr<string>, value: Ptr<Ptr<u8>>) { print_to_string_u8_ptr(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_u8(ret: Ptr<string>, value: Ptr<u8>) { print_to_string_u8(ret, value); }

    #[inline]
    pub unsafe fn format_7<ToPrint: Copy, T: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        Ptr<ostream>: string_format::OpShl<Ptr<ToPrint>, T>,
    {
        print_to_string_6::<_, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_8(ret: Ptr<string>, value: Ptr<u32>) { print_to_string_7(ret, value); }
}

#[cfg(feature = "testing")]
impl<ToPrint: Copy, T: Copy> Format<ToPrint, T> for FormatForComparison
where
    T: gmock_spec_builders::Print<ToPrint>,
{
    #[inline(always)]
    unsafe fn format(ret: Ptr<string>, value: Ptr<ToPrint>) { FormatForComparison::format_2::<ToPrint, T>(ret, value) }
}

/// Array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonArray<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: PhantomData<(ToPrint, OtherOperand)>,
}

impl<const N: usize, OtherOperand: Copy> FormatForComparisonArray<[i8; N], OtherOperand> {
    #[inline]
    pub unsafe fn format<T: Copy>(ret: Ptr<string>, value: Ptr<i8>)
    where
        T: Format<i8, ()>,
    {
        <T as Format<i8, ()>>::format(ret, value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FormatForComparisonArray<[i32; 3], Ptr<i32>> {
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<i32>) { FormatForComparison::format(ret, value.p()); }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> FormatForComparisonArray<[u8; N], Ptr<u8>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<u8>) { FormatForComparison::format_str(ret, value.p()); }
}

pub trait Format<T, U>: Sized {
    unsafe fn format(ret: Ptr<string>, value: Ptr<T>);
}

impl<const N: usize, OtherOperand: Copy, T: Copy> FormatStr<i8, T> for FormatForComparisonArray<[i8; N], OtherOperand>
where
    T: Format<i8, ()>,
{
    #[inline(always)]
    unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) {
        FormatForComparisonArray::<[i8; N], OtherOperand>::format::<T>(ret, value)
    }
}

impl FormatStr<i32, ()> for FormatForComparisonArray<[i32; 3], Ptr<i32>> {
    #[inline(always)]
    unsafe fn format(ret: Ptr<string>, value: Ptr<i32>) {
        FormatForComparisonArray::<[i32; 3], Ptr<i32>>::format(ret, value)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FormatStr<u8, ()> for FormatForComparisonArray<[u8; N], Ptr<u8>> {
    #[inline(always)]
    unsafe fn format(ret: Ptr<string>, value: Ptr<u8>) {
        FormatForComparisonArray::<[u8; N], Ptr<u8>>::format(ret, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonPtrI8<OtherOperand> {
    pub _empty: u8,
    pub _of: PhantomData<OtherOperand>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> Format<i8, ()> for FormatForComparisonPtrI8<Ptr<T>> {
    #[inline(always)]
    unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) { FormatForComparisonPtrI8::<Ptr<T>>::format(ret, value) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FormatForComparisonPtrI8<Ptr<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) {
        print_to_string::<Ptr<rt::c_void>, UniversalTersePrinter, UniversalPrinter>(ret, Ptr::to(&mut value.cast()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonPtr<OtherOperand> {
    pub _empty: u8,
    pub _of: PhantomData<OtherOperand>,
}

#[cfg(feature = "unittests")]
impl<OtherOperand: Copy> Format<i8, ()> for FormatForComparisonPtr<OtherOperand> {
    #[inline(always)]
    unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) { FormatForComparisonPtr::<OtherOperand>::format(ret, value) }
}

#[cfg(not(feature = "libv8.so"))]
impl<OtherOperand: Copy> FormatForComparisonPtr<OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) {
        print_to_string::<Ptr<rt::c_void>, UniversalTersePrinter, UniversalPrinter>(ret, Ptr::to(&mut value.cast()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonI8 {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
rt::forward!(FormatForComparisonI8 as Format<i8, ()>: format(ret: Ptr<string>, value: Ptr<i8>) = Self::format);

#[cfg(not(feature = "libv8.so"))]
impl FormatForComparisonI8 {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) {
        print_to_string::<_, UniversalTersePrinterStr, _>(ret, value.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonStr {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
rt::forward!(FormatForComparisonStr as Format<i8, ()>: format(ret: Ptr<string>, value: Ptr<i8>) = Self::format);

#[cfg(not(feature = "libv8.so"))]
impl FormatForComparisonStr {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<i8>) {
        print_to_string::<_, UniversalTersePrinterStr, _>(ret, value.p());
    }
}

pub trait FormatStr<T, U>: Sized {
    unsafe fn format(ret: Ptr<string>, value: Ptr<T>);
}

#[cfg(not(feature = "libv8.so"))]
/// Formats a comparison assertion (e.g. ASSERT_EQ, EXPECT_LT, and etc)
/// operand to be used in a failure message.  The type (but not value)
/// of the other operand may affect the format.  This allows us to
/// print a char* as a raw pointer when it is compared against another
/// char* or void*, and print it as a C string when it is compared
/// against an std::string object, for example.
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn format_for_comparison_failure_message_ptr<T: Copy, U: Copy>(ret: Ptr<string>, value: Ptr<Ptr<T>>, p2: U) {
    FormatForComparison::format(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_4<T1: Copy, T2: Copy>(
    ret: Ptr<string>,
    value: Ptr<T1>,
    p2: Ptr<T2>,
) {
    FormatForComparison::format_4(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<string>,
    value: Ptr<T>,
    p2: U,
) where
    V: Format<T, W>,
{
    <V as Format<T, W>>::format(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_array<T2: Copy, T: Copy, const N: usize, U: Copy>(
    ret: Ptr<string>,
    value: Ptr<[T; N]>,
    p2: Ptr<T2>,
) where
    FormatForComparisonArray<[T; N], T2>: FormatStr<T, U>,
{
    <FormatForComparisonArray<[T; N], T2> as FormatStr<T, U>>::format(ret, value.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_str<T2: Copy>(ret: Ptr<string>, value: Ptr<Ptr<u8>>, p2: Ptr<T2>) {
    FormatForComparison::format_str(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_3<T: Copy, U: Copy, V: Copy>(ret: Ptr<string>, value: T, p2: U)
where
    V: gmock_spec_builders::Print<T>,
{
    FormatForComparison::format_3::<T, V>(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_2<T1: Copy, T2: Copy>(ret: Ptr<string>, value: Ptr<T1>, p2: Ptr<T2>)
where
    ostream: Shl<T1>,
{
    FormatForComparison::format_5(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_i8<T2: Copy>(ret: Ptr<string>, value: Ptr<i8>, p2: Ptr<T2>) {
    FormatForComparison::format_i8(ret, value);
}

#[cfg(feature = "testing")]
pub unsafe fn format_for_comparison_failure_message_ptrrtcvoid<T2: Copy>(
    ret: Ptr<string>,
    value: Ptr<Ptr<rt::c_void>>,
    p2: Ptr<T2>,
) {
    FormatForComparison::format_ptrrtcvoid(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_optional<T: Copy, U: Copy>(
    ret: Ptr<string>,
    value: Ptr<optional_2<T>>,
    p2: U,
) where
    ostream: Shl<T>,
{
    FormatForComparison::format_optional(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_5<T1: Copy, T2: Copy, T: Copy, U: Copy>(
    ret: Ptr<string>,
    value: Ptr<T1>,
    p2: Ptr<T2>,
) where
    Ptr<T1>: PrintTo<T, U>,
{
    FormatForComparison::format_6::<_, T, U>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_string<T2: Copy>(
    ret: Ptr<string>,
    value: Ptr<string>,
    p2: Ptr<T2>,
) {
    FormatForComparison::format_string(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8_ptr<T2: Copy>(
    ret: Ptr<string>,
    value: Ptr<Ptr<u8>>,
    p2: Ptr<T2>,
) {
    FormatForComparison::format_u8_ptr(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8<T2: Copy>(ret: Ptr<string>, value: Ptr<u8>, p2: Ptr<T2>) {
    FormatForComparison::format_u8(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_6<T1: Copy, T2: Copy, T: Copy>(
    ret: Ptr<string>,
    value: Ptr<T1>,
    p2: Ptr<T2>,
) where
    Ptr<ostream>: string_format::OpShl<Ptr<T1>, T>,
{
    FormatForComparison::format_7::<_, T>(ret, value);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn format_for_comparison_failure_message_7<T2: Copy>(ret: Ptr<string>, value: Ptr<u32>, p2: Ptr<T2>) {
    FormatForComparison::format_8(ret, value);
}

pub trait PrintWithFallback<T>: Sized {
    unsafe fn print_with_fallback(value: Self, os: Ptr<ostream>);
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
pub unsafe fn print_to_ptr<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) { print_with_fallback_ptr(value, os); }

#[cfg(feature = "testing")]
pub unsafe fn print_to_2<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) { print_with_fallback_2(value, os); }

pub unsafe fn print_to_void(value: Ptr<rt::c_void>, os: Ptr<ostream>) { print_with_fallback_void(value, os); }

pub unsafe fn print_to<T_2: Copy, T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    U: PrintValue<T, T_2>,
{
    print_with_fallback::<T_2, _, U>(value, os);
}

pub unsafe fn print_to_5<T_2: Copy, T: Copy>(value: T, os: Ptr<ostream>)
where
    T: PrintWithFallback<T_2>,
{
    <T as PrintWithFallback<T_2>>::print_with_fallback(value, os);
}

pub unsafe fn print_to_3<T: Copy>(value: T, os: Ptr<ostream>)
where
    ostream: Shl<T>,
{
    print_with_fallback_3(value, os);
}

pub unsafe fn print_to_4<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    Ptr<ostream>: string_format::OpShl<T, U>,
{
    print_with_fallback_4::<_, U>(value, os);
}

pub unsafe fn print_to_6(value: u32, os: Ptr<ostream>) { print_with_fallback_5(value, os); }

pub unsafe fn print_to_fn<T: Copy>(value: Option<T>, os: Ptr<ostream>)
where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    print_with_fallback_fn::<T>(value, os);
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_i8(c: i8, os: Ptr<ostream>) {
    // When printing a plain char, we always treat it as unsigned.  This
    // way, the output won't be affected by whether the compiler thinks
    // char is signed or not.
    gtest_printers::print_to(c as u8, os);
}

/// Overloads for other simple built-in types.
#[inline]
pub unsafe fn print_to_bool(x: bool, os: Ptr<ostream>) { print_str(os, if x { c"true".p() } else { c"false".p() }); }

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_f32(f: f32, os: Ptr<ostream>) {
    let old_precision = rt::virtual_base::<ostream, ios_base>(os, -3).precision();
    rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(appropriate_resolution_f32(f) as isize);
    os.shl_f32(f);
    rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(old_precision);
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_f64(d: f64, os: Ptr<ostream>) {
    let old_precision = rt::virtual_base::<ostream, ios_base>(os, -3).precision();
    rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(appropriate_resolution_f64(d) as isize);
    os.shl_f64(d);
    rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(old_precision);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_i8_ptr(s: Ptr<i8>, os: Ptr<ostream>) { gtest_printers::print_to_str(s, os); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_str(s: Ptr<u8>, os: Ptr<ostream>) { print_to_void(s.cast(), os); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_u8(s: Ptr<u8>, os: Ptr<ostream>) { print_to_void(s.cast(), os); }

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_string_(s: Ptr<string>, os: Ptr<ostream>) { print_string_to(s.to_basic_string_view(), os); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_string_view(s: string_view, os: Ptr<ostream>) { print_string_to(s, os); }

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn print_to_wstring(s: Ptr<wstring>, os: Ptr<ostream>) {
    print_wide_string_to(s.to_basic_string_view(), os);
}

#[inline]
pub unsafe fn print_to_ptrrtcvoid(p1: Ptr<rt::c_void>, os: Ptr<ostream>) { print_str(os, c"(nullptr)".p()); }

#[cfg(feature = "testing")]
pub unsafe fn print_smart_pointer<T: Copy, U: Copy>(ptr: Ptr<unique_ptr<T, U>>, os: Ptr<ostream>, p3: i32) {
    if eq_unique_ptr(*ptr, Ptr::null()) {
        print_str(os, c"(nullptr)".p());
    } else {
        print_str(print_str(os, c"(ptr = ".p()).shl_void(ptr.get().cast()), c", value = ".p());
        UniversalPrinter::print_3((*ptr).deref(), os);
        print_str(os, c")".p());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<unique_ptr<i32, default_delete<i32>>> as PrintSmartPointer: print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32) = print_smart_pointer_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<unique_ptr<IdleTask, default_delete<IdleTask>>> as PrintSmartPointer: print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32) = print_smart_pointer::<IdleTask, default_delete<IdleTask>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<unique_ptr<Task, default_delete<Task>>> as PrintSmartPointer: print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32) = print_smart_pointer::<Task, default_delete<Task>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<unique_ptr<PropertyIterator, default_delete<PropertyIterator>>> as PrintSmartPointer: print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32) = print_smart_pointer::<PropertyIterator, default_delete<PropertyIterator>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<unique_ptr<BackingStore, default_delete<BackingStore>>> as PrintSmartPointer: print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32) = print_smart_pointer::<BackingStore, default_delete<BackingStore>>);

#[cfg(feature = "wasm_api_tests")]
impl<T: Copy> PrintSmartPointer for Ptr<unique_ptr<T, destroyer>> {
    #[inline(always)]
    unsafe fn print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32) {
        print_smart_pointer::<T, destroyer>(ptr, os, p3)
    }
}

pub trait PrintSmartPointer: Sized {
    unsafe fn print_smart_pointer(ptr: Self, os: Ptr<ostream>, p3: i32);
}

pub unsafe fn print_to_unique_ptr<T: Copy, D: Copy>(ptr: Ptr<unique_ptr<T, D>>, os: Ptr<ostream>)
where
    Ptr<unique_ptr<T, D>>: PrintSmartPointer,
{
    <Ptr<unique_ptr<T, D>> as PrintSmartPointer>::print_smart_pointer(ptr, os, 0);
}

impl<T: Copy, D: Copy> PrintTo<T, D> for Ptr<unique_ptr<T, D>>
where
    Self: PrintSmartPointer,
{
    #[inline(always)]
    unsafe fn print_to(ptr: Self, os: Ptr<ostream>) { print_to_unique_ptr::<T, D>(ptr, os) }
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_tuple_1_2<T: Copy, U: Copy, V: Copy>(
    t: Ptr<T>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) where
    UniversalPrinter: gmock_spec_builders::Print<U>,
    Ptr<T>: Get<U, V>,
{
    <UniversalPrinter as gmock_spec_builders::Print<U>>::print(*<Ptr<T> as Get<U, V>>::get(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to<T: Copy, U: Copy, V: Copy>(t: Ptr<T>, p2: integral_constant<usize>, os: Ptr<ostream>)
where
    UniversalPrinter: gmock_spec_builders::Print<U> + gmock_spec_builders::Print<V>,
    Ptr<T>: Get<U, V> + Get_2<V, U>,
{
    print_tuple_to_tuple_1_2::<_, U, V>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    <UniversalPrinter as gmock_spec_builders::Print<V>>::print(*<Ptr<T> as Get_2<V, U>>::get(t), os);
}

pub trait PrintTupleTo<const I: usize>: Sized {
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_tuple_1<T: Copy, U: Copy>(t: Ptr<T>, p2: integral_constant<usize>, os: Ptr<ostream>)
where
    Ptr<T>: fast_hash::Get<U, U>,
{
    UniversalPrinter::print_3(<Ptr<T> as fast_hash::Get<U, U>>::get(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_unique_ptr_1<T: Copy>(
    t: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) where
    Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
{
    UniversalPrinter::print_4(get_copy_source_location_0(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_unique_ptr_2<T: Copy>(
    t: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) where
    Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
{
    print_tuple_to_unique_ptr_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinterRef::print(get_copy_source_location_1(t), os);
}

pub trait PrintTupleToTask: Sized {
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_tuple_2<T: Copy, U: Copy, V: Copy>(
    t: Ptr<tuple<T, U, V>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) where
    Ptr<tuple<T, U, V>>: PrintTupleToTask,
    UniversalPrinter: gmock_spec_builders::Print<U>,
{
    <Ptr<tuple<T, U, V>> as PrintTupleToTask>::print_tuple_to(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    <UniversalPrinter as gmock_spec_builders::Print<U>>::print(*get_copy_1_tuple(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_isolate_1<T: Copy, U: Copy>(t: Ptr<T>, p2: integral_constant<usize>, os: Ptr<ostream>)
where
    Ptr<T>: gmock_matchers::Get<Ptr<Isolate>, 0, Ptr<Isolate>, U>,
{
    UniversalPrinter::print_ptr(*<Ptr<T> as gmock_matchers::Get<Ptr<Isolate>, 0, Ptr<Isolate>, U>>::get(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_isolate_2<T: Copy>(
    t: Ptr<TupleIsolateLocal<Local<T>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_isolate_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_3(get_copy_local_1(t), os);
}

pub unsafe fn print_tuple_to_ptr<T: Copy>(t: Ptr<tuple_1<Ptr<T>>>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    UniversalPrinter::print_ptr(*get_copy_tuple_4(t), os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_node<const N: usize>(
    t: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) where
    Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: PrintTupleTo<N> + GetBool<Ptr<Node>, N>,
{
    <Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as PrintTupleTo<N>>::print_tuple_to(
        t,
        rt::zeroed!(integral_constant<usize>),
        os,
    );
    print_str(os, c", ".p());
    UniversalPrinter::print_ptr(
        *<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as GetBool<Ptr<Node>, N>>::get(t),
        os,
    );
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleBoolBool> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to::<TupleBoolBool, bool, bool>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleMachineRepresentationMachineType> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to::<TupleMachineRepresentationMachineType, MachineRepresentation, MachineType>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleMachineRepresentationWriteBarrierKind> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to::<TupleMachineRepresentationWriteBarrierKind, MachineRepresentation, WriteBarrierKind>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleValueTypeSharedFlagSharedFlagTag> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to::<TupleValueTypeSharedFlagSharedFlagTag, ValueType, SharedFlag>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleEmbedderStackState> as PrintTupleTo<1>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_tuple_1::<TupleEmbedderStackState, EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleGCConfig> as PrintTupleTo<1>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_tuple_1::<TupleGCConfig, GCConfig>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleFnFunctionRef> as PrintTupleTo<1>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_tuple_1::<TupleFnFunctionRef, FunctionRef<unsafe fn(usize) -> bool>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleF64> as PrintTupleTo<1>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_f64);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleI32TestCaseData> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_i32_2);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTupleTo<2> for Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>
where
    Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
{
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) {
        print_tuple_to_unique_ptr_2::<T>(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleTask> as PrintTupleToTask: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_task_1);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleTask> as PrintTupleTo<3>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_task_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_1_3> as PrintTupleTo<1>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_usize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleIsolateU32> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_isolate);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTupleTo<2> for Ptr<TupleIsolateLocal<Local<T>>> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) {
        print_tuple_to_isolate_2::<T>(t, p2, os)
    }
}

impl<T: Copy> PrintTupleTo<1> for Ptr<tuple_1<Ptr<T>>> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) {
        print_tuple_to_ptr::<T>(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleMachineRepresentationMachineRepresentation> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleParameterType> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_parameter_type_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>> as PrintTupleTo<3>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_node_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as PrintTupleTo<1>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_node_1_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_node::<1>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as PrintTupleTo<3>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_node::<2>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as PrintTupleTo<4>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_node::<3>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_2<Ptr<Node>, Ptr<Node>>> as PrintTupleTo<2>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_node_2_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple<ValueType, bool, SharedFlag>> as PrintTupleToTask: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_value_type_1);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple<ValueType, bool, SharedFlag>> as PrintTupleTo<3>: print_tuple_to(t: Self, p2: integral_constant<usize>, os: Ptr<ostream>) = print_tuple_to_value_type_3);

pub unsafe fn print_to_tuple<T: Copy, const N: usize>(t: Ptr<T>, os: Ptr<ostream>)
where
    Ptr<T>: PrintTupleTo<N>,
{
    print_str(os, c"(".p());
    <Ptr<T> as PrintTupleTo<N>>::print_tuple_to(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".p());
}

/// Overload for std::pair.
pub unsafe fn print_to_pair_i32(value: Ptr<pair<i32, i32>>, os: Ptr<ostream>) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print_2(value.first, os);
    print_str(os, c", ".p());
    UniversalPrinter::print_2(value.second, os);
    print_i8(os, b')' as i8);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_pair<T1: Copy>(value: Ptr<pair<T1, i32>>, os: Ptr<ostream>)
where
    StreamPrinter: PrintValue<T1, T1>,
{
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print::<T1, _, StreamPrinter>(value.first, os);
    print_str(os, c", ".p());
    UniversalPrinter::print_2(value.second, os);
    print_i8(os, b')' as i8);
}

impl PrintTo<i32, i32> for Ptr<pair<i32, i32>> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: Ptr<ostream>) { print_to_pair_i32(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<i32, pair<i32, i32>>> as PrintTo<i32, pair<i32, i32>>: print_to(value: Self, os: Ptr<ostream>) = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::print_to_pair_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<UseCounterFeature, i32>> as PrintTo<UseCounterFeature, i32>: print_to(value: Self, os: Ptr<ostream>) = print_to_pair::<UseCounterFeature>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<VariableAllocationInfo, i32>> as PrintTo<VariableAllocationInfo, i32>: print_to(value: Self, os: Ptr<ostream>) = print_to_pair::<VariableAllocationInfo>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<u32, u8>> as PrintTo<u32, u8>: print_to(value: Self, os: Ptr<ostream>) = print_to_pair_u32);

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
    pub unsafe fn print_ptr<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_ptr(value, os);
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print_3<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_2(value, os);
    }

    #[inline]
    pub unsafe fn print_void(value: Ptr<rt::c_void>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_void(value, os);
    }

    #[inline]
    pub unsafe fn print<T_2: Copy, T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
    where
        U: PrintValue<T, T_2>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to::<T_2, _, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<T_2: Copy, T: Copy>(value: T, os: Ptr<ostream>)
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
        print_to_5::<T_2, _>(value, os);
    }

    #[inline]
    pub unsafe fn print_2<T: Copy>(value: T, os: Ptr<ostream>)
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
        print_to_3(value, os);
    }

    #[inline]
    pub unsafe fn print_4<T: Copy, U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<T>: PrintTo<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <Ptr<T> as PrintTo<U, V>>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<T: Copy, const N: usize>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<T>: PrintTupleTo<N>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple::<_, N>(value, os);
    }

    #[inline]
    pub unsafe fn print_6<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
    where
        Ptr<ostream>: string_format::OpShl<T, U>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_4::<_, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_7(value: u32, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_6(value, os);
    }

    #[inline]
    pub unsafe fn print_fn<T: Copy>(value: Option<T>, os: Ptr<ostream>)
    where
        FunctionPointerPrinter: PrintValueWithValue<T>,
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

pub trait PrintTo<T, D>: Sized {
    unsafe fn print_to(ptr: Self, os: Ptr<ostream>);
}

#[cfg(feature = "testing")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<bool>: print(value: bool, os: Ptr<ostream>) = Self::print_bool);
#[cfg(feature = "testing")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<i8>: print(value: i8, os: Ptr<ostream>) = Self::print_i8);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<i8>>: print(value: Ptr<i8>, os: Ptr<ostream>) = Self::print_str);

#[cfg(feature = "testing")]
impl gmock_spec_builders::Print<Ptr<rt::c_void>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<rt::c_void>, os: Ptr<ostream>) { UniversalPrinter::print_void(value, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<DetailLevel>: print(value: DetailLevel, os: Ptr<ostream>) = Self::print::<DetailLevel, DetailLevel, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Print<Ptr<BasicCrossThreadPersistent<T, U>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<BasicCrossThreadPersistent<T, U>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<BasicCrossThreadPersistent<T, U>, Ptr<BasicCrossThreadPersistent<T, U>>, StreamPrinter>(
            value, os,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    gmock_spec_builders::Print<Ptr<BasicMember<T, U, V, DisabledCheckingPolicy, W>>> for UniversalPrinter
where
    MemberBase<W>: GetRaw,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<BasicMember<T, U, V, DisabledCheckingPolicy, W>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<
            BasicMember<T, U, V, DisabledCheckingPolicy, W>,
            Ptr<BasicMember<T, U, V, DisabledCheckingPolicy, W>>,
            StreamPrinter,
        >(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Print<Ptr<BasicPersistent<T, U>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<BasicPersistent<T, U>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<BasicPersistent<T, U>, Ptr<BasicPersistent<T, U>>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize> gmock_spec_builders::Print<Ptr<array<T, N>>> for UniversalPrinter
where
    ContainerPrinter: PrintValue<Ptr<array<T, N>>, array<T, N>>,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<array<T, N>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<array<T, N>, Ptr<array<T, N>>, ContainerPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<atomic<usize, __atomic_base<usize>>>>: print(value: Ptr<atomic<usize, __atomic_base<usize>>>, os: Ptr<ostream>) = Self::print::<atomic<usize, __atomic_base<usize>>, Ptr<atomic<usize, __atomic_base<usize>>>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<path>>: print(value: Ptr<path>, os: Ptr<ostream>) = Self::print::<path, Ptr<path>, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Print<Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>> for UniversalPrinter
where
    map<T, U, less<T>, allocator<pair<T, U>>>: Begin<T, U, __tree_node_2<__value_type<T, U>, pair<T, U>>>
        + End<T, U, __tree_node_2<__value_type<T, U>, pair<T, U>>>,
    Ptr<pair<T, U>>: PrintTo<T, U>,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<
            map<T, U, less<T>, allocator<pair<T, U>>>,
            Ptr<map<T, U, less<T>, allocator<pair<T, U>>>>,
            ContainerPrinter,
        >(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>>
    for UniversalPrinter
where
    ContainerPrinter: PrintValue<
            Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
            set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
        >,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<
            set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
            Ptr<set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>>,
            ContainerPrinter,
        >(value, os)
    }
}

#[cfg(feature = "unittests")]
impl gmock_spec_builders::Print<Ptr<span<i32>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<span<i32>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<span<i32>, Ptr<span<i32>>, ContainerPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<UnorderedSetString>>: print(value: Ptr<UnorderedSetString>, os: Ptr<ostream>) = Self::print::<UnorderedSetString, Ptr<UnorderedSetString>, ContainerPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<vector<T, allocator<T>>>> for UniversalPrinter
where
    ContainerPrinter: PrintValue<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<vector<T, allocator<T>>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<vector<T, allocator<T>>, Ptr<vector<T, allocator<T>>>, ContainerPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<UseCounterFeature>: print(value: UseCounterFeature, os: Ptr<ostream>) = Self::print::<UseCounterFeature, UseCounterFeature, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<PromiseState>: print(value: PromiseState, os: Ptr<ostream>) = Self::print::<PromiseState, PromiseState, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<SourceLocation>: print(value: SourceLocation, os: Ptr<ostream>) = Self::print::<SourceLocation, SourceLocation, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Flag1>: print(value: Flag1, os: Ptr<ostream>) = Self::print::<Flag1, Flag1, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<TestFlag>: print(value: TestFlag, os: Ptr<ostream>) = Self::print::<TestFlag, TestFlag, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Option_>: print(value: Option_, os: Ptr<ostream>) = Self::print::<Option_, Option_, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<AddressRegion>: print(value: AddressRegion, os: Ptr<ostream>) = Self::print::<AddressRegion, AddressRegion, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Print<Flags<T, U, U>> for UniversalPrinter
where
    StreamPrinter: PrintValue<Flags<T, U, U>, Flags<T, U, U>>,
{
    #[inline(always)]
    unsafe fn print(value: Flags<T, U, U>, os: Ptr<ostream>) {
        UniversalPrinter::print::<Flags<T, U, U>, Flags<T, U, U>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<MemoryProtectionKeyPermission>: print(value: MemoryProtectionKeyPermission, os: Ptr<ostream>) = Self::print::<MemoryProtectionKeyPermission, MemoryProtectionKeyPermission, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<StrongAlias<T, u32>>> for UniversalPrinter
where
    Ptr<ostream>: OpShl<StrongAlias<T, u32>, T, u32>,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<StrongAlias<T, u32>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<StrongAlias<T, u32>, Ptr<StrongAlias<T, u32>>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<SharedFlag>: print(value: SharedFlag, os: Ptr<ostream>) = Self::print::<SharedFlag, SharedFlag, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<Time>>: print(value: Ptr<Time>, os: Ptr<ostream>) = Self::print::<Time, Ptr<Time>, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<Vector<T>>> for UniversalPrinter
where
    ContainerPrinter: PrintValue<Ptr<Vector<T>>, Vector<T>>,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<Vector<T>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<Vector<T>, Ptr<Vector<T>>, ContainerPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<AllocationSpace>: print(value: AllocationSpace, os: Ptr<ostream>) = Self::print::<AllocationSpace, AllocationSpace, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<AtomicMemoryOrder>: print(value: AtomicMemoryOrder, os: Ptr<ostream>) = Self::print::<AtomicMemoryOrder, AtomicMemoryOrder, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<BranchHint>: print(value: BranchHint, os: Ptr<ostream>) = Self::print::<BranchHint, BranchHint, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ElementsKind>: print(value: ElementsKind, os: Ptr<ostream>) = Self::print::<ElementsKind, ElementsKind, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ExtendedMapKind>: print(value: ExtendedMapKind, os: Ptr<ostream>) = Self::print::<ExtendedMapKind, ExtendedMapKind, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ExternalReference>: print(value: ExternalReference, os: Ptr<ostream>) = Self::print::<ExternalReference, ExternalReference, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<FlagValue<u32>>: print(value: FlagValue<u32>, os: Ptr<ostream>) = Self::print::<FlagValue<u32>, FlagValue<u32>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<FunctionSyntaxKind>: print(value: FunctionSyntaxKind, os: Ptr<ostream>) = Self::print::<FunctionSyntaxKind, FunctionSyntaxKind, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<HeapEntryType>: print(value: HeapEntryType, os: Ptr<ostream>) = Self::print::<HeapEntryType, HeapEntryType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<HeapGraphEdgeType>: print(value: HeapGraphEdgeType, os: Ptr<ostream>) = Self::print::<HeapGraphEdgeType, HeapGraphEdgeType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<InstanceType>: print(value: InstanceType, os: Ptr<ostream>) = Self::print::<InstanceType, InstanceType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<LanguageMode>: print(value: LanguageMode, os: Ptr<ostream>) = Self::print::<LanguageMode, LanguageMode, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<MachineRepresentation>: print(value: MachineRepresentation, os: Ptr<ostream>) = Self::print::<MachineRepresentation, MachineRepresentation, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<MachineType>: print(value: MachineType, os: Ptr<ostream>) = Self::print::<MachineType, MachineType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<MemoryReducerId>: print(value: MemoryReducerId, os: Ptr<ostream>) = Self::print::<MemoryReducerId, MemoryReducerId, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ParseRestriction>: print(value: ParseRestriction, os: Ptr<ostream>) = Self::print::<ParseRestriction, ParseRestriction, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<RoundingMode>: print(value: RoundingMode, os: Ptr<ostream>) = Self::print::<RoundingMode, RoundingMode, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<FunctionId>: print(value: FunctionId, os: Ptr<ostream>) = Self::print::<FunctionId, FunctionId, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ScopeInfoFlags>: print(value: ScopeInfoFlags, os: Ptr<ostream>) = Self::print::<ScopeInfoFlags, ScopeInfoFlags, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ScopeType>: print(value: ScopeType, os: Ptr<ostream>) = Self::print::<ScopeType, ScopeType, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<TNode<T>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: TNode<T>, os: Ptr<ostream>) {
        UniversalPrinter::print::<TNode<T>, TNode<T>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Tagged<T>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Tagged<T>, os: Ptr<ostream>) {
        UniversalPrinter::print::<Tagged<T>, Tagged<T>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<TaggedHeapObject>: print(value: TaggedHeapObject, os: Ptr<ostream>) = Self::print::<TaggedHeapObject, TaggedHeapObject, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<TaggedReadOnly<ReadOnly<T>, Tagged<T>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<
            TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
            TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
            StreamPrinter,
        >(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<TaggedUnion<Number, TaggedObject>>: print(value: TaggedUnion<Number, TaggedObject>, os: Ptr<ostream>) = Self::print::<TaggedUnion<Number, TaggedObject>, TaggedUnion<Number, TaggedObject>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<VariableAllocationInfo>: print(value: VariableAllocationInfo, os: Ptr<ostream>) = Self::print::<VariableAllocationInfo, VariableAllocationInfo, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<VariableLocation>: print(value: VariableLocation, os: Ptr<ostream>) = Self::print::<VariableLocation, VariableLocation, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<ZoneVector<Ptr<T>>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<ZoneVector<Ptr<T>>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<ZoneVector<Ptr<T>>, Ptr<ZoneVector<Ptr<T>>>, ContainerPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<AddressingMode>>: print(value: Ptr<AddressingMode>, os: Ptr<ostream>) = Self::print::<AddressingMode, Ptr<AddressingMode>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<ArchOpcode>>: print(value: Ptr<ArchOpcode>, os: Ptr<ostream>) = Self::print::<ArchOpcode, Ptr<ArchOpcode>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<BasicBlock>>: print(value: Ptr<BasicBlock>, os: Ptr<ostream>) = Self::print::<BasicBlock, Ptr<BasicBlock>, ContainerPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<DeoptimizeParameters>>: print(value: Ptr<DeoptimizeParameters>, os: Ptr<ostream>) = Self::print::<DeoptimizeParameters, Ptr<DeoptimizeParameters>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<DisplacementMode>: print(value: DisplacementMode, os: Ptr<ostream>) = Self::print::<DisplacementMode, DisplacementMode, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<ElementAccess>>: print(value: Ptr<ElementAccess>, os: Ptr<ostream>) = Self::print::<ElementAccess, Ptr<ElementAccess>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<FieldAccess>>: print(value: Ptr<FieldAccess>, os: Ptr<ostream>) = Self::print::<FieldAccess, Ptr<FieldAccess>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<FlagsCondition>>: print(value: Ptr<FlagsCondition>, os: Ptr<ostream>) = Self::print::<FlagsCondition, Ptr<FlagsCondition>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<FlagsMode>>: print(value: Ptr<FlagsMode>, os: Ptr<ostream>) = Self::print::<FlagsMode, Ptr<FlagsMode>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<FrameStateInfo>>: print(value: Ptr<FrameStateInfo>, os: Ptr<ostream>) = Self::print::<FrameStateInfo, Ptr<FrameStateInfo>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<IfValueParameters>>: print(value: Ptr<IfValueParameters>, os: Ptr<ostream>) = Self::print::<IfValueParameters, Ptr<IfValueParameters>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<InstructionOperandKind>: print(value: InstructionOperandKind, os: Ptr<ostream>) = Self::print::<InstructionOperandKind, InstructionOperandKind, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<IrOpcodeValue>: print(value: IrOpcodeValue, os: Ptr<ostream>) = Self::print::<IrOpcodeValue, IrOpcodeValue, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<NodeInputs>>: print(value: Ptr<NodeInputs>, os: Ptr<ostream>) = Self::print::<NodeInputs, Ptr<NodeInputs>, ContainerPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<NodeUses>>: print(value: Ptr<NodeUses>, os: Ptr<ostream>) = Self::print::<NodeUses, Ptr<NodeUses>, ContainerPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<NumberOperationHint>: print(value: NumberOperationHint, os: Ptr<ostream>) = Self::print::<NumberOperationHint, NumberOperationHint, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<OperatorProperty>: print(value: OperatorProperty, os: Ptr<ostream>) = Self::print::<OperatorProperty, OperatorProperty, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<StoreRepresentation>: print(value: StoreRepresentation, os: Ptr<ostream>) = Self::print::<StoreRepresentation, StoreRepresentation, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<WasmTypeCheckConfig>>: print(value: Ptr<WasmTypeCheckConfig>, os: Ptr<ostream>) = Self::print::<WasmTypeCheckConfig, Ptr<WasmTypeCheckConfig>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<WriteBarrierKind>: print(value: WriteBarrierKind, os: Ptr<ostream>) = Self::print::<WriteBarrierKind, WriteBarrierKind, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<SharedOperator>>: print(value: Ptr<SharedOperator>, os: Ptr<ostream>) = Self::print::<SharedOperator, Ptr<SharedOperator>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<js_operator_unittest::SharedOperator>>: print(value: Ptr<js_operator_unittest::SharedOperator>, os: Ptr<ostream>) = Self::print::<js_operator_unittest::SharedOperator, Ptr<js_operator_unittest::SharedOperator>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<PureOperator>>: print(value: Ptr<PureOperator>, os: Ptr<ostream>) = Self::print::<PureOperator, Ptr<PureOperator>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<BinaryOperation>: print(value: BinaryOperation, os: Ptr<ostream>) = Self::print::<BinaryOperation, BinaryOperation, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<LoadWithToInt64Extension>: print(value: LoadWithToInt64Extension, os: Ptr<ostream>) = Self::print::<LoadWithToInt64Extension, LoadWithToInt64Extension, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<MemoryAccess>: print(value: MemoryAccess, os: Ptr<ostream>) = Self::print::<MemoryAccess, MemoryAccess, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<AddOrSub128>>: print(value: Ptr<AddOrSub128>, os: Ptr<ostream>) = Self::print::<AddOrSub128, Ptr<AddOrSub128>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<BlockIndex>: print(value: BlockIndex, os: Ptr<ostream>) = Self::print::<BlockIndex, BlockIndex, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<BoundedLoop>>: print(value: Ptr<BoundedLoop>, os: Ptr<ostream>) = Self::print::<BoundedLoop, Ptr<BoundedLoop>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<BoundedPartialLoop>>: print(value: Ptr<BoundedPartialLoop>, os: Ptr<ostream>) = Self::print::<BoundedPartialLoop, Ptr<BoundedPartialLoop>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ComparisonOpKind>: print(value: ComparisonOpKind, os: Ptr<ostream>) = Self::print::<ComparisonOpKind, ComparisonOpKind, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<const N: usize> gmock_spec_builders::Print<Ptr<FloatType<N>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<FloatType<N>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<FloatType<N>, Ptr<FloatType<N>>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<MemoryRepresentation>: print(value: MemoryRepresentation, os: Ptr<ostream>) = Self::print::<MemoryRepresentation, MemoryRepresentation, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<OpIndex>: print(value: OpIndex, os: Ptr<ostream>) = Self::print::<OpIndex, OpIndex, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<OverflowBinopOp>>: print(value: Ptr<OverflowBinopOp>, os: Ptr<ostream>) = Self::print::<OverflowBinopOp, Ptr<OverflowBinopOp>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<RegisterRepresentation>: print(value: RegisterRepresentation, os: Ptr<ostream>) = Self::print::<RegisterRepresentation, RegisterRepresentation, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<Type>>: print(value: Ptr<Type>, os: Ptr<ostream>) = Self::print::<Type, Ptr<Type>, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<const N: usize> gmock_spec_builders::Print<Ptr<WordType<N>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<WordType<N>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<WordType<N>, Ptr<WordType<N>>, StreamPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<Bytecode>>: print(value: Ptr<Bytecode>, os: Ptr<ostream>) = Self::print::<Bytecode, Ptr<Bytecode>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<OperandScale>>: print(value: Ptr<OperandScale>, os: Ptr<ostream>) = Self::print::<OperandScale, Ptr<OperandScale>, StreamPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32> gmock_spec_builders::Print<Ptr<BitMask<T, N, M>>> for UniversalPrinter
where
    BitMask<T, N, M>: gmock_matchers::End + Ne + TrailingZeros + Inc,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<BitMask<T, N, M>>, os: Ptr<ostream>) {
        UniversalPrinter::print::<BitMask<T, N, M>, Ptr<BitMask<T, N, M>>, ContainerPrinter>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<SourcePosition>>: print(value: Ptr<SourcePosition>, os: Ptr<ostream>) = Self::print::<SourcePosition, Ptr<SourcePosition>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<AddressType>: print(value: AddressType, os: Ptr<ostream>) = Self::print::<AddressType, AddressType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<CanonicalTypeIndex>: print(value: CanonicalTypeIndex, os: Ptr<ostream>) = Self::print::<CanonicalTypeIndex, CanonicalTypeIndex, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<CompileType>: print(value: CompileType, os: Ptr<ostream>) = Self::print::<CompileType, CompileType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<IndependentHeapType>: print(value: IndependentHeapType, os: Ptr<ostream>) = Self::print::<IndependentHeapType, IndependentHeapType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<IndependentValueType>: print(value: IndependentValueType, os: Ptr<ostream>) = Self::print::<IndependentValueType, IndependentValueType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<LiftoffRegList>: print(value: LiftoffRegList, os: Ptr<ostream>) = Self::print::<LiftoffRegList, LiftoffRegList, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<TrapHandlerStyle>: print(value: TrapHandlerStyle, os: Ptr<ostream>) = Self::print::<TrapHandlerStyle, TrapHandlerStyle, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<ValueType>: print(value: ValueType, os: Ptr<ostream>) = Self::print::<ValueType, ValueType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<WasmDebugSymbolsType>: print(value: WasmDebugSymbolsType, os: Ptr<ostream>) = Self::print::<WasmDebugSymbolsType, WasmDebugSymbolsType, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<u32>>: print(value: Ptr<u32>, os: Ptr<ostream>) = Self::print::<u32, Ptr<u32>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<usize>>: print(value: Ptr<usize>, os: Ptr<ostream>) = Self::print::<usize, Ptr<usize>, StreamPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<Ptr<Foo>>>: print(value: Ptr<Ptr<Foo>>, os: Ptr<ostream>) = Self::print_5::<Ptr<Foo>, Ptr<Ptr<Foo>>>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<[GCInfo; 0]>>: print(value: Ptr<[GCInfo; 0]>, os: Ptr<ostream>) = Self::print_5::<[GCInfo; 0], Ptr<[GCInfo; 0]>>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<StackSlot>: print(value: StackSlot, os: Ptr<ostream>) = Self::print_5::<StackSlot, StackSlot>);
#[cfg(feature = "testing")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<f64>: print(value: f64, os: Ptr<ostream>) = Self::print_f64);
#[cfg(feature = "testing")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<f32>: print(value: f32, os: Ptr<ostream>) = Self::print_f32);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<string_view>: print(value: string_view, os: Ptr<ostream>) = Self::print_string_view);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<tuple_0>>: print(value: Ptr<tuple_0>, os: Ptr<ostream>) = Self::print_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleBoolBool>>: print(value: Ptr<TupleBoolBool>, os: Ptr<ostream>) = Self::print_tuple::<TupleBoolBool, 2>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleEmbedderStackState>>: print(value: Ptr<TupleEmbedderStackState>, os: Ptr<ostream>) = Self::print_tuple::<TupleEmbedderStackState, 1>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleGCConfig>>: print(value: Ptr<TupleGCConfig>, os: Ptr<ostream>) = Self::print_tuple::<TupleGCConfig, 1>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleF64>>: print(value: Ptr<TupleF64>, os: Ptr<ostream>) = Self::print_tuple::<TupleF64, 1>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleI32TestCaseData>>: print(value: Ptr<TupleI32TestCaseData>, os: Ptr<ostream>) = Self::print_tuple::<TupleI32TestCaseData, 2>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>> for UniversalPrinter
where
    Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>, os: Ptr<ostream>) {
        UniversalPrinter::print_tuple::<TupleUniquePtr<unique_ptr<T, default_delete<T>>>, 2>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> gmock_spec_builders::Print<Ptr<tuple<T, U, V>>> for UniversalPrinter
where
    Ptr<tuple<T, U, V>>: PrintTupleTo<3>,
{
    #[inline(always)]
    unsafe fn print(value: Ptr<tuple<T, U, V>>, os: Ptr<ostream>) {
        UniversalPrinter::print_tuple::<tuple<T, U, V>, 3>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<tuple_1_3>>: print(value: Ptr<tuple_1_3>, os: Ptr<ostream>) = Self::print_tuple::<tuple_1_3, 1>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleIsolateU32>>: print(value: Ptr<TupleIsolateU32>, os: Ptr<ostream>) = Self::print_tuple::<TupleIsolateU32, 2>);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<TupleIsolateLocal<Local<T>>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<TupleIsolateLocal<Local<T>>>, os: Ptr<ostream>) {
        UniversalPrinter::print_tuple::<TupleIsolateLocal<Local<T>>, 2>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<tuple_1<Ptr<T>>>> for UniversalPrinter {
    #[inline(always)]
    unsafe fn print(value: Ptr<tuple_1<Ptr<T>>>, os: Ptr<ostream>) {
        UniversalPrinter::print_tuple::<tuple_1<Ptr<T>>, 1>(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleFnFunctionRef>>: print(value: Ptr<TupleFnFunctionRef>, os: Ptr<ostream>) = Self::print_tuple::<TupleFnFunctionRef, 1>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleMachineRepresentationMachineRepresentation>>: print(value: Ptr<TupleMachineRepresentationMachineRepresentation>, os: Ptr<ostream>) = Self::print_tuple::<TupleMachineRepresentationMachineRepresentation, 2>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleMachineRepresentationMachineType>>: print(value: Ptr<TupleMachineRepresentationMachineType>, os: Ptr<ostream>) = Self::print_tuple::<TupleMachineRepresentationMachineType, 2>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleMachineRepresentationWriteBarrierKind>>: print(value: Ptr<TupleMachineRepresentationWriteBarrierKind>, os: Ptr<ostream>) = Self::print_tuple::<TupleMachineRepresentationWriteBarrierKind, 2>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleParameterType>>: print(value: Ptr<TupleParameterType>, os: Ptr<ostream>) = Self::print_tuple::<TupleParameterType, 2>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>>: print(value: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::print_tuple::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, 4>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>>: print(value: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::print_tuple::<tuple_2<Ptr<Node>, Ptr<Node>>, 2>);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<TupleValueTypeSharedFlagSharedFlagTag>>: print(value: Ptr<TupleValueTypeSharedFlagSharedFlagTag>, os: Ptr<ostream>) = Self::print_tuple::<TupleValueTypeSharedFlagSharedFlagTag, 2>);
#[cfg(feature = "testing")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<wstring>>: print(value: Ptr<wstring>, os: Ptr<ostream>) = Self::print_wstring);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<TaggedObject>: print(value: TaggedObject, os: Ptr<ostream>) = Self::print_object);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<TaggedSmi>: print(value: TaggedSmi, os: Ptr<ostream>) = Self::print_smi);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinter as gmock_spec_builders::Print<Ptr<Status>>: print(value: Ptr<Status>, os: Ptr<ostream>) = Self::print_status);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Option<T>> for UniversalPrinter
where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    #[inline(always)]
    unsafe fn print(value: Option<T>, os: Ptr<ostream>) { UniversalPrinter::print_fn::<T>(value, os) }
}

/// Printer for std::optional
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterOptional<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> UniversalPrinterOptional<optional_2<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print(value: Ptr<optional_2<T>>, os: Ptr<ostream>) {
        if !value.to_bool() {
            universal_print::<_, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_3((*value).deref(), os);
            print_i8(os, b')' as i8);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_optional(value: Ptr<optional_2<T>>, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        if !value.to_bool() {
            universal_print::<_, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_2(*(*value).deref(), os);
            print_i8(os, b')' as i8);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Print<Ptr<optional_2<T>>> for UniversalPrinterOptional<optional_2<T>> {
    #[inline(always)]
    unsafe fn print(value: Ptr<optional_2<T>>, os: Ptr<ostream>) {
        UniversalPrinterOptional::<optional_2<T>>::print(value, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinterOptional<OptionalStringBasicString> as gmock_spec_builders::Print<Ptr<OptionalStringBasicString>>: print(value: Ptr<OptionalStringBasicString>, os: Ptr<ostream>) = Self::print);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterNulloptT {
    pub _empty: u8,
}

impl UniversalPrinterNulloptT {
    #[inline]
    pub unsafe fn print(p1: nullopt_t, os: Ptr<ostream>) { print_str(os, c"(nullopt)".p()); }
}

#[cfg(feature = "testing")]
rt::forward!(UniversalPrinterNulloptT as gmock_spec_builders::Print<nullopt_t>: print(p1: nullopt_t, os: Ptr<ostream>) = Self::print);
#[cfg(feature = "unittests")]
rt::forward!(UniversalPrinterArray as gmock_spec_builders::Print<Ptr<[u32; 4]>>: print(a: Ptr<[u32; 4]>, os: Ptr<ostream>) = Self::print);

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
    pub unsafe fn print_ptr<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) { universal_print_ptr(value, os); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print_4<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) { universal_print_3(value, os); }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
    where
        U: gmock_spec_builders::Print<T>,
    {
        universal_print::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_2<T: Copy>(value: T, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        universal_print_2(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_optional<T: Copy>(value: Ptr<optional_2<T>>, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        universal_print_optional(value, os);
    }

    #[inline]
    pub unsafe fn print_5<T: Copy, U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<T>: PrintTo<U, V>,
    {
        universal_print_4::<_, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
    where
        Ptr<ostream>: string_format::OpShl<T, U>,
    {
        universal_print_5::<_, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_6(value: u32, os: Ptr<ostream>) { universal_print_6(value, os); }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> Print<T, U> for UniversalTersePrinter
where
    U: gmock_spec_builders::Print<T>,
{
    #[inline(always)]
    unsafe fn print(value: T, os: Ptr<ostream>) { UniversalTersePrinter::print::<T, U>(value, os) }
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
    pub unsafe fn print(str_: Ptr<i8>, os: Ptr<ostream>) {
        if str_.is_null() {
            print_str(os, c"NULL".p());
        } else {
            universal_print_string(
                Ptr::to(&mut rt::scoped(string::with_value(str_, rt::zeroed!(allocator<i8>))).0),
                os,
            );
        }
    }
}

#[cfg(feature = "testing")]
rt::forward!(UniversalTersePrinterStr as Print<Ptr<i8>, ()>: print(str_: Ptr<i8>, os: Ptr<ostream>) = Self::print);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinterI32 {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UniversalTersePrinterI32 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn print(str_: Ptr<i32>, os: Ptr<ostream>) {
        if str_.is_null() {
            print_str(os, c"NULL".p());
        } else {
            universal_print::<Ptr<wstring>, UniversalPrinter>(
                Ptr::to(&mut rt::scoped(wstring::with_value(str_, rt::zeroed!(allocator<i32>))).0),
                os,
            );
        }
    }
}

#[cfg(feature = "testing")]
rt::forward!(UniversalTersePrinterI32 as Print<Ptr<i32>, ()>: print(str_: Ptr<i32>, os: Ptr<ostream>) = Self::print);

pub trait Print<T, U>: Sized {
    unsafe fn print(value: T, os: Ptr<ostream>);
}

pub unsafe fn universal_terse_print<T: Copy, U: Copy, V: Copy>(value: T, os: Ptr<ostream>)
where
    U: Print<T, V>,
{
    <U as Print<T, V>>::print(value, os);
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<i8> as UniversalTersePrint: universal_terse_print(value: Self, os: Ptr<ostream>) = universal_terse_print::<Ptr<i8>, UniversalTersePrinterStr, ()>);
#[cfg(feature = "unittests")]
rt::forward!(f64 as UniversalTersePrint: universal_terse_print(value: Self, os: Ptr<ostream>) = universal_terse_print::<f64, UniversalTersePrinter, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(f32 as UniversalTersePrint: universal_terse_print(value: Self, os: Ptr<ostream>) = universal_terse_print::<f32, UniversalTersePrinter, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(i32 as UniversalTersePrint: universal_terse_print(value: Self, os: Ptr<ostream>) = crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_terse_print);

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
//   std::string ::testing::print_to_string(const T& value);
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

/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn universal_print_ptr<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_ptr(value, os);
}

#[cfg(feature = "testing")]
pub unsafe fn universal_print_3<T: Copy>(value: Ptr<T>, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_3(value, os);
}

#[cfg(feature = "testing")]
pub unsafe fn universal_print<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    U: gmock_spec_builders::Print<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    <U as gmock_spec_builders::Print<T>>::print(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_2<T: Copy>(value: T, os: Ptr<ostream>)
where
    ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_2(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn universal_print_optional<T: Copy>(value: Ptr<optional_2<T>>, os: Ptr<ostream>)
where
    ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinterOptional::<optional_2<T>>::print_optional(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_4<T: Copy, U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
where
    Ptr<T>: PrintTo<U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_4::<_, U, V>(value, os);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn universal_print_5<T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    Ptr<ostream>: string_format::OpShl<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_6::<_, U>(value, os);
}

pub unsafe fn universal_print_6(value: u32, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_7(value, os);
}

pub trait UniversalTersePrint: Sized {
    unsafe fn universal_terse_print(value: Self, os: Ptr<ostream>);
}

#[cfg(feature = "unittests")]
pub unsafe fn terse_print_prefix_to_strings<Tuple: Copy, T: Copy>(
    t: Ptr<Tuple>,
    p2: integral_constant<usize>,
    strings: Ptr<vector<string, allocator<string>>>,
) where
    T: UniversalTersePrint,
    Ptr<Tuple>: fast_hash::Get<T, T>,
{
    rt::object!(ss = stringstream::construct());
    <T as UniversalTersePrint>::universal_terse_print(
        *<Ptr<Tuple> as fast_hash::Get<T, T>>::get(t),
        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
    );
    rt::object!(string, t_2 = ss.str());
    strings.push_back(t_2);
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_1<Ptr<i8>>> as TersePrintPrefixToStrings: terse_print_prefix_to_strings(t: Self, p2: integral_constant<usize>, strings: Ptr<vector<string, allocator<string>>>) = terse_print_prefix_to_strings::<tuple_1<Ptr<i8>>, Ptr<i8>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<tuple_1_2> as TersePrintPrefixToStrings: terse_print_prefix_to_strings(t: Self, p2: integral_constant<usize>, strings: Ptr<vector<string, allocator<string>>>) = terse_print_prefix_to_strings::<tuple_1_2, i32>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleF64> as TersePrintPrefixToStrings: terse_print_prefix_to_strings(t: Self, p2: integral_constant<usize>, strings: Ptr<vector<string, allocator<string>>>) = terse_print_prefix_to_strings_f64);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleF32> as TersePrintPrefixToStrings: terse_print_prefix_to_strings(t: Self, p2: integral_constant<usize>, strings: Ptr<vector<string, allocator<string>>>) = terse_print_prefix_to_strings_f32);

pub trait TersePrintPrefixToStrings: Sized {
    unsafe fn terse_print_prefix_to_strings(
        t: Self,
        p2: integral_constant<usize>,
        strings: Ptr<vector<string, allocator<string>>>,
    );
}

/// Prints the fields of a tuple tersely to a string vector, one
/// element for each field.  See the comment before
/// UniversalTersePrint() for how we define "tersely".
pub unsafe fn universal_terse_print_tuple_fields_to_strings<Tuple: Copy>(
    ret: Ptr<vector<string, allocator<string>>>,
    value: Ptr<Tuple>,
) where
    Ptr<Tuple>: TersePrintPrefixToStrings,
{
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    <Ptr<Tuple> as TersePrintPrefixToStrings>::terse_print_prefix_to_strings(
        value,
        rt::zeroed!(integral_constant<usize>),
        ret,
    );
    core::mem::forget(_result);
}

pub unsafe fn print_to_string_ptr<T: Copy>(ret: Ptr<string>, value: Ptr<Ptr<T>>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_ptr(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(feature = "testing")]
pub unsafe fn print_to_string_4<T: Copy>(ret: Ptr<string>, value: Ptr<T>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_4(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string<T: Copy, U: Copy, V: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    U: Print<T, V>,
{
    rt::object!(ss = stringstream::construct());
    <U as Print<T, V>>::print(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_string_3<T: Copy, U: Copy>(ret: Ptr<string>, value: T)
where
    U: gmock_spec_builders::Print<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print::<T, U>(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_2<T: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_2(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_string_optional<T: Copy>(ret: Ptr<string>, value: Ptr<optional_2<T>>)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_optional(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_5<T: Copy, U: Copy, V: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    Ptr<T>: PrintTo<U, V>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_5::<_, U, V>(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_to_string_6<T: Copy, U: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    Ptr<ostream>: string_format::OpShl<Ptr<T>, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_3::<_, U>(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_7(ret: Ptr<string>, value: Ptr<u32>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_6(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/googletest/src/googletest/include/gtest/gtest_printers.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
