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

use crate::include::cppgc::heap_statistics::DetailLevel;
use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMemberCompactableGCed;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_platform::Task;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tree;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::map::{
    MapConstIteratorI32I32, MapConstIteratorI32UseCounterFeature, MapI32I32Allocator, MapI32UseCounterFeature,
    ne_tree_const_iterator,
};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_x_const, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, nullopt_t};
use crate::lib::ostream::{ostream, print_i8, print_str, print_u8};
use crate::lib::set::SetVoid;
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeI32I32ValueType, TreeNodeI32UseCounterFeature, __tree_const_iterator, __tree_node};
use crate::lib::tuple::{
    TupleTask, get_copy_0_3, get_copy_0_tuple, get_copy_1_3, get_copy_1_tuple, get_copy_2_2, get_copy_2_4,
    get_copy_2_tuple, get_copy_3_2, get_copy_ptr_1, get_copy_tuple_4, get_copy_tuple_5, tuple, tuple_0, tuple_1,
    tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairI32, vector};
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::x64::assembler_x64::RoundingMode;
use crate::src::common::globals::{ParseRestriction, VariableLocation};
use crate::src::compiler::backend::instruction::InstructionOperandKind;
use crate::src::compiler::node::{InputsConstIterator, Node, NodeInputs, NodeUses, UsesConstIterator};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, print_maybe_register_representation};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::diagnostics::eh_frame::DwarfEncodingSpecifiers;
use crate::src::flags::flags::FlagValue;
use crate::src::heap::memory_reducer::MemoryReducerId;
use crate::src::objects::objects::print_object;
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, ne};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::Number;
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, IndependentHeapType, IndependentValueType, ValueType, print_type_index, print_value_type,
};
use crate::src::wasm::wasm_module::{WasmDebugSymbolsType, WasmModule};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_string;
use crate::test_::unittests::test_utils;
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleF64, TupleI32TestCaseData, TupleIsolateU32, TupleMachineRepresentationMachineRepresentation,
    TupleMachineRepresentationWriteBarrierKind, TupleParameterType, get_copy_bool_0_bool, get_copy_bool_1_bool,
    get_copy_f64_tuple, get_copy_i32_parameter_type_0, get_copy_i32_parameter_type_1,
    get_copy_machine_representation_tuple_1, get_copy_test_case_data_0, get_copy_test_case_data_1, get_copy_u32_1,
};
use crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::heap::cppgc::workloads_unittest::{SubClass, SuperClass};
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::test_utils::print_to_smi;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    ContainerPrinter, ConvertibleToIntegerPrinter, FormatForComparison, FunctionPointerPrinter, PointerPrinter,
    StreamPrinter, UniversalPrinter, UniversalPrinterNulloptT, UniversalPrinterOptional, UniversalTersePrinter,
    UniversalTersePrinterStr, print_to_i8_ptr, print_to_string_view, print_tuple_to, print_tuple_to_tuple_1,
    universal_print, universal_print_2, universal_print_3, universal_print_4, universal_print_ptr,
};
use crate::third_party::googletest::src::googletest::src::gtest_printers::{print_to, print_to_i8, print_to_str};
use crate::third_party::inspector_protocol::crdtp::status_test_support;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::offset_of;

impl ContainerPrinter {
    #[inline]
    pub unsafe fn print_value_i8_array(container: *const array<i8, 4>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(array::<i8, 4>::begin(container).__i, array::<i8, 4>::end(container).__i) {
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
            gtest_printers::universal_print_i8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_map(container: *const MapI32I32Allocator, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = MapI32I32Allocator::begin_2(container);
        let end = MapI32I32Allocator::end_3(container);
        while ne_tree_const_iterator::<i32, i32, TreeNodeI32I32ValueType>(begin, end) {
            let elem = MapConstIteratorI32I32::deref(&raw const begin);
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
            universal_print_3::<pair<i32, i32>, i32, i32>(elem, os);
            count = count.wrapping_add(1);
            MapConstIteratorI32I32::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_use_counter_feature(container: *const MapI32UseCounterFeature, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = MapI32UseCounterFeature::begin_3(container);
        let end = MapI32UseCounterFeature::end_4(container);
        while ne_tree_const_iterator::<UseCounterFeature, i32, TreeNodeI32UseCounterFeature>(begin, end) {
            let elem = MapConstIteratorI32UseCounterFeature::deref(&raw const begin);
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
            universal_print_3::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(elem, os);
            count = count.wrapping_add(1);
            MapConstIteratorI32UseCounterFeature::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_void(container: *const SetVoid, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = SetVoid::begin(container);
        let end = SetVoid::end(container);
        while tree::ne_tree_const_iterator::<*mut rt::c_void, __tree_node<*mut rt::c_void, *mut rt::c_void>>(begin, end)
        {
            let elem =
                __tree_const_iterator::<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>::deref::<
                    *mut rt::c_void,
                >(&raw const begin);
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
            gtest_printers::universal_print_void(*elem, os);
            count = count.wrapping_add(1);
            __tree_const_iterator::<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>::inc(
                &raw mut begin,
            );
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_span(container: *const span<i32, *const i32>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin().__i, (*container).end().__i) {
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
            universal_print::<i32>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_span_2(container: *const span<i32>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin().__i, (*container).end().__i) {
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
            universal_print::<i32>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_string_unordered_set(container: *const UnorderedSetString, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = UnorderedSetString::begin(container);
        let end = UnorderedSetString::end(container);
        while ne_hash_const_iterator::<string, string>(begin, end) {
            let elem = begin.deref();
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
            universal_print_string(elem, os);
            count = count.wrapping_add(1);
            __hash_const_iterator::<*mut __hash_node<string, string>>::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_pair(container: *const VectorI32PairI32, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(VectorI32PairI32::begin(container).__i, VectorI32PairI32::end(container).__i) {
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
            universal_print_3::<pair<i32, i32>, i32, i32>(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_string_vector(container: *const vector<string, allocator<string>>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            vector::<string, allocator<string>>::begin(container).__i,
            vector::<string, allocator<string>>::end(container).__i,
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
            universal_print_string(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_snapshot_scope_id(
        container: *const vector<SnapshotScopeId, allocator<SnapshotScopeId>>,
        os: *mut ostream,
    ) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            vector::<SnapshotScopeId, allocator<SnapshotScopeId>>::begin(container).__i,
            vector::<SnapshotScopeId, allocator<SnapshotScopeId>>::end(container).__i,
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
            universal_print_4::<SnapshotScopeId>(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_object(
        container: *const vector<TaggedObject, allocator<TaggedObject>>,
        os: *mut ostream,
    ) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            vector::<TaggedObject, allocator<TaggedObject>>::begin(container).__i,
            vector::<TaggedObject, allocator<TaggedObject>>::end(container).__i,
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
            universal_print_object(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i8_vector(container: *const ConstVector<i8>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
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
            gtest_printers::universal_print_i8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_vector(container: *const ConstVector<i32>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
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
            universal_print::<i32>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_u8(container: *const ConstVector<u8>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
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
    pub unsafe fn print_value_i32_vector_2(container: *const Vector<i32>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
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
            universal_print::<i32>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_node_inputs(container: *const NodeInputs, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = (*container).begin();
        let end = (*container).end();
        while begin.ne(end) {
            let elem = begin.deref();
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
            universal_print_ptr::<*mut Node, Node>(elem, os);
            count = count.wrapping_add(1);
            InputsConstIterator::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_node_uses(container: *const NodeUses, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = (*container).begin();
        let end = (*container).end();
        while begin.ne(end) {
            let elem = begin.deref();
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
            universal_print_ptr::<*mut Node, Node>(elem, os);
            count = count.wrapping_add(1);
            UsesConstIterator::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_u32(container: *const BitMask<u32, 16>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = (*container).begin();
        let end = (*container).end();
        while ne(begin, end) {
            let elem = begin.deref();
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
            universal_print::<i32>(elem, os);
            count = count.wrapping_add(1);
            <BitMask<u32, 16>>::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_usize(container: *const BitMask<usize, 8, 3>, os: *mut ostream) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin = (*container).begin();
        let end = (*container).end();
        while swiss_hash_table_helpers::ne(begin, end) {
            let elem = begin.deref();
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
            universal_print::<i32>(elem, os);
            count = count.wrapping_add(1);
            BitMask::<usize, 8, 3>::inc(&raw mut begin);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }
}

impl FunctionPointerPrinter {
    #[inline]
    pub unsafe fn print_value(p: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: *mut ostream) {
        if p.is_none() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is a function type, so '*os << p' doesn't do what we want
            // (it just prints p as bool).  We want to print p as a const
            // void*.
            ostream::shl_void(os, rt::fn_address(p) as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn print_value_2(p: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) {
        if p.is_none() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is a function type, so '*os << p' doesn't do what we want
            // (it just prints p as bool).  We want to print p as a const
            // void*.
            ostream::shl_void(os, rt::fn_address(p) as *const rt::c_void);
        }
    }
}

impl PointerPrinter {
    #[inline]
    pub unsafe fn print_value_void_const(p: *const rt::c_void, os: *mut ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::shl_void(os, p);
        }
    }
}

impl StreamPrinter {
    #[inline]
    pub unsafe fn print_value_detail_level(value: DetailLevel, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value as u8);
    }

    #[inline]
    pub unsafe fn print_value_compactable_g_ced(value: *const BasicMemberCompactableGCed, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(os, BasicMemberCompactableGCed::to_compactable_g_ced_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_large_sampled_object(
        value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(
            os,
            BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::to_large_sampled_object_ptr(value)
                as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn print_value_sub_class(
        value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(
            os,
            BasicPersistent::<SubClass, StrongPersistentPolicy>::to_sub_class_ptr(value) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn print_value_super_class(
        value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_void(
            os,
            BasicPersistent::<SuperClass, StrongPersistentPolicy>::to_super_class_ptr(value) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn print_value_usize(value: *const atomic<usize, AtomicBaseTrue<usize>>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_usize(
            os,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                value as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn print_value_use_counter_feature(value: UseCounterFeature, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_promise_state(value: PromiseState, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_source_location(value: SourceLocation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_bool(os, value.to_bool());
    }

    #[inline]
    pub unsafe fn print_value_flag1(value: Flag1, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_test_flag(value: TestFlag, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_isize(os, value as isize);
    }

    #[inline]
    pub unsafe fn print_value_option(value: Option_, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_operator_property_flags(value: Flags<OperatorProperty, u8>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value.to_u8());
    }

    #[inline]
    pub unsafe fn print_value_u32(value: FlagValue<u32>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_u32(os, value.to_u32());
    }

    #[inline]
    pub unsafe fn print_value_heap_entry_type(value: HeapEntryType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_heap_graph_edge_type(value: HeapGraphEdgeType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_memory_reducer_id(value: MemoryReducerId, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_parse_restriction(value: ParseRestriction, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_bool(os, !matches!(value, ParseRestriction::NO_PARSE_RESTRICTION));
    }

    #[inline]
    pub unsafe fn print_value_rounding_mode(value: RoundingMode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_scope_info_flags(value: ScopeInfoFlags, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_u32(os, value.base.to_u32());
    }

    #[inline]
    pub unsafe fn print_value_heap_object(value: TaggedHeapObject, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base));
    }

    #[inline]
    pub unsafe fn print_value_number(value: TaggedUnion<Number, TaggedObject>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, value.base);
    }

    #[inline]
    pub unsafe fn print_value_variable_location(value: VariableLocation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value as u8);
    }

    #[inline]
    pub unsafe fn print_value_displacement_mode(value: DisplacementMode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_instruction_operand_kind(value: InstructionOperandKind, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_operator_property(value: OperatorProperty, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value as u8);
    }

    #[inline]
    pub unsafe fn print_value_register_representation(value: RegisterRepresentation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_maybe_register_representation(os, value.base);
    }

    #[inline]
    pub unsafe fn print_value_canonical_type_index(value: CanonicalTypeIndex, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_type_index(os, value.base);
    }

    #[inline]
    pub unsafe fn print_value_compile_type(value: CompileType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_independent_heap_type(value: IndependentHeapType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_value_type(os, value.base.to_value_type());
    }

    #[inline]
    pub unsafe fn print_value_independent_value_type(value: IndependentValueType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_value_type(os, value.to_value_type());
    }

    #[inline]
    pub unsafe fn print_value_trap_handler_style(value: TrapHandlerStyle, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_wasm_debug_symbols_type(value: WasmDebugSymbolsType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::shl_i32(os, value as i32);
    }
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
pub unsafe fn print_with_fallback_void(value: *const rt::c_void, os: *mut ostream) {
    PointerPrinter::print_value_void_const(value, os);
}

pub unsafe fn print_with_fallback_detail_level(value: DetailLevel, os: *mut ostream) {
    StreamPrinter::print_value_detail_level(value, os);
}

pub unsafe fn print_with_fallback_foo(value: *const *mut Foo, os: *mut ostream) {
    PointerPrinter::print_value::<Foo>(rt::load_volatile::<*mut Foo>(value), os);
}

pub unsafe fn print_with_fallback_compactable_g_ced(value: *const BasicMemberCompactableGCed, os: *mut ostream) {
    StreamPrinter::print_value_compactable_g_ced(value, os);
}

pub unsafe fn print_with_fallback_large_sampled_object(
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    StreamPrinter::print_value_large_sampled_object(value, os);
}

pub unsafe fn print_with_fallback_sub_class(
    value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    StreamPrinter::print_value_sub_class(value, os);
}

pub unsafe fn print_with_fallback_super_class(
    value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    StreamPrinter::print_value_super_class(value, os);
}

pub unsafe fn print_with_fallback_gc_info(value: *const [GCInfo; 0], os: *mut ostream) {
    PointerPrinter::print_value_const::<GCInfo>(value as *const GCInfo, os);
}

pub unsafe fn print_with_fallback_i8_array(value: *const array<i8, 4>, os: *mut ostream) {
    ContainerPrinter::print_value_i8_array(value, os);
}

pub unsafe fn print_with_fallback_usize_atomic(value: *const atomic<usize, AtomicBaseTrue<usize>>, os: *mut ostream) {
    StreamPrinter::print_value_usize(value, os);
}

pub unsafe fn print_with_fallback_i32_map(value: *const MapI32I32Allocator, os: *mut ostream) {
    ContainerPrinter::print_value_i32_map(value, os);
}

pub unsafe fn print_with_fallback_use_counter_feature_map(value: *const MapI32UseCounterFeature, os: *mut ostream) {
    ContainerPrinter::print_value_use_counter_feature(value, os);
}

pub unsafe fn print_with_fallback_void_set(value: *const SetVoid, os: *mut ostream) {
    ContainerPrinter::print_value_void(value, os);
}

pub unsafe fn print_with_fallback_i32_span(value: *const span<i32, *const i32>, os: *mut ostream) {
    ContainerPrinter::print_value_i32_span(value, os);
}

pub unsafe fn print_with_fallback_i32_span_2(value: *const span<i32>, os: *mut ostream) {
    ContainerPrinter::print_value_i32_span_2(value, os);
}

pub unsafe fn print_with_fallback_string_unordered_set(value: *const UnorderedSetString, os: *mut ostream) {
    ContainerPrinter::print_value_string_unordered_set(value, os);
}

pub unsafe fn print_with_fallback_i32_pair(value: *const VectorI32PairI32, os: *mut ostream) {
    ContainerPrinter::print_value_i32_pair(value, os);
}

pub unsafe fn print_with_fallback_string_vector(value: *const vector<string, allocator<string>>, os: *mut ostream) {
    ContainerPrinter::print_value_string_vector(value, os);
}

pub unsafe fn print_with_fallback_snapshot_scope_id(
    value: *const vector<SnapshotScopeId, allocator<SnapshotScopeId>>,
    os: *mut ostream,
) {
    ContainerPrinter::print_value_snapshot_scope_id(value, os);
}

pub unsafe fn print_with_fallback_object(
    value: *const vector<TaggedObject, allocator<TaggedObject>>,
    os: *mut ostream,
) {
    ContainerPrinter::print_value_object(value, os);
}

pub unsafe fn print_with_fallback_use_counter_feature(value: UseCounterFeature, os: *mut ostream) {
    StreamPrinter::print_value_use_counter_feature(value, os);
}

pub unsafe fn print_with_fallback_promise_state(value: PromiseState, os: *mut ostream) {
    StreamPrinter::print_value_promise_state(value, os);
}

pub unsafe fn print_with_fallback_source_location(value: SourceLocation, os: *mut ostream) {
    StreamPrinter::print_value_source_location(value, os);
}

pub unsafe fn print_with_fallback_flag1(value: Flag1, os: *mut ostream) { StreamPrinter::print_value_flag1(value, os); }

pub unsafe fn print_with_fallback_test_flag(value: TestFlag, os: *mut ostream) {
    StreamPrinter::print_value_test_flag(value, os);
}

pub unsafe fn print_with_fallback_option(value: Option_, os: *mut ostream) {
    StreamPrinter::print_value_option(value, os);
}

pub unsafe fn print_with_fallback_operator_property_flags(value: Flags<OperatorProperty, u8>, os: *mut ostream) {
    StreamPrinter::print_value_operator_property_flags(value, os);
}

pub unsafe fn print_with_fallback_stack_slot(value: StackSlot, os: *mut ostream) {
    ConvertibleToIntegerPrinter::print_value(value.to_usize() as isize, os);
}

pub unsafe fn print_with_fallback_i8_vector(value: *const ConstVector<i8>, os: *mut ostream) {
    ContainerPrinter::print_value_i8_vector(value, os);
}

pub unsafe fn print_with_fallback_i32_vector(value: *const ConstVector<i32>, os: *mut ostream) {
    ContainerPrinter::print_value_i32_vector(value, os);
}

pub unsafe fn print_with_fallback_u8(value: *const ConstVector<u8>, os: *mut ostream) {
    ContainerPrinter::print_value_u8(value, os);
}

pub unsafe fn print_with_fallback_i32_vector_2(value: *const Vector<i32>, os: *mut ostream) {
    ContainerPrinter::print_value_i32_vector_2(value, os);
}

pub unsafe fn print_with_fallback_u32_flag_value(value: FlagValue<u32>, os: *mut ostream) {
    StreamPrinter::print_value_u32(value, os);
}

pub unsafe fn print_with_fallback_heap_entry_type(value: HeapEntryType, os: *mut ostream) {
    StreamPrinter::print_value_heap_entry_type(value, os);
}

pub unsafe fn print_with_fallback_heap_graph_edge_type(value: HeapGraphEdgeType, os: *mut ostream) {
    StreamPrinter::print_value_heap_graph_edge_type(value, os);
}

pub unsafe fn print_with_fallback_memory_reducer_id(value: MemoryReducerId, os: *mut ostream) {
    StreamPrinter::print_value_memory_reducer_id(value, os);
}

pub unsafe fn print_with_fallback_parse_restriction(value: ParseRestriction, os: *mut ostream) {
    StreamPrinter::print_value_parse_restriction(value, os);
}

pub unsafe fn print_with_fallback_rounding_mode(value: RoundingMode, os: *mut ostream) {
    StreamPrinter::print_value_rounding_mode(value, os);
}

pub unsafe fn print_with_fallback_scope_info_flags(value: ScopeInfoFlags, os: *mut ostream) {
    StreamPrinter::print_value_scope_info_flags(value, os);
}

pub unsafe fn print_with_fallback_heap_object(value: TaggedHeapObject, os: *mut ostream) {
    StreamPrinter::print_value_heap_object(value, os);
}

pub unsafe fn print_with_fallback_number(value: TaggedUnion<Number, TaggedObject>, os: *mut ostream) {
    StreamPrinter::print_value_number(value, os);
}

pub unsafe fn print_with_fallback_variable_location(value: VariableLocation, os: *mut ostream) {
    StreamPrinter::print_value_variable_location(value, os);
}

pub unsafe fn print_with_fallback_displacement_mode(value: DisplacementMode, os: *mut ostream) {
    StreamPrinter::print_value_displacement_mode(value, os);
}

pub unsafe fn print_with_fallback_instruction_operand_kind(value: InstructionOperandKind, os: *mut ostream) {
    StreamPrinter::print_value_instruction_operand_kind(value, os);
}

pub unsafe fn print_with_fallback_node_inputs(value: *const NodeInputs, os: *mut ostream) {
    ContainerPrinter::print_value_node_inputs(value, os);
}

pub unsafe fn print_with_fallback_node_uses(value: *const NodeUses, os: *mut ostream) {
    ContainerPrinter::print_value_node_uses(value, os);
}

pub unsafe fn print_with_fallback_operator_property(value: OperatorProperty, os: *mut ostream) {
    StreamPrinter::print_value_operator_property(value, os);
}

pub unsafe fn print_with_fallback_register_representation(value: RegisterRepresentation, os: *mut ostream) {
    StreamPrinter::print_value_register_representation(value, os);
}

pub unsafe fn print_with_fallback_u32_bit_mask(value: *const BitMask<u32, 16>, os: *mut ostream) {
    ContainerPrinter::print_value_u32(value, os);
}

pub unsafe fn print_with_fallback_usize_bit_mask(value: *const BitMask<usize, 8, 3>, os: *mut ostream) {
    ContainerPrinter::print_value_usize(value, os);
}

pub unsafe fn print_with_fallback_canonical_type_index(value: CanonicalTypeIndex, os: *mut ostream) {
    StreamPrinter::print_value_canonical_type_index(value, os);
}

pub unsafe fn print_with_fallback_compile_type(value: CompileType, os: *mut ostream) {
    StreamPrinter::print_value_compile_type(value, os);
}

pub unsafe fn print_with_fallback_independent_heap_type(value: IndependentHeapType, os: *mut ostream) {
    StreamPrinter::print_value_independent_heap_type(value, os);
}

pub unsafe fn print_with_fallback_independent_value_type(value: IndependentValueType, os: *mut ostream) {
    StreamPrinter::print_value_independent_value_type(value, os);
}

pub unsafe fn print_with_fallback_trap_handler_style(value: TrapHandlerStyle, os: *mut ostream) {
    StreamPrinter::print_value_trap_handler_style(value, os);
}

pub unsafe fn print_with_fallback_wasm_debug_symbols_type(value: WasmDebugSymbolsType, os: *mut ostream) {
    StreamPrinter::print_value_wasm_debug_symbols_type(value, os);
}

impl FormatForComparison {
    #[inline]
    pub unsafe fn format_wasm_module(ret: *mut string, value: *const shared_ptr<WasmModule, *const WasmModule>) {
        print_to_string_wasm_module(ret, value);
    }

    #[inline]
    pub unsafe fn format_i32(ret: *mut string, value: *const unique_ptr<i32, default_delete<i32>>) {
        print_to_string_i32_unique_ptr(ret, value);
    }

    #[inline]
    pub unsafe fn format_dwarf_encoding_specifiers(ret: *mut string, value: *const DwarfEncodingSpecifiers) {
        print_to_string_dwarf_encoding_specifiers(ret, value);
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
pub unsafe fn format_for_comparison_failure_message_wasm_module(
    ret: *mut string,
    value: *const shared_ptr<WasmModule, *const WasmModule>,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison::format_wasm_module(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_i32(
    ret: *mut string,
    value: *const unique_ptr<i32, default_delete<i32>>,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison::format_i32(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_dwarf_encoding_specifiers(
    ret: *mut string,
    value: *const DwarfEncodingSpecifiers,
    p2: *const u8,
) {
    FormatForComparison::format_dwarf_encoding_specifiers(ret, value);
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
pub unsafe fn print_to_void(value: *const rt::c_void, os: *mut ostream) { print_with_fallback_void(value, os); }

pub unsafe fn print_to_detail_level(value: DetailLevel, os: *mut ostream) {
    print_with_fallback_detail_level(value, os);
}

pub unsafe fn print_to_compactable_g_ced(value: *const BasicMemberCompactableGCed, os: *mut ostream) {
    print_with_fallback_compactable_g_ced(value, os);
}

pub unsafe fn print_to_large_sampled_object(
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    print_with_fallback_large_sampled_object(value, os);
}

pub unsafe fn print_to_sub_class(value: *const BasicPersistent<SubClass, StrongPersistentPolicy>, os: *mut ostream) {
    print_with_fallback_sub_class(value, os);
}

pub unsafe fn print_to_super_class(
    value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    print_with_fallback_super_class(value, os);
}

pub unsafe fn print_to_i8_array(value: *const array<i8, 4>, os: *mut ostream) {
    print_with_fallback_i8_array(value, os);
}

pub unsafe fn print_to_usize_atomic(value: *const atomic<usize, AtomicBaseTrue<usize>>, os: *mut ostream) {
    print_with_fallback_usize_atomic(value, os);
}

pub unsafe fn print_to_i32_map(value: *const MapI32I32Allocator, os: *mut ostream) {
    print_with_fallback_i32_map(value, os);
}

pub unsafe fn print_to_use_counter_feature_map(value: *const MapI32UseCounterFeature, os: *mut ostream) {
    print_with_fallback_use_counter_feature_map(value, os);
}

pub unsafe fn print_to_void_set(value: *const SetVoid, os: *mut ostream) { print_with_fallback_void_set(value, os); }

pub unsafe fn print_to_i32_span(value: *const span<i32, *const i32>, os: *mut ostream) {
    print_with_fallback_i32_span(value, os);
}

pub unsafe fn print_to_i32_span_2(value: *const span<i32>, os: *mut ostream) {
    print_with_fallback_i32_span_2(value, os);
}

pub unsafe fn print_to_string_unordered_set(value: *const UnorderedSetString, os: *mut ostream) {
    print_with_fallback_string_unordered_set(value, os);
}

pub unsafe fn print_to_i32_pair(value: *const VectorI32PairI32, os: *mut ostream) {
    print_with_fallback_i32_pair(value, os);
}

pub unsafe fn print_to_string_vector(value: *const vector<string, allocator<string>>, os: *mut ostream) {
    print_with_fallback_string_vector(value, os);
}

pub unsafe fn print_to_snapshot_scope_id(
    value: *const vector<SnapshotScopeId, allocator<SnapshotScopeId>>,
    os: *mut ostream,
) {
    print_with_fallback_snapshot_scope_id(value, os);
}

pub unsafe fn print_to_object(value: *const vector<TaggedObject, allocator<TaggedObject>>, os: *mut ostream) {
    print_with_fallback_object(value, os);
}

pub unsafe fn print_to_use_counter_feature(value: UseCounterFeature, os: *mut ostream) {
    print_with_fallback_use_counter_feature(value, os);
}

pub unsafe fn print_to_promise_state(value: PromiseState, os: *mut ostream) {
    print_with_fallback_promise_state(value, os);
}

pub unsafe fn print_to_source_location(value: SourceLocation, os: *mut ostream) {
    print_with_fallback_source_location(value, os);
}

pub unsafe fn print_to_flag1(value: Flag1, os: *mut ostream) { print_with_fallback_flag1(value, os); }

pub unsafe fn print_to_test_flag(value: TestFlag, os: *mut ostream) { print_with_fallback_test_flag(value, os); }

pub unsafe fn print_to_option(value: Option_, os: *mut ostream) { print_with_fallback_option(value, os); }

pub unsafe fn print_to_operator_property_flags(value: Flags<OperatorProperty, u8>, os: *mut ostream) {
    print_with_fallback_operator_property_flags(value, os);
}

pub unsafe fn print_to_i8_vector(value: *const ConstVector<i8>, os: *mut ostream) {
    print_with_fallback_i8_vector(value, os);
}

pub unsafe fn print_to_i32_vector(value: *const ConstVector<i32>, os: *mut ostream) {
    print_with_fallback_i32_vector(value, os);
}

pub unsafe fn print_to_u8(value: *const ConstVector<u8>, os: *mut ostream) { print_with_fallback_u8(value, os); }

pub unsafe fn print_to_i32_vector_2(value: *const Vector<i32>, os: *mut ostream) {
    print_with_fallback_i32_vector_2(value, os);
}

pub unsafe fn print_to_u32_flag_value(value: FlagValue<u32>, os: *mut ostream) {
    print_with_fallback_u32_flag_value(value, os);
}

pub unsafe fn print_to_heap_entry_type(value: HeapEntryType, os: *mut ostream) {
    print_with_fallback_heap_entry_type(value, os);
}

pub unsafe fn print_to_heap_graph_edge_type(value: HeapGraphEdgeType, os: *mut ostream) {
    print_with_fallback_heap_graph_edge_type(value, os);
}

pub unsafe fn print_to_memory_reducer_id(value: MemoryReducerId, os: *mut ostream) {
    print_with_fallback_memory_reducer_id(value, os);
}

pub unsafe fn print_to_parse_restriction(value: ParseRestriction, os: *mut ostream) {
    print_with_fallback_parse_restriction(value, os);
}

pub unsafe fn print_to_rounding_mode(value: RoundingMode, os: *mut ostream) {
    print_with_fallback_rounding_mode(value, os);
}

pub unsafe fn print_to_scope_info_flags(value: ScopeInfoFlags, os: *mut ostream) {
    print_with_fallback_scope_info_flags(value, os);
}

pub unsafe fn print_to_heap_object(value: TaggedHeapObject, os: *mut ostream) {
    print_with_fallback_heap_object(value, os);
}

pub unsafe fn print_to_number(value: TaggedUnion<Number, TaggedObject>, os: *mut ostream) {
    print_with_fallback_number(value, os);
}

pub unsafe fn print_to_variable_location(value: VariableLocation, os: *mut ostream) {
    print_with_fallback_variable_location(value, os);
}

pub unsafe fn print_to_displacement_mode(value: DisplacementMode, os: *mut ostream) {
    print_with_fallback_displacement_mode(value, os);
}

pub unsafe fn print_to_instruction_operand_kind(value: InstructionOperandKind, os: *mut ostream) {
    print_with_fallback_instruction_operand_kind(value, os);
}

pub unsafe fn print_to_node_inputs(value: *const NodeInputs, os: *mut ostream) {
    print_with_fallback_node_inputs(value, os);
}

pub unsafe fn print_to_node_uses(value: *const NodeUses, os: *mut ostream) { print_with_fallback_node_uses(value, os); }

pub unsafe fn print_to_operator_property(value: OperatorProperty, os: *mut ostream) {
    print_with_fallback_operator_property(value, os);
}

pub unsafe fn print_to_register_representation(value: RegisterRepresentation, os: *mut ostream) {
    print_with_fallback_register_representation(value, os);
}

pub unsafe fn print_to_u32_bit_mask(value: *const BitMask<u32, 16>, os: *mut ostream) {
    print_with_fallback_u32_bit_mask(value, os);
}

pub unsafe fn print_to_usize_bit_mask(value: *const BitMask<usize, 8, 3>, os: *mut ostream) {
    print_with_fallback_usize_bit_mask(value, os);
}

pub unsafe fn print_to_canonical_type_index(value: CanonicalTypeIndex, os: *mut ostream) {
    print_with_fallback_canonical_type_index(value, os);
}

pub unsafe fn print_to_compile_type(value: CompileType, os: *mut ostream) {
    print_with_fallback_compile_type(value, os);
}

pub unsafe fn print_to_independent_heap_type(value: IndependentHeapType, os: *mut ostream) {
    print_with_fallback_independent_heap_type(value, os);
}

pub unsafe fn print_to_independent_value_type(value: IndependentValueType, os: *mut ostream) {
    print_with_fallback_independent_value_type(value, os);
}

pub unsafe fn print_to_trap_handler_style(value: TrapHandlerStyle, os: *mut ostream) {
    print_with_fallback_trap_handler_style(value, os);
}

pub unsafe fn print_to_wasm_debug_symbols_type(value: WasmDebugSymbolsType, os: *mut ostream) {
    print_with_fallback_wasm_debug_symbols_type(value, os);
}

// Overload for C arrays.  Multi-dimensional arrays are printed
// properly.

/// Prints the given number of elements in an array, without printing
/// the curly braces.
pub unsafe fn print_raw_array_to(a: *const u32, count: usize, os: *mut ostream) {
    universal_print::<u32>(*a.add(0), os);
    let mut i: usize = 1;
    while i != count {
        print_str(os, c", ".as_ptr());
        universal_print::<u32>(*a.add(i), os);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn print_smart_pointer_wasm_module(
    ptr: *const shared_ptr<WasmModule, *const WasmModule>,
    os: *mut ostream,
    p3: i32,
) {
    if eq_x_const::<WasmModule>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        print_str(os, c"(nullptr)".as_ptr());
    } else {
        print_str(
            ostream::shl_void(print_str(os, c"(ptr = ".as_ptr()), (*ptr).get() as *const rt::c_void),
            c", value = ".as_ptr(),
        );
        UniversalPrinter::print_2::<WasmModule>((*ptr).deref(), os);
        print_str(os, c")".as_ptr());
    }
}

pub unsafe fn print_smart_pointer_i32(ptr: *const unique_ptr<i32, default_delete<i32>>, os: *mut ostream, p3: i32) {
    if eq_unique_ptr::<i32, default_delete<i32>>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        print_str(os, c"(nullptr)".as_ptr());
    } else {
        print_str(
            ostream::shl_void(print_str(os, c"(ptr = ".as_ptr()), (*ptr).get() as *const rt::c_void),
            c", value = ".as_ptr(),
        );
        UniversalPrinter::print::<i32>(*(*ptr).deref(), os);
        print_str(os, c")".as_ptr());
    }
}

pub unsafe fn print_to_i32(ptr: *const unique_ptr<i32, default_delete<i32>>, os: *mut ostream) {
    print_smart_pointer_i32(ptr, os, 0);
}

pub unsafe fn print_to_wasm_module(ptr: *const shared_ptr<WasmModule, *const WasmModule>, os: *mut ostream) {
    print_smart_pointer_wasm_module(ptr, os, 0);
}

pub unsafe fn print_tuple_to_bool_1(t: *const TupleBoolBool, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print_bool(*get_copy_bool_0_bool(t), os);
}

pub unsafe fn print_tuple_to_bool_2(t: *const TupleBoolBool, p2: integral_constant<usize>, os: *mut ostream) {
    print_tuple_to_bool_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_bool(*get_copy_bool_1_bool(t), os);
}

pub unsafe fn print_tuple_to_f64(t: *const TupleF64, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print_f64(*get_copy_f64_tuple(t), os);
}

pub unsafe fn print_tuple_to_i32_1(t: *const TupleI32TestCaseData, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print::<i32>(*get_copy_test_case_data_0(t), os);
}

pub unsafe fn print_tuple_to_i32_2(t: *const TupleI32TestCaseData, p2: integral_constant<usize>, os: *mut ostream) {
    print_tuple_to_i32_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_2::<TestCaseData>(get_copy_test_case_data_1(t), os);
}

pub unsafe fn print_tuple_to_task_1(t: *const TupleTask, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print_4::<unique_ptr<Task, default_delete<Task>>, Task, default_delete<Task>>(
        get_copy_0_tuple::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(t),
        os,
    );
}

pub unsafe fn print_tuple_to_task_2(t: *const TupleTask, p2: integral_constant<usize>, os: *mut ostream) {
    print_tuple_to_task_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_f64(
        *get_copy_1_tuple::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(t),
        os,
    );
}

pub unsafe fn print_tuple_to_task_3(t: *const TupleTask, p2: integral_constant<usize>, os: *mut ostream) {
    print_tuple_to_task_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinterRef::print(
        get_copy_2_4::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(t),
        os,
    );
}

pub unsafe fn print_tuple_to_usize(t: *const tuple_1_4, p2: integral_constant<usize>, os: *mut ostream) {
    UniversalPrinter::print::<usize>(*get_copy_tuple_5(t), os);
}

pub unsafe fn print_tuple_to_isolate(t: *const TupleIsolateU32, p2: integral_constant<usize>, os: *mut ostream) {
    print_tuple_to::<TupleIsolateU32, Isolate, u32>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print::<u32>(*get_copy_u32_1(t), os);
}

pub unsafe fn print_tuple_to_machine_representation(
    t: *const TupleMachineRepresentationMachineRepresentation,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_tuple_1::<
        TupleMachineRepresentationMachineRepresentation,
        MachineRepresentation,
        TupleMachineRepresentationWriteBarrierKind,
    >(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_tuple::<
        TupleMachineRepresentationWriteBarrierKind,
        2,
        MachineRepresentation,
        WriteBarrierKind,
    >(get_copy_machine_representation_tuple_1(t), os);
}

pub unsafe fn print_tuple_to_parameter_type_1(
    t: *const TupleParameterType,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    UniversalPrinter::print_2::<ParameterType>(get_copy_i32_parameter_type_0(t), os);
}

pub unsafe fn print_tuple_to_parameter_type_2(
    t: *const TupleParameterType,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_parameter_type_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print::<i32>(*get_copy_i32_parameter_type_1(t), os);
}

pub unsafe fn print_tuple_to_node_1(
    t: *const tuple<*mut Node, *mut Node, u32>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    UniversalPrinter::print_ptr::<*mut Node, Node>(*get_copy_0_tuple::<*mut Node, *mut Node, u32>(t), os);
}

pub unsafe fn print_tuple_to_node_2(
    t: *const tuple<*mut Node, *mut Node, u32>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_node_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_ptr::<*mut Node, Node>(*get_copy_1_tuple::<*mut Node, *mut Node, u32>(t), os);
}

pub unsafe fn print_tuple_to_node_3(
    t: *const tuple<*mut Node, *mut Node, u32>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_node_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print::<u32>(*get_copy_2_2::<*mut Node, *mut Node, u32>(t), os);
}

pub unsafe fn print_tuple_to_node_1_2(
    t: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    UniversalPrinter::print_ptr::<*mut Node, Node>(*get_copy_0_3::<*mut Node, *mut Node, *mut Node, *mut Node>(t), os);
}

pub unsafe fn print_tuple_to_node_2_2(
    t: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_node_1_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_ptr::<*mut Node, Node>(*get_copy_1_3::<*mut Node, *mut Node, *mut Node, *mut Node>(t), os);
}

pub unsafe fn print_tuple_to_node_3_2(
    t: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_node_2_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_ptr::<*mut Node, Node>(
        *get_copy_2_tuple::<*mut Node, *mut Node, *mut Node, *mut Node>(t),
        os,
    );
}

pub unsafe fn print_tuple_to_node_4(
    t: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_node_3_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_ptr::<*mut Node, Node>(*get_copy_3_2::<*mut Node, *mut Node, *mut Node, *mut Node>(t), os);
}

pub unsafe fn print_tuple_to_node_2_3(
    t: *const tuple_2<*mut Node, *mut Node>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to::<tuple_2<*mut Node, *mut Node>, Node, *mut Node>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_ptr::<*mut Node, Node>(*get_copy_ptr_1::<Node>(t), os);
}

pub unsafe fn print_tuple_to_value_type_1(
    t: *const tuple<ValueType, bool, SharedFlag>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    UniversalPrinter::print_3::<ValueType>(*get_copy_0_tuple::<ValueType, bool, SharedFlag>(t), os);
}

pub unsafe fn print_tuple_to_value_type_2(
    t: *const tuple<ValueType, bool, SharedFlag>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_value_type_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_bool(*get_copy_1_tuple::<ValueType, bool, SharedFlag>(t), os);
}

pub unsafe fn print_tuple_to_value_type_3(
    t: *const tuple<ValueType, bool, SharedFlag>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    print_tuple_to_value_type_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_3::<SharedFlag>(*get_copy_2_2::<ValueType, bool, SharedFlag>(t), os);
}

pub unsafe fn print_to_tuple(t: *const tuple_0, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_bool(t: *const TupleBoolBool, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_bool_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_ostream(t: *const TupleF64, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_f64(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_i32(t: *const TupleI32TestCaseData, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_i32_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_isolate(t: *const TupleIsolateU32, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_isolate(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_machine_representation(
    t: *const TupleMachineRepresentationMachineRepresentation,
    os: *mut ostream,
) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_machine_representation(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_parameter_type(t: *const TupleParameterType, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_parameter_type_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_u32(t: *const tuple<*mut Node, *mut Node, u32>, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_node_3(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_node(t: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_node_4(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_node_tuple(t: *const tuple_2<*mut Node, *mut Node>, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_node_2_3(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_shared_flag(t: *const tuple<ValueType, bool, SharedFlag>, os: *mut ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_value_type_3(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

/// Overload for std::pair.
pub unsafe fn print_to_u32(value: *const pair<u32, u8>, os: *mut ostream) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print::<u32>((*value).first, os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_u8((*value).second, os);
    print_i8(os, b')' as i8);
}

impl UniversalPrinter {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_i8_ptr(value: *mut i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_i8_ptr(value, os);
    }

    #[inline]
    pub unsafe fn print_str(value: *const i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_str(value, os);
    }

    #[inline]
    pub unsafe fn print_str_2(value: *const u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::print_to_str(value, os);
    }

    #[inline]
    pub unsafe fn print_void(value: *const rt::c_void, os: *mut ostream) {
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
    pub unsafe fn print_i8_2(value: i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_i8(value, os);
    }

    #[inline]
    pub unsafe fn print_wasm_module(value: *const shared_ptr<WasmModule, *const WasmModule>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_wasm_module(value, os);
    }

    #[inline]
    pub unsafe fn print_string_view(value: string_view, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_string_view(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple_3(value: *const tuple_0, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple(value, os);
    }

    #[inline]
    pub unsafe fn print_bool_tuple(value: *const TupleBoolBool, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_bool(value, os);
    }

    #[inline]
    pub unsafe fn print_f64_tuple(value: *const TupleF64, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_ostream(value, os);
    }

    #[inline]
    pub unsafe fn print_i32_tuple(value: *const TupleI32TestCaseData, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_i32(value, os);
    }

    #[inline]
    pub unsafe fn print_isolate_isolate(value: *const TupleIsolateU32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_isolate(value, os);
    }

    #[inline]
    pub unsafe fn print_machine_representation(
        value: *const TupleMachineRepresentationMachineRepresentation,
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
        print_to_tuple_machine_representation(value, os);
    }

    #[inline]
    pub unsafe fn print_parameter_type(value: *const TupleParameterType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_parameter_type(value, os);
    }

    #[inline]
    pub unsafe fn print_node_u32(value: *const tuple<*mut Node, *mut Node, u32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_u32(value, os);
    }

    #[inline]
    pub unsafe fn print_node_node(value: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_node(value, os);
    }

    #[inline]
    pub unsafe fn print_node_node_tuple(value: *const tuple_2<*mut Node, *mut Node>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_node_tuple(value, os);
    }

    #[inline]
    pub unsafe fn print_value_type(value: *const tuple<ValueType, bool, SharedFlag>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_shared_flag(value, os);
    }

    #[inline]
    pub unsafe fn print_i32_unique_ptr(value: *const unique_ptr<i32, default_delete<i32>>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_i32(value, os);
    }

    #[inline]
    pub unsafe fn print_u8_ptr(value: *mut u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::print_to_u8(value, os);
    }

    #[inline]
    pub unsafe fn print_u8(value: u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_object(value: TaggedObject, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        test_utils::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_smi(value: TaggedSmi, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_smi(value, os);
    }

    #[inline]
    pub unsafe fn print_status(value: *const Status, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        status_test_support::print_to(value, os);
    }
}

impl UniversalPrinterOptional<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn print(value: *const OptionalStringBasicString, os: *mut ostream) {
        if !OptionalStringBasicString::to_bool(value) {
            universal_print_2::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_string(OptionalStringBasicString::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }
}

/// universal_print_array(begin, len, os) prints an array of 'len'
/// elements, starting at address 'begin'.
pub unsafe fn universal_print_array(begin: *const u32, len: usize, os: *mut ostream) {
    if len == 0 {
        print_str(os, c"{}".as_ptr());
    } else {
        print_str(os, c"{ ".as_ptr());
        let threshold: usize = 18;
        let chunk_size: usize = 8;
        // If the array has more than kThreshold elements, we'll have to
        // omit some details by printing only the first and the last
        // CHUNK_SIZE elements.
        if len <= threshold {
            print_raw_array_to(begin, len, os);
        } else {
            print_raw_array_to(begin, chunk_size, os);
            print_str(os, c", ..., ".as_ptr());
            print_raw_array_to(begin.add(len).offset((chunk_size as isize).wrapping_neg()), chunk_size, os);
        }
        print_str(os, c" }".as_ptr());
    }
}

/// Implements printing an array type T[N].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterArray {
    pub _empty: u8,
}

impl UniversalPrinterArray {
    /// Prints the given array, omitting some elements when there are too
    /// many.
    #[inline]
    pub unsafe fn print(a: *const [u32; 4], os: *mut ostream) { universal_print_array(a as *const u32, 4, os); }
}

/// Implements printing a reference type T&.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterRef {
    pub _empty: u8,
}

impl UniversalPrinterRef {
    #[inline]
    pub unsafe fn print(value: *const SourceLocation, os: *mut ostream) {
        // Prints the address of the value.  We use reinterpret_cast here
        // as static_cast doesn't compile when T is a function type.
        print_str(ostream::shl_void(print_str(os, c"@".as_ptr()), value as *const rt::c_void), c" ".as_ptr());
        // Then prints the value itself.
        universal_print_2::<SourceLocation, UniversalPrinter>(*value, os);
    }
}

impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn print_str(value: *const u8, os: *mut ostream) { universal_print_str_2(value, os); }

    #[inline]
    pub unsafe fn print_void(value: *const rt::c_void, os: *mut ostream) { universal_print_void(value, os); }

    #[inline]
    pub unsafe fn print_i8_2(value: i8, os: *mut ostream) { universal_print_i8(value, os); }

    #[inline]
    pub unsafe fn print_wasm_module(value: *const shared_ptr<WasmModule, *const WasmModule>, os: *mut ostream) {
        universal_print_wasm_module(value, os);
    }

    #[inline]
    pub unsafe fn print_string(value: *const string, os: *mut ostream) { universal_print_string(value, os); }

    #[inline]
    pub unsafe fn print_string_view(value: string_view, os: *mut ostream) { universal_print_string_view(value, os); }

    #[inline]
    pub unsafe fn print_bool_tuple(value: *const TupleBoolBool, os: *mut ostream) { universal_print_bool(value, os); }

    #[inline]
    pub unsafe fn print_i32_tuple(value: *const TupleI32TestCaseData, os: *mut ostream) {
        universal_print_i32_tuple(value, os);
    }

    #[inline]
    pub unsafe fn print_machine_representation(
        value: *const TupleMachineRepresentationMachineRepresentation,
        os: *mut ostream,
    ) {
        universal_print_machine_representation(value, os);
    }

    #[inline]
    pub unsafe fn print_parameter_type(value: *const TupleParameterType, os: *mut ostream) {
        universal_print_parameter_type(value, os);
    }

    #[inline]
    pub unsafe fn print_value_type(value: *const tuple<ValueType, bool, SharedFlag>, os: *mut ostream) {
        universal_print_value_type(value, os);
    }

    #[inline]
    pub unsafe fn print_i32_unique_ptr(value: *const unique_ptr<i32, default_delete<i32>>, os: *mut ostream) {
        universal_print_i32_unique_ptr(value, os);
    }

    #[inline]
    pub unsafe fn print_u8_ptr(value: *mut u8, os: *mut ostream) { universal_print_u8_ptr(value, os); }

    #[inline]
    pub unsafe fn print_u8(value: u8, os: *mut ostream) { universal_print_u8(value, os); }

    #[inline]
    pub unsafe fn print_object(value: TaggedObject, os: *mut ostream) { universal_print_object(value, os); }

    #[inline]
    pub unsafe fn print_smi(value: TaggedSmi, os: *mut ostream) { universal_print_smi(value, os); }
}

pub unsafe fn universal_terse_print_str(value: *const i8, os: *mut ostream) {
    UniversalTersePrinterStr::print(value, os);
}

pub unsafe fn universal_terse_print_f64(value: f64, os: *mut ostream) { UniversalTersePrinter::print_f64(value, os); }

pub unsafe fn universal_terse_print_f32(value: f32, os: *mut ostream) { UniversalTersePrinter::print_f32(value, os); }

pub unsafe fn universal_terse_print_i32(value: i32, os: *mut ostream) {
    UniversalTersePrinter::print_2::<i32>(value, os);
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

/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn universal_print_i8_ptr(value: *mut i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i8_ptr(value, os);
}

pub unsafe fn universal_print_str(value: *const i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_str(value, os);
}

pub unsafe fn universal_print_str_2(value: *const u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_str_2(value, os);
}

pub unsafe fn universal_print_void(value: *const rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_void(value, os);
}

pub unsafe fn universal_print_i8(value: i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i8_2(value, os);
}

pub unsafe fn universal_print_wasm_module(value: *const shared_ptr<WasmModule, *const WasmModule>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_wasm_module(value, os);
}

pub unsafe fn universal_print_string_view(value: string_view, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_string_view(value, os);
}

pub unsafe fn universal_print_tuple(value: *const tuple_0, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_tuple_3(value, os);
}

pub unsafe fn universal_print_bool(value: *const TupleBoolBool, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_bool_tuple(value, os);
}

pub unsafe fn universal_print_f64(value: *const TupleF64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_f64_tuple(value, os);
}

pub unsafe fn universal_print_i32_tuple(value: *const TupleI32TestCaseData, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i32_tuple(value, os);
}

pub unsafe fn universal_print_isolate(value: *const TupleIsolateU32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_isolate_isolate(value, os);
}

pub unsafe fn universal_print_machine_representation(
    value: *const TupleMachineRepresentationMachineRepresentation,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_machine_representation(value, os);
}

pub unsafe fn universal_print_parameter_type(value: *const TupleParameterType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_parameter_type(value, os);
}

pub unsafe fn universal_print_node(value: *const tuple<*mut Node, *mut Node, u32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_node_u32(value, os);
}

pub unsafe fn universal_print_node_2(
    value: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_node_node(value, os);
}

pub unsafe fn universal_print_node_3(value: *const tuple_2<*mut Node, *mut Node>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_node_node_tuple(value, os);
}

pub unsafe fn universal_print_value_type(value: *const tuple<ValueType, bool, SharedFlag>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_value_type(value, os);
}

pub unsafe fn universal_print_i32_unique_ptr(value: *const unique_ptr<i32, default_delete<i32>>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i32_unique_ptr(value, os);
}

pub unsafe fn universal_print_u8_ptr(value: *mut u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_u8_ptr(value, os);
}

pub unsafe fn universal_print_u8(value: u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_u8(value, os);
}

pub unsafe fn universal_print_object(value: TaggedObject, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_object(value, os);
}

pub unsafe fn universal_print_smi(value: TaggedSmi, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_smi(value, os);
}

pub unsafe fn universal_print_status(value: *const Status, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_status(value, os);
}

pub unsafe fn terse_print_prefix_to_strings(
    t: *const tuple_1<*const i8>,
    p2: integral_constant<usize>,
    strings: *mut vector<string, allocator<string>>,
) {
    rt::object!(ss = stringstream::construct());
    universal_terse_print_str(
        *get_copy_tuple_4::<i8>(t),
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
pub unsafe fn universal_terse_print_tuple_fields_to_strings(
    ret: *mut vector<string, allocator<string>>,
    value: *const tuple_1<*const i8>,
) {
    *ret = vector::<string, allocator<string>>::new();
    let _result = rt::guard(ret);
    terse_print_prefix_to_strings(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub unsafe fn print_to_string_i8_ptr(ret: *mut string, value: *const *mut i8) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinterStr::print(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_str(ret: *mut string, value: *const *const u8) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_str(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_void(ret: *mut string, value: *const *const rt::c_void) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_void(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_i8(ret: *mut string, value: *const i8) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_i8_2(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_wasm_module(ret: *mut string, value: *const shared_ptr<WasmModule, *const WasmModule>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_wasm_module(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_string(ret: *mut string, value: *const string) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_string(value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_string_view(ret: *mut string, value: *const string_view) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_string_view(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_bool(ret: *mut string, value: *const TupleBoolBool) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_bool_tuple(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_i32_tuple(ret: *mut string, value: *const TupleI32TestCaseData) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_i32_tuple(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_machine_representation(
    ret: *mut string,
    value: *const TupleMachineRepresentationMachineRepresentation,
) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_machine_representation(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_parameter_type(ret: *mut string, value: *const TupleParameterType) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_parameter_type(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_value_type(ret: *mut string, value: *const tuple<ValueType, bool, SharedFlag>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_value_type(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_i32_unique_ptr(ret: *mut string, value: *const unique_ptr<i32, default_delete<i32>>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_i32_unique_ptr(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_u8_ptr(ret: *mut string, value: *const *mut u8) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_u8_ptr(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_u8(ret: *mut string, value: *const u8) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_u8(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_stack_slot(ret: *mut string, value: *const StackSlot) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_4::<StackSlot, StackSlot>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_dwarf_encoding_specifiers(ret: *mut string, value: *const DwarfEncodingSpecifiers) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_3::<DwarfEncodingSpecifiers, CharTraitsI8>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_object(ret: *mut string, value: *const TaggedObject) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_object(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_smi(ret: *mut string, value: *const TaggedSmi) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_smi(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_fn(ret: *mut string, value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_fn::<unsafe fn(*mut Visitor, *const rt::c_void)>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}
