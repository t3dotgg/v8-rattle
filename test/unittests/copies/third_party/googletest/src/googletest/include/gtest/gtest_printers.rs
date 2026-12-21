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
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString};
use crate::lib::ostream::{ostream, print_i8, print_str, print_u8};
use crate::lib::set::SetVoid;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::tuple::{
    TupleTask, get_copy_0_2, get_copy_0_tuple, get_copy_1_tuple, get_copy_2_2, get_copy_2_4, get_copy_ptr_0,
    get_copy_ptr_1, get_copy_tuple_5, tuple, tuple_0, tuple_1_3, tuple_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairI32, vector};
use crate::src::base::flags::Flags;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKeyPermission;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector;
use crate::src::codegen::x64::assembler_x64::RoundingMode;
use crate::src::common::globals::{ParseRestriction, VariableLocation};
use crate::src::compiler::backend::instruction::InstructionOperandKind;
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, print_maybe_register_representation};
use crate::src::diagnostics::eh_frame::DwarfEncodingSpecifiers;
use crate::src::flags::flags::FlagValue;
use crate::src::heap::memory_reducer::MemoryReducerId;
use crate::src::objects::objects::print_object;
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::Number;
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, IndependentHeapType, IndependentValueType, ValueType, print_type_index, print_value_type,
};
use crate::src::wasm::wasm_module::{WasmDebugSymbolsType, WasmModule};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_string;
use crate::test_::unittests::test_utils;
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
use crate::test_::unittests::copies::lib::tuple::{
    TupleF32, TupleF64, TupleI32TestCaseData, TupleIsolateU32, TupleMachineRepresentationMachineRepresentation,
    TupleParameterType, get_copy_f32, get_copy_f64_tuple, get_copy_i32_parameter_type_0, get_copy_i32_parameter_type_1,
    get_copy_machine_representation_tuple_1, get_copy_test_case_data_0, get_copy_test_case_data_1, get_copy_u32_1,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::test_utils::print_to_smi;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    ContainerPrinter, ConvertibleToIntegerPrinter, FormatForComparison, FunctionPointerPrinter, PointerPrinter,
    StreamPrinter, UniversalPrinter, UniversalPrinterNulloptT, UniversalPrinterOptional, UniversalTersePrinter,
    print_to_i8_ptr, print_to_string_view, print_to_u8, print_tuple_to_isolate_1, print_tuple_to_tuple_1_2,
    print_tuple_to_tuple_2, universal_print, universal_print_2, universal_print_3, universal_print_4,
    universal_print_ptr,
};
use crate::third_party::googletest::src::googletest::src::gtest_printers::{print_to_i8, print_to_str};
use crate::third_party::inspector_protocol::crdtp::status_test_support;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl ContainerPrinter {
    #[inline]
    pub unsafe fn print_value_i8_array(container: Ptr<array<i8, 4>>, os: Ptr<ostream>) {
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
            universal_print::<_, UniversalPrinter>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_void(container: Ptr<SetVoid>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin = container.begin();
        let end = container.end();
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
            universal_print::<_, UniversalPrinter>(*elem, os);
            count = count.wrapping_add(1);
            begin.inc();
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_string_unordered_set(container: Ptr<UnorderedSetString>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin = container.begin();
        let end = container.end();
        while ne_hash_const_iterator(begin, end) {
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
            universal_print_string(elem, os);
            count = count.wrapping_add(1);
            begin.inc();
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i32_pair(container: Ptr<VectorI32PairI32>, os: Ptr<ostream>) {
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
            universal_print_4(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_string_vector(container: Ptr<vector<string, allocator<string>>>, os: Ptr<ostream>) {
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
            universal_print_string(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_u8_vector_2(container: Ptr<vector<u8, allocator<u8>>>, os: Ptr<ostream>) {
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
    pub unsafe fn print_value_snapshot_scope_id(
        container: Ptr<vector<SnapshotScopeId, allocator<SnapshotScopeId>>>,
        os: Ptr<ostream>,
    ) {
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
            universal_print_3(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_object(container: Ptr<vector<TaggedObject, allocator<TaggedObject>>>, os: Ptr<ostream>) {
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
            universal_print::<_, UniversalPrinter>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_i8_vector(container: Ptr<Vector<i8>>, os: Ptr<ostream>) {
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
            universal_print::<_, UniversalPrinter>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_u8_vector(container: Ptr<Vector<u8>>, os: Ptr<ostream>) {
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
            universal_print_u8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_basic_block(container: Ptr<BasicBlock>, os: Ptr<ostream>) {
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

    #[inline]
    pub unsafe fn print_value_node_inputs(container: Ptr<NodeInputs>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin = container.begin();
        let end = container.end();
        while begin.ne(end) {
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
            universal_print_ptr(elem, os);
            count = count.wrapping_add(1);
            begin.inc();
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_node_uses(container: Ptr<NodeUses>, os: Ptr<ostream>) {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let begin = container.begin();
        let end = container.end();
        while begin.ne(end) {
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
            universal_print_ptr(elem, os);
            count = count.wrapping_add(1);
            begin.inc();
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }
}

impl FunctionPointerPrinter {
    #[inline]
    pub unsafe fn print_value(p: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: Ptr<ostream>) {
        if p.is_none() {
            print_str(os, c"NULL".p());
        } else {
            // T is a function type, so '*os << p' doesn't do what we want
            // (it just prints p as bool).  We want to print p as a const
            // void*.
            os.shl_void(Ptr::new(rt::fn_address(p) as *mut rt::c_void));
        }
    }

    #[inline]
    pub unsafe fn print_value_2(p: Option<unsafe fn(*mut rt::c_void)>, os: Ptr<ostream>) {
        if p.is_none() {
            print_str(os, c"NULL".p());
        } else {
            // T is a function type, so '*os << p' doesn't do what we want
            // (it just prints p as bool).  We want to print p as a const
            // void*.
            os.shl_void(Ptr::new(rt::fn_address(p) as *mut rt::c_void));
        }
    }
}

impl StreamPrinter {
    #[inline]
    pub unsafe fn print_value_detail_level(value: DetailLevel, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value as u8);
    }

    #[inline]
    pub unsafe fn print_value_usize(value: Ptr<atomic<usize, __atomic_base<usize>>>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_usize(value.to_value());
    }

    #[inline]
    pub unsafe fn print_value_use_counter_feature(value: UseCounterFeature, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_promise_state(value: PromiseState, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_source_location(value: SourceLocation, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_bool(value.to_bool());
    }

    #[inline]
    pub unsafe fn print_value_flag1(value: Flag1, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_test_flag(value: TestFlag, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_isize(value as isize);
    }

    #[inline]
    pub unsafe fn print_value_option(value: Option_, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_operator_property_flags(value: Flags<OperatorProperty, u8>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value.to_mask_type());
    }

    #[inline]
    pub unsafe fn print_value_memory_protection_key_permission(value: MemoryProtectionKeyPermission, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_u32(value: FlagValue<u32>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_u32(value.to_value());
    }

    #[inline]
    pub unsafe fn print_value_heap_entry_type(value: HeapEntryType, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_heap_graph_edge_type(value: HeapGraphEdgeType, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_memory_reducer_id(value: MemoryReducerId, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_parse_restriction(value: ParseRestriction, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_bool(!matches!(value, ParseRestriction::NO_PARSE_RESTRICTION));
    }

    #[inline]
    pub unsafe fn print_value_rounding_mode(value: RoundingMode, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_scope_info_flags(value: ScopeInfoFlags, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_u32(value.to_value());
    }

    #[inline]
    pub unsafe fn print_value_heap_object(value: TaggedHeapObject, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base));
    }

    #[inline]
    pub unsafe fn print_value_number(value: TaggedUnion<Number, TaggedObject>, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, value.base);
    }

    #[inline]
    pub unsafe fn print_value_variable_location(value: VariableLocation, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value as u8);
    }

    #[inline]
    pub unsafe fn print_value_displacement_mode(value: DisplacementMode, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_instruction_operand_kind(value: InstructionOperandKind, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_operator_property(value: OperatorProperty, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_u8(os, value as u8);
    }

    #[inline]
    pub unsafe fn print_value_register_representation(value: RegisterRepresentation, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_maybe_register_representation(os, value.base);
    }

    #[inline]
    pub unsafe fn print_value_canonical_type_index(value: CanonicalTypeIndex, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_type_index(os, value.base);
    }

    #[inline]
    pub unsafe fn print_value_compile_type(value: CompileType, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_independent_heap_type(value: IndependentHeapType, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_value_type(os, value.to_value_type());
    }

    #[inline]
    pub unsafe fn print_value_independent_value_type(value: IndependentValueType, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_value_type(os, value.to_value_type());
    }

    #[inline]
    pub unsafe fn print_value_trap_handler_style(value: TrapHandlerStyle, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
    }

    #[inline]
    pub unsafe fn print_value_wasm_debug_symbols_type(value: WasmDebugSymbolsType, os: Ptr<ostream>) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        os.shl_i32(value as i32);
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
pub unsafe fn print_with_fallback_foo(value: Ptr<Ptr<Foo>>, os: Ptr<ostream>) {
    PointerPrinter::print_value::<Foo>(rt::load_volatile::<Ptr<Foo>>(value), os);
}

pub unsafe fn print_with_fallback_gc_info(value: Ptr<[GCInfo; 0]>, os: Ptr<ostream>) {
    PointerPrinter::print_value::<GCInfo>(value.cast(), os);
}

pub unsafe fn print_with_fallback_stack_slot(value: StackSlot, os: Ptr<ostream>) {
    ConvertibleToIntegerPrinter::print_value(value.to_usize() as isize, os);
}

impl FormatForComparison {
    #[inline]
    pub unsafe fn format_wasm_module(ret: Ptr<string>, value: Ptr<shared_ptr<WasmModule>>) {
        print_to_string_wasm_module(ret, value);
    }

    #[inline]
    pub unsafe fn format_dwarf_encoding_specifiers(ret: Ptr<string>, value: Ptr<DwarfEncodingSpecifiers>) {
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
    ret: Ptr<string>,
    value: Ptr<shared_ptr<WasmModule>>,
    p2: Ptr<Ptr<rt::c_void>>,
) {
    FormatForComparison::format_wasm_module(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_dwarf_encoding_specifiers(
    ret: Ptr<string>,
    value: Ptr<DwarfEncodingSpecifiers>,
    p2: Ptr<u8>,
) {
    FormatForComparison::format_dwarf_encoding_specifiers(ret, value);
}

// Overload for C arrays.  Multi-dimensional arrays are printed
// properly.

/// Prints the given number of elements in an array, without printing
/// the curly braces.
pub unsafe fn print_raw_array_to(a: Ptr<u32>, count: usize, os: Ptr<ostream>) {
    universal_print_2(*a.add(0), os);
    let mut i: usize = 1;
    while i != count {
        print_str(os, c", ".p());
        universal_print_2(*a.add(i), os);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn print_smart_pointer_wasm_module(ptr: Ptr<shared_ptr<WasmModule>>, os: Ptr<ostream>, p3: i32) {
    if eq_value_ptrrtcvoid(*ptr, Ptr::null()) {
        print_str(os, c"(nullptr)".p());
    } else {
        print_str(print_str(os, c"(ptr = ".p()).shl_void(ptr.get().cast()), c", value = ".p());
        UniversalPrinter::print_3((*ptr).deref(), os);
        print_str(os, c")".p());
    }
}

pub unsafe fn print_smart_pointer_i32(ptr: Ptr<unique_ptr<i32, default_delete<i32>>>, os: Ptr<ostream>, p3: i32) {
    if eq_unique_ptr(*ptr, Ptr::null()) {
        print_str(os, c"(nullptr)".p());
    } else {
        print_str(print_str(os, c"(ptr = ".p()).shl_void(ptr.get().cast()), c", value = ".p());
        UniversalPrinter::print_2(*(*ptr).deref(), os);
        print_str(os, c")".p());
    }
}

pub unsafe fn print_to(ptr: Ptr<shared_ptr<WasmModule>>, os: Ptr<ostream>) {
    print_smart_pointer_wasm_module(ptr, os, 0);
}

pub unsafe fn print_tuple_to_f64(t: Ptr<TupleF64>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    UniversalPrinter::print_f64(*get_copy_f64_tuple(t), os);
}

pub unsafe fn print_tuple_to_i32_1(t: Ptr<TupleI32TestCaseData>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    UniversalPrinter::print_2(*get_copy_test_case_data_0(t), os);
}

pub unsafe fn print_tuple_to_i32_2(t: Ptr<TupleI32TestCaseData>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    print_tuple_to_i32_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_3(get_copy_test_case_data_1(t), os);
}

pub unsafe fn print_tuple_to_task_1(t: Ptr<TupleTask>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    UniversalPrinter::print_4(get_copy_0_tuple(t), os);
}

pub unsafe fn print_tuple_to_task_3(t: Ptr<TupleTask>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    print_tuple_to_tuple_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinterRef::print(get_copy_2_4(t), os);
}

pub unsafe fn print_tuple_to_usize(t: Ptr<tuple_1_3>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    UniversalPrinter::print_2(*get_copy_tuple_5(t), os);
}

pub unsafe fn print_tuple_to_isolate(t: Ptr<TupleIsolateU32>, p2: integral_constant<usize>, os: Ptr<ostream>) {
    print_tuple_to_isolate_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_2(*get_copy_u32_1(t), os);
}

pub unsafe fn print_tuple_to_machine_representation(
    t: Ptr<TupleMachineRepresentationMachineRepresentation>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_tuple_1_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_tuple(get_copy_machine_representation_tuple_1(t), os);
}

pub unsafe fn print_tuple_to_parameter_type_1(
    t: Ptr<TupleParameterType>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    UniversalPrinter::print_3(get_copy_i32_parameter_type_0(t), os);
}

pub unsafe fn print_tuple_to_parameter_type_2(
    t: Ptr<TupleParameterType>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_parameter_type_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_2(*get_copy_i32_parameter_type_1(t), os);
}

pub unsafe fn print_tuple_to_node_1(
    t: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    UniversalPrinter::print_ptr(*get_copy_0_tuple(t), os);
}

pub unsafe fn print_tuple_to_node_2(
    t: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_node_1(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_ptr(*get_copy_1_tuple(t), os);
}

pub unsafe fn print_tuple_to_node_3(
    t: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_node_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_2(*get_copy_2_2(t), os);
}

pub unsafe fn print_tuple_to_node_1_2(
    t: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    UniversalPrinter::print_ptr(*get_copy_0_2(t), os);
}

pub unsafe fn print_tuple_to_node_1_3(
    t: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    UniversalPrinter::print_ptr(*get_copy_ptr_0(t), os);
}

pub unsafe fn print_tuple_to_node_2_2(
    t: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_node_1_3(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print_ptr(*get_copy_ptr_1(t), os);
}

pub unsafe fn print_tuple_to_value_type_1(
    t: Ptr<tuple<ValueType, bool, SharedFlag>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    UniversalPrinter::print::<ValueType, _, StreamPrinter>(*get_copy_0_tuple(t), os);
}

pub unsafe fn print_tuple_to_value_type_3(
    t: Ptr<tuple<ValueType, bool, SharedFlag>>,
    p2: integral_constant<usize>,
    os: Ptr<ostream>,
) {
    print_tuple_to_tuple_2(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".p());
    UniversalPrinter::print::<SharedFlag, _, StreamPrinter>(*get_copy_2_2(t), os);
}

pub unsafe fn print_to_tuple(t: Ptr<tuple_0>, os: Ptr<ostream>) {
    print_str(os, c"(".p());
    print_str(os, c")".p());
}

/// Overload for std::pair.
pub unsafe fn print_to_pair_i32(value: Ptr<pair<i32, pair<i32, i32>>>, os: Ptr<ostream>) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print_2(value.first, os);
    print_str(os, c", ".p());
    UniversalPrinter::print_4(value.second.p(), os);
    print_i8(os, b')' as i8);
}

pub unsafe fn print_to_pair_u32(value: Ptr<pair<u32, u8>>, os: Ptr<ostream>) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print_2(value.first, os);
    print_str(os, c", ".p());
    UniversalPrinter::print_u8(value.second, os);
    print_i8(os, b')' as i8);
}

impl UniversalPrinter {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_i8_ptr(value: Ptr<i8>, os: Ptr<ostream>) {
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
    pub unsafe fn print_str(value: Ptr<i8>, os: Ptr<ostream>) {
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
    pub unsafe fn print_str_2(value: Ptr<u8>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        gtest_printers::print_to_str(value, os);
    }

    #[inline]
    pub unsafe fn print_i8_2(value: i8, os: Ptr<ostream>) {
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
    pub unsafe fn print_wasm_module(value: Ptr<shared_ptr<WasmModule>>, os: Ptr<ostream>) {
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
    pub unsafe fn print_string_view(value: string_view, os: Ptr<ostream>) {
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
    pub unsafe fn print_tuple_2(value: Ptr<tuple_0>, os: Ptr<ostream>) {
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
    pub unsafe fn print_u8_ptr(value: Ptr<u8>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_u8(value, os);
    }

    #[inline]
    pub unsafe fn print_u8(value: u8, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::third_party::googletest::src::googletest::src::gtest_printers::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_object(value: TaggedObject, os: Ptr<ostream>) {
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
    pub unsafe fn print_smi(value: TaggedSmi, os: Ptr<ostream>) {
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
    pub unsafe fn print_status(value: Ptr<Status>, os: Ptr<ostream>) {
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
    pub unsafe fn print(value: Ptr<OptionalStringBasicString>, os: Ptr<ostream>) {
        if !value.to_bool() {
            universal_print::<_, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_string((*value).deref(), os);
            print_i8(os, b')' as i8);
        }
    }
}

/// universal_print_array(begin, len, os) prints an array of 'len'
/// elements, starting at address 'begin'.
pub unsafe fn universal_print_array(begin: Ptr<u32>, len: usize, os: Ptr<ostream>) {
    if len == 0 {
        print_str(os, c"{}".p());
    } else {
        print_str(os, c"{ ".p());
        let threshold: usize = 18;
        let chunk_size: usize = 8;
        // If the array has more than kThreshold elements, we'll have to
        // omit some details by printing only the first and the last
        // CHUNK_SIZE elements.
        if len <= threshold {
            print_raw_array_to(begin, len, os);
        } else {
            print_raw_array_to(begin, chunk_size, os);
            print_str(os, c", ..., ".p());
            print_raw_array_to(begin.add(len).offset((chunk_size as isize).wrapping_neg()), chunk_size, os);
        }
        print_str(os, c" }".p());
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
    pub unsafe fn print(a: Ptr<[u32; 4]>, os: Ptr<ostream>) { universal_print_array(a.cast(), 4, os); }
}

/// Implements printing a reference type T&.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterRef {
    pub _empty: u8,
}

impl UniversalPrinterRef {
    #[inline]
    pub unsafe fn print(value: Ptr<SourceLocation>, os: Ptr<ostream>) {
        // Prints the address of the value.  We use reinterpret_cast here
        // as static_cast doesn't compile when T is a function type.
        print_str(print_str(os, c"@".p()).shl_void(value.cast()), c" ".p());
        // Then prints the value itself.
        universal_print::<_, UniversalPrinter>(*value, os);
    }
}

impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn print_str(value: Ptr<u8>, os: Ptr<ostream>) { universal_print_str(value, os); }

    #[inline]
    pub unsafe fn print_i8(value: i8, os: Ptr<ostream>) { universal_print_i8(value, os); }

    #[inline]
    pub unsafe fn print_wasm_module(value: Ptr<shared_ptr<WasmModule>>, os: Ptr<ostream>) {
        universal_print_wasm_module(value, os);
    }

    #[inline]
    pub unsafe fn print_string(value: Ptr<string>, os: Ptr<ostream>) { universal_print_string(value, os); }

    #[inline]
    pub unsafe fn print_u8_ptr(value: Ptr<u8>, os: Ptr<ostream>) { universal_print_u8_ptr(value, os); }

    #[inline]
    pub unsafe fn print_u8(value: u8, os: Ptr<ostream>) { universal_print_u8(value, os); }
}

pub unsafe fn universal_terse_print(value: i32, os: Ptr<ostream>) { UniversalTersePrinter::print_2(value, os); }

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
pub unsafe fn universal_print_i8_ptr(value: Ptr<i8>, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i8_ptr(value, os);
}

pub unsafe fn universal_print_str(value: Ptr<u8>, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_str_2(value, os);
}

pub unsafe fn universal_print_i8(value: i8, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i8_2(value, os);
}

pub unsafe fn universal_print_wasm_module(value: Ptr<shared_ptr<WasmModule>>, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_wasm_module(value, os);
}

pub unsafe fn universal_print_u8_ptr(value: Ptr<u8>, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_u8_ptr(value, os);
}

pub unsafe fn universal_print_u8(value: u8, os: Ptr<ostream>) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_u8(value, os);
}

pub unsafe fn terse_print_prefix_to_strings_f64(
    t: Ptr<TupleF64>,
    p2: integral_constant<usize>,
    strings: Ptr<vector<string, allocator<string>>>,
) {
    rt::object!(ss = stringstream::construct());
    gtest_printers::universal_terse_print::<_, UniversalTersePrinter, UniversalPrinter>(
        *get_copy_f64_tuple(t),
        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
    );
    rt::object!(string, t_2 = ss.str());
    strings.push_back(t_2);
}

pub unsafe fn terse_print_prefix_to_strings_f32(
    t: Ptr<TupleF32>,
    p2: integral_constant<usize>,
    strings: Ptr<vector<string, allocator<string>>>,
) {
    rt::object!(ss = stringstream::construct());
    gtest_printers::universal_terse_print::<_, UniversalTersePrinter, UniversalPrinter>(
        *get_copy_f32(t),
        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
    );
    rt::object!(string, t_2 = ss.str());
    strings.push_back(t_2);
}

pub unsafe fn print_to_string_str(ret: Ptr<string>, value: Ptr<Ptr<u8>>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_str(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_i8(ret: Ptr<string>, value: Ptr<i8>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_i8(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_wasm_module(ret: Ptr<string>, value: Ptr<shared_ptr<WasmModule>>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_wasm_module(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_string(ret: Ptr<string>, value: Ptr<string>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_string(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_u8_ptr(ret: Ptr<string>, value: Ptr<Ptr<u8>>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_u8_ptr(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_u8(ret: Ptr<string>, value: Ptr<u8>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_u8(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_dwarf_encoding_specifiers(ret: Ptr<string>, value: Ptr<DwarfEncodingSpecifiers>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_3(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}
