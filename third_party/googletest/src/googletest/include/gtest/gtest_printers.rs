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

use crate::include::cppgc::cross_thread_persistent::ToGCedPtr;
use crate::include::cppgc::heap_statistics::DetailLevel;
use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::atomic::AtomicUsize;
use crate::lib::filesystem::path;
use crate::lib::functional::less;
use crate::lib::ios::ios_base;
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::MapI32I32PairAllocator;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, nullopt_t, optional};
use crate::lib::ostream::{Shl, basic_ostream, print_i8, print_str};
use crate::lib::set::{SetI32Allocator, SetUsizeAllocator, SetVoid, set};
use crate::lib::span::span;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{BasicStringI32, CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{GetValue, __tree, __tree_const_iterator, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::{get_t, get_t_0_tuple_2, get_t_1_tuple_2, get_t_1_tuple_3, tuple, tuple_2};
use crate::lib::type_traits::integral_constant;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorI32Allocator, VectorI32PairAllocatorI32, VectorObjectTaggedAllocator, VectorStringAllocator,
    VectorU16Allocator, VectorU32Allocator, VectorWasmType, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::address_region::{AddressRegion, PrintOpcode};
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::platform::time::Time;
use crate::src::base::small_vector::{Begin, End};
use crate::src::base::strong_alias::{PrintGcEpoch, StrongAlias};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::TNode;
use crate::src::codegen::x64::assembler_x64::RoundingMode;
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, LanguageMode, ParseRestriction, ScopeType, VariableAllocationInfo,
    VariableLocation,
};
use crate::src::compiler::backend::instruction::InstructionOperandKind;
use crate::src::compiler::backend::instruction_codes::{AddressingMode, ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::compiler::common_operator::{DeoptimizeParameters, IfValueParameters};
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::ComparisonOpKind;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType, print_type};
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::PrintArrayType;
use crate::src::heap::memory_reducer::MemoryReducerId;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::print_object;
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMaskUsize};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedNumber, TaggedObject, TaggedReadOnly, TaggedSmi,
};
use crate::src::profiler::heap_snapshot_generator::{HeapEntryType, HeapGraphEdgeType};
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
use crate::src::wasm::value_type::{CanonicalTypeIndex, IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::{AddressType, WasmDebugSymbolsType};
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::googletest::src::googletest::src::gtest_printers::{
    print_bytes_in_object_to, print_string_to, print_wide_string_to,
};
#[cfg(feature = "tests")]
use crate::src::torque::source_positions::SourcePosition;
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::{BasicCrossThreadPersistent, ToDerivedGCedPtr};
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMemberCompactableGCed;
#[cfg(feature = "unittests")]
use crate::lib::map::MapI32UseCounterFeature;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleBoolValueType, TupleNodePtrNodeNode_3, TupleNodePtrNodeU32, TupleSharedFlagStrongAliasValueType,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorSnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, BinaryOperation, LoadWithToInt64Extension, MemoryAccess, OverflowBinopOp,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinterSourceLocation, UniversalPrinterU32, print_to_canonical_type_index, print_to_compactable_g_ced,
    print_to_compile_type, print_to_detail_level, print_to_displacement_mode, print_to_flag1, print_to_heap_entry_type,
    print_to_heap_graph_edge_type, print_to_heap_object, print_to_i32_map, print_to_i32_pair_vector, print_to_i32_span,
    print_to_i32_span_2, print_to_i32_vector, print_to_i32_vector_2, print_to_i8_array, print_to_i8_vector,
    print_to_independent_heap_type, print_to_independent_value_type, print_to_instruction_operand_kind,
    print_to_large_sampled_object, print_to_memory_reducer_id, print_to_node_inputs, print_to_node_uses,
    print_to_number, print_to_object, print_to_operator_property, print_to_operator_property_flags, print_to_option,
    print_to_parse_restriction, print_to_promise_state, print_to_register_representation, print_to_rounding_mode,
    print_to_scope_info_flags, print_to_snapshot_scope_id, print_to_source_location, print_to_string_i8_ptr,
    print_to_string_object, print_to_string_smi, print_to_string_stack_slot, print_to_string_str,
    print_to_string_string, print_to_string_string_view, print_to_string_u8, print_to_string_u8_ptr,
    print_to_string_unordered_set, print_to_string_vector, print_to_sub_class, print_to_super_class,
    print_to_test_flag, print_to_trap_handler_style, print_to_u32, print_to_u32_bit_mask, print_to_u32_flag_value,
    print_to_use_counter_feature, print_to_use_counter_feature_map, print_to_usize_atomic, print_to_usize_bit_mask,
    print_to_variable_location, print_to_void_ptr, print_to_void_ptr_set, print_to_wasm_debug_symbols_type,
    print_tuple_to_i32, print_tuple_to_isolate, print_tuple_to_node_3, print_tuple_to_node_4, print_tuple_to_usize,
    print_tuple_to_value_type_3, print_with_fallback_foo, print_with_fallback_gc_info, print_with_fallback_stack_slot,
    universal_print_u8, universal_terse_print_f32, universal_terse_print_f64, universal_terse_print_i32,
    universal_terse_print_str,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, GCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{SubClass, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use rt::offset_of;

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
    pub unsafe fn print_value<T: Copy>(container: *const T, os: *mut basic_ostream)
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
        os: *mut basic_ostream,
    ) where
        set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<
                *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
                __tree_const_iterator<T, *mut U>,
            > + End<
                *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
                __tree_const_iterator<T, *mut U>,
            >,
        U: GetValue<T>,
        basic_ostream: Shl<T>,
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
    pub unsafe fn print_value_vector<T: Copy>(container: *const vector<T, allocator<T>>, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        let max_count: usize = 32; // The maximum number of elements to print.
        print_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            vector::<T, allocator<T>>::begin_const(container).__i,
            vector::<T, allocator<T>>::end_const(container).__i,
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
            universal_print::<T>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            print_i8(os, b' ' as i8);
        }
        print_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_value_2<T: Copy, U: Copy>(container: *const T, os: *mut basic_ostream)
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

pub trait PrintValue_3<T, T_2>: Sized {
    unsafe fn print_value(value: T, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintValue_3<*const T, T> for ContainerPrinter
where
    T: Begin<*const T, __wrap_iter<*const u8>> + End<*const T, __wrap_iter<*const u8>>,
{
    #[inline(always)]
    unsafe fn print_value(container: *const T, os: *mut basic_ostream) {
        ContainerPrinter::print_value::<T>(container, os)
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

pub trait PrintValue_2<T>: Sized {
    unsafe fn print_value(p: Option<T>, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
impl PrintValue_2<unsafe fn(*mut Visitor, *const rt::c_void)> for FunctionPointerPrinter {
    #[inline(always)]
    unsafe fn print_value(p: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: *mut basic_ostream) {
        FunctionPointerPrinter::print_value(p, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintValue_2<unsafe fn(*mut rt::c_void)> for FunctionPointerPrinter {
    #[inline(always)]
    unsafe fn print_value(p: Option<unsafe fn(*mut rt::c_void)>, os: *mut basic_ostream) {
        FunctionPointerPrinter::print_value_2(p, os)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerPrinter {
    pub _empty: u8,
}

impl PointerPrinter {
    #[inline]
    pub unsafe fn print_value<T: Copy>(p: *mut T, os: *mut basic_ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            basic_ostream::shl_void(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn print_value_const<T: Copy>(p: *const T, os: *mut basic_ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            basic_ostream::shl_void(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn print_value_void(p: *mut rt::c_void, os: *mut basic_ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            basic_ostream::shl_void(os, p);
        }
    }
}

pub trait PrintValue<T, T_2>: Sized {
    unsafe fn print_value(p: T, os: *mut basic_ostream);
}

impl<T: Copy> PrintValue<*mut T, T> for PointerPrinter {
    #[inline(always)]
    unsafe fn print_value(p: *mut T, os: *mut basic_ostream) { PointerPrinter::print_value::<T>(p, os) }
}

impl<T: Copy> PrintValue<*const T, T> for PointerPrinter {
    #[inline(always)]
    unsafe fn print_value(p: *const T, os: *mut basic_ostream) { PointerPrinter::print_value_const::<T>(p, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamPrinter {
    pub _empty: u8,
}

impl StreamPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_value_2<T: Copy>(value: *const T, os: *mut basic_ostream)
    where
        T: ToDerivedGCedPtr,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        basic_ostream::shl_void(os, <T as ToDerivedGCedPtr>::to_derived_g_ced_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_3<T: Copy, U: Copy>(value: *const T, os: *mut basic_ostream)
    where
        T: ToGCedPtr<U>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        basic_ostream::shl_void(os, <T as ToGCedPtr<U>>::to_g_ced_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_4<T: Copy>(value: T, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <basic_ostream as Shl<T>>::shl(os, value);
    }

    #[inline]
    pub unsafe fn print_value_5<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut basic_ostream)
    where
        *mut basic_ostream: PrintGcEpoch<T, U, V>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut basic_ostream as PrintGcEpoch<T, U, V>>::print_gc_epoch(os, value);
    }

    #[inline]
    pub unsafe fn print_value<T: Copy>(value: T, os: *mut basic_ostream)
    where
        *mut basic_ostream: PrintOpcode<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut basic_ostream as PrintOpcode<T>>::print_opcode(os, value);
    }

    #[inline]
    pub unsafe fn print_value_flags<T: Copy>(value: Flags<T, u32, u32>, os: *mut basic_ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        basic_ostream::shl_u32(os, value.to_u32());
    }

    #[inline]
    pub unsafe fn print_value_6<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
    where
        *mut basic_ostream: PrintArrayType<T, U>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut basic_ostream as PrintArrayType<T, U>>::print_array_type(os, value);
    }

    #[inline]
    pub unsafe fn print_value_t_node<T: Copy>(value: TNode<T>, os: *mut basic_ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        basic_ostream::shl_void(os, value.to_node_ptr() as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn print_value_tagged<T: Copy>(value: Tagged<T>, os: *mut basic_ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base.base));
    }

    #[inline]
    pub unsafe fn print_value_read_only_tagged<T: Copy>(
        value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
        os: *mut basic_ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_object(os, TaggedObject::from_tagged_impl(value.base.base.base));
    }

    #[inline]
    pub unsafe fn print_value_7<T: Copy>(value: *const T, os: *mut basic_ostream)
    where
        *mut basic_ostream: PrintOpcode<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <*mut basic_ostream as PrintOpcode<T>>::print_opcode(os, *value);
    }

    #[inline]
    pub unsafe fn print_value_8<T: Copy>(value: *const T, os: *mut basic_ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        print_type(os, value as *const Type);
    }

    #[inline]
    pub unsafe fn print_value_9(value: u32, os: *mut basic_ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        basic_ostream::shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn print_value_10<T: Copy>(value: *const T, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        <basic_ostream as Shl<T>>::shl(os, rt::load_volatile(value));
    }
}

impl<T: Copy, U: Copy> PrintValue_3<T, U> for StreamPrinter
where
    *mut basic_ostream: PrintOpcode<T>,
{
    #[inline(always)]
    unsafe fn print_value(value: T, os: *mut basic_ostream) { StreamPrinter::print_value::<T>(value, os) }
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
    pub unsafe fn print_value(value: isize, os: *mut basic_ostream) { basic_ostream::shl_isize(os, value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawBytesPrinter {
    pub _empty: u8,
}

impl RawBytesPrinter {
    /// SFINAE on `sizeof` to make sure we have a complete type.
    #[inline]
    pub unsafe fn print_value<T: Copy>(value: *const T, os: *mut basic_ostream) {
        // Load bearing cast to void* to support iOS
        print_bytes_in_object_to(value as *const u8, size_of::<T>(), os);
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
pub unsafe fn print_with_fallback_ptr<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    PointerPrinter: PrintValue<T, U>,
{
    <PointerPrinter as PrintValue<T, U>>::print_value(value, os);
}

pub unsafe fn print_with_fallback<T: Copy>(value: *const T, os: *mut basic_ostream) {
    RawBytesPrinter::print_value::<T>(value, os);
}

pub trait PrintWithFallback<T>: Sized {
    unsafe fn print_with_fallback(value: Self, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_with_fallback_2<T: Copy>(value: *const T, os: *mut basic_ostream)
where
    T: ToDerivedGCedPtr,
{
    StreamPrinter::print_value_2::<T>(value, os);
}

pub unsafe fn print_with_fallback_3<T: Copy, U: Copy>(value: *const T, os: *mut basic_ostream)
where
    T: ToGCedPtr<U>,
{
    StreamPrinter::print_value_3::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_4<T: Copy>(value: T, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    StreamPrinter::print_value_4::<T>(value, os);
}

pub unsafe fn print_with_fallback_5<T: Copy, U: Copy, T_2: Copy>(value: T, os: *mut basic_ostream)
where
    U: PrintValue_3<T, T_2>,
{
    <U as PrintValue_3<T, T_2>>::print_value(value, os);
}

pub unsafe fn print_with_fallback_6<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintGcEpoch<T, U, V>,
{
    StreamPrinter::print_value_5::<T, U, V>(value, os);
}

pub unsafe fn print_with_fallback_set<T: Copy, U: Copy>(
    value: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    os: *mut basic_ostream,
) where
    set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>
        + End<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>,
    U: GetValue<T>,
    basic_ostream: Shl<T>,
{
    ContainerPrinter::print_value_set::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_vector<T: Copy>(value: *const vector<T, allocator<T>>, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    ContainerPrinter::print_value_vector::<T>(value, os);
}

pub unsafe fn print_with_fallback_flags<T: Copy>(value: Flags<T, u32, u32>, os: *mut basic_ostream) {
    StreamPrinter::print_value_flags::<T>(value, os);
}

pub unsafe fn print_with_fallback_7<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintArrayType<T, U>,
{
    StreamPrinter::print_value_6::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_t_node<T: Copy>(value: TNode<T>, os: *mut basic_ostream) {
    StreamPrinter::print_value_t_node::<T>(value, os);
}

pub unsafe fn print_with_fallback_tagged<T: Copy>(value: Tagged<T>, os: *mut basic_ostream) {
    StreamPrinter::print_value_tagged::<T>(value, os);
}

pub unsafe fn print_with_fallback_read_only_tagged<T: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    os: *mut basic_ostream,
) {
    StreamPrinter::print_value_read_only_tagged::<T>(value, os);
}

pub unsafe fn print_with_fallback_8<T: Copy, U: Copy>(value: *const T, os: *mut basic_ostream)
where
    T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
{
    ContainerPrinter::print_value_2::<T, U>(value, os);
}

pub unsafe fn print_with_fallback_9<T: Copy>(value: *const T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintOpcode<T>,
{
    StreamPrinter::print_value_7::<T>(value, os);
}

pub unsafe fn print_with_fallback_10<T: Copy>(value: *const T, os: *mut basic_ostream) {
    StreamPrinter::print_value_8::<T>(value, os);
}

pub unsafe fn print_with_fallback_11(value: u32, os: *mut basic_ostream) { StreamPrinter::print_value_9(value, os); }

pub unsafe fn print_with_fallback_fn<T: Copy>(value: Option<T>, os: *mut basic_ostream)
where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    <FunctionPointerPrinter as PrintValue_2<T>>::print_value(value, os);
}

pub unsafe fn print_with_fallback_void(value: *mut rt::c_void, os: *mut basic_ostream) {
    PointerPrinter::print_value_void(value, os);
}

pub unsafe fn print_with_fallback_12<T: Copy>(value: *const T, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    StreamPrinter::print_value_10::<T>(value, os);
}

#[cfg(feature = "unittests")]
impl PrintWithFallback<*mut Foo> for *const *mut Foo {
    #[inline(always)]
    unsafe fn print_with_fallback(value: Self, os: *mut basic_ostream) { print_with_fallback_foo(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintWithFallback<[GCInfo; 0]> for *const [GCInfo; 0] {
    #[inline(always)]
    unsafe fn print_with_fallback(value: Self, os: *mut basic_ostream) { print_with_fallback_gc_info(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintWithFallback<StackSlot> for StackSlot {
    #[inline(always)]
    unsafe fn print_with_fallback(value: Self, os: *mut basic_ostream) { print_with_fallback_stack_slot(value, os) }
}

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

/// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison {
    pub _empty: u8,
}

impl FormatForComparison {
    #[inline]
    pub unsafe fn format<ToPrint: Copy, T: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        PointerPrinter: PrintValue<ToPrint, T>,
    {
        print_to_string_ptr::<ToPrint, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_2<ToPrint: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint) {
        print_to_string_2::<ToPrint>(ret, value);
    }

    #[inline]
    pub unsafe fn format_bool(ret: *mut basic_string<i8>, value: *const bool) { print_to_string_bool(ret, value); }

    #[inline]
    pub unsafe fn format_i8(ret: *mut basic_string<i8>, value: *const i8) { print_to_string_i8(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_str(ret: *mut basic_string<i8>, value: *const *const u8) { print_to_string_str(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_void(ret: *mut basic_string<i8>, value: *const *const rt::c_void) {
        gtest_printers::print_to_string_void(ret, value);
    }

    #[inline]
    pub unsafe fn format_3<ToPrint: Copy, T: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        T: Print<ToPrint>,
    {
        print_to_string_3::<ToPrint, UniversalTersePrinter, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_4<ToPrint: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        *const ToPrint: PrintWithFallback<ToPrint>,
    {
        print_to_string_4::<ToPrint>(ret, value);
    }

    #[inline]
    pub unsafe fn format_5<ToPrint: Copy, T: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        T: Print<*const ToPrint>,
    {
        print_to_string_5::<ToPrint, T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_f64(ret: *mut basic_string<i8>, value: *const f64) { print_to_string_f64(ret, value); }

    #[inline]
    pub unsafe fn format_6<ToPrint: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        basic_ostream: Shl<ToPrint>,
    {
        print_to_string::<ToPrint>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_i8_2(ret: *mut basic_string<i8>, value: *const i8) {
        gtest_printers::print_to_string_i8(ret, value);
    }

    #[inline]
    pub unsafe fn format_mutrtcvoid(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
        print_to_string_mutrtcvoid(ret, value);
    }

    #[inline]
    pub unsafe fn format_optional<T: Copy>(ret: *mut basic_string<i8>, value: *const optional<T>)
    where
        basic_ostream: Shl<T>,
    {
        print_to_string_optional::<T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_7<ToPrint: Copy, T: Copy, U: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        *const ToPrint: PrintTo_2<T, U>,
    {
        print_to_string_6::<ToPrint, T, U>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_string(ret: *mut basic_string<i8>, value: *const basic_string<i8>) {
        print_to_string_string(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_string_view(ret: *mut basic_string<i8>, value: *const basic_string_view<i8, CharTraitsI8>) {
        print_to_string_string_view(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_u8_ptr(ret: *mut basic_string<i8>, value: *const *mut u8) {
        print_to_string_u8_ptr(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_u8(ret: *mut basic_string<i8>, value: *const u8) { print_to_string_u8(ret, value); }

    #[inline]
    pub unsafe fn format_8<ToPrint: Copy, T: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint)
    where
        *mut basic_ostream: PrintArrayType<*const ToPrint, T>,
    {
        print_to_string_7::<ToPrint, T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_stack_slot(ret: *mut basic_string<i8>, value: *const StackSlot) {
        print_to_string_stack_slot(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_object(ret: *mut basic_string<i8>, value: *const TaggedObject) {
        print_to_string_object(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_smi(ret: *mut basic_string<i8>, value: *const TaggedSmi) { print_to_string_smi(ret, value); }

    #[inline]
    pub unsafe fn format_9(ret: *mut basic_string<i8>, value: *const u32) { print_to_string_8(ret, value); }

    #[inline]
    pub unsafe fn format_fn<T: Copy>(ret: *mut basic_string<i8>, value: *const Option<T>)
    where
        FunctionPointerPrinter: PrintValue_2<T>,
    {
        print_to_string_fn::<T>(ret, value);
    }

    #[inline]
    pub unsafe fn format_void_2(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
        print_to_string_void(ret, value);
    }

    #[inline]
    pub unsafe fn format_f32(ret: *mut basic_string<i8>, value: *const f32) { print_to_string_f32(ret, value); }

    #[inline]
    pub unsafe fn format_f64_optional(ret: *mut basic_string<i8>, value: *const optional<f64>) {
        print_to_string_f64_optional(ret, value);
    }
}

pub trait Format<T, U>: Sized {
    unsafe fn format(ret: *mut basic_string<i8>, value: T);
}

impl<ToPrint: Copy, T: Copy> Format<*const ToPrint, T> for FormatForComparison
where
    PointerPrinter: PrintValue<ToPrint, T>,
{
    #[inline(always)]
    unsafe fn format(ret: *mut basic_string<i8>, value: *const ToPrint) {
        FormatForComparison::format::<ToPrint, T>(ret, value)
    }
}

/// Array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonArray<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(ToPrint, OtherOperand)>,
}

pub type FormatForComparisonI8ArrayString = FormatForComparisonArray<[i8; 105], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_2 = FormatForComparisonArray<[i8; 10], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_3 = FormatForComparisonArray<[i8; 11], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_4 = FormatForComparisonArray<[i8; 126], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_5 = FormatForComparisonArray<[i8; 12], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_6 = FormatForComparisonArray<[i8; 13], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_7 = FormatForComparisonArray<[i8; 14], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_8 = FormatForComparisonArray<[i8; 15], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_9 = FormatForComparisonArray<[i8; 161], basic_string<i8>>;

pub type FormatForComparisonI8ArrayStringView = FormatForComparisonArray<[i8; 16], basic_string_view<i8, CharTraitsI8>>;

pub type FormatForComparisonI8ArrayString_10 = FormatForComparisonArray<[i8; 172], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_11 = FormatForComparisonArray<[i8; 17], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_12 = FormatForComparisonArray<[i8; 18], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_13 = FormatForComparisonArray<[i8; 19], basic_string<i8>>;

pub type FormatForComparisonI8ArrayStr = FormatForComparisonArray<[i8; 1], *const i8>;

pub type FormatForComparisonI8ArrayString_14 = FormatForComparisonArray<[i8; 1], basic_string<i8>>;

pub type FormatForComparisonI8ArrayStringView_2 =
    FormatForComparisonArray<[i8; 1], basic_string_view<i8, CharTraitsI8>>;

pub type FormatForComparisonI8ArrayString_15 = FormatForComparisonArray<[i8; 20], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_16 = FormatForComparisonArray<[i8; 21], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_17 = FormatForComparisonArray<[i8; 22], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_18 = FormatForComparisonArray<[i8; 23], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_19 = FormatForComparisonArray<[i8; 24], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_20 = FormatForComparisonArray<[i8; 25], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_21 = FormatForComparisonArray<[i8; 26], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_22 = FormatForComparisonArray<[i8; 27], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_23 = FormatForComparisonArray<[i8; 28], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_24 = FormatForComparisonArray<[i8; 29], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_25 = FormatForComparisonArray<[i8; 2], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_26 = FormatForComparisonArray<[i8; 31], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_27 = FormatForComparisonArray<[i8; 32], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_28 = FormatForComparisonArray<[i8; 33], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_29 = FormatForComparisonArray<[i8; 35], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_30 = FormatForComparisonArray<[i8; 36], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_31 = FormatForComparisonArray<[i8; 37], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_32 = FormatForComparisonArray<[i8; 3], basic_string<i8>>;

pub type FormatForComparisonI8ArrayStringView_3 =
    FormatForComparisonArray<[i8; 3], basic_string_view<i8, CharTraitsI8>>;

pub type FormatForComparisonI8ArrayString_33 = FormatForComparisonArray<[i8; 40], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_34 = FormatForComparisonArray<[i8; 41], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_35 = FormatForComparisonArray<[i8; 42], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_36 = FormatForComparisonArray<[i8; 43], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_37 = FormatForComparisonArray<[i8; 44], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_38 = FormatForComparisonArray<[i8; 45], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_39 = FormatForComparisonArray<[i8; 46], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_40 = FormatForComparisonArray<[i8; 48], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_41 = FormatForComparisonArray<[i8; 4], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_42 = FormatForComparisonArray<[i8; 50], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_43 = FormatForComparisonArray<[i8; 52], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_44 = FormatForComparisonArray<[i8; 54], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_45 = FormatForComparisonArray<[i8; 56], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_46 = FormatForComparisonArray<[i8; 57], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_47 = FormatForComparisonArray<[i8; 5], basic_string<i8>>;

pub type FormatForComparisonI8ArrayStringView_4 =
    FormatForComparisonArray<[i8; 5], basic_string_view<i8, CharTraitsI8>>;

pub type FormatForComparisonI8ArrayString_48 = FormatForComparisonArray<[i8; 69], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_49 = FormatForComparisonArray<[i8; 6], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_50 = FormatForComparisonArray<[i8; 70], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_51 = FormatForComparisonArray<[i8; 77], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_52 = FormatForComparisonArray<[i8; 7], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_53 = FormatForComparisonArray<[i8; 89], basic_string<i8>>;

pub type FormatForComparisonI8ArrayString_54 = FormatForComparisonArray<[i8; 8], basic_string<i8>>;

pub type FormatForComparisonI8ArrayStringView_5 =
    FormatForComparisonArray<[i8; 8], basic_string_view<i8, CharTraitsI8>>;

pub type FormatForComparisonI8ArrayString_55 = FormatForComparisonArray<[i8; 9], basic_string<i8>>;

pub type FormatForComparisonI32 = FormatForComparisonArray<[i32; 3], *const i32>;

pub type FormatForComparisonI32_2 = FormatForComparisonArray<[i32; 3], *mut i32>;

pub type FormatForComparisonU8U8 = FormatForComparisonArray<[u8; 17], *mut u8>;

pub type FormatForComparisonU8Str = FormatForComparisonArray<[u8; 1], *const u8>;

pub type FormatForComparisonU8Str_2 = FormatForComparisonArray<[u8; 2], *const u8>;

pub type FormatForComparisonU8Str_3 = FormatForComparisonArray<[u8; 3], *const u8>;

pub type FormatForComparisonU8Str_4 = FormatForComparisonArray<[u8; 4], *const u8>;

pub type FormatForComparisonU8Str_5 = FormatForComparisonArray<[u8; 5], *const u8>;

pub type FormatForComparisonU8Str_6 = FormatForComparisonArray<[u8; 6], *const u8>;

impl<const N: usize, OtherOperand: Copy> FormatForComparisonArray<[i8; N], OtherOperand> {
    #[inline]
    pub unsafe fn format<T: Copy>(ret: *mut basic_string<i8>, value: *const i8)
    where
        T: Format<*const i8, ()>,
    {
        <T as Format<*const i8, ()>>::format(ret, value);
    }
}

impl<OtherOperand: Copy> FormatForComparisonArray<[i32; 3], OtherOperand> {
    #[inline]
    pub unsafe fn format_i32(ret: *mut basic_string<i8>, value: *const i32) {
        FormatForComparison::format::<*const i32, i32>(ret, &raw const value);
    }
}

impl<const N: usize, OtherOperand: Copy> FormatForComparisonArray<[u8; N], OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_str(ret: *mut basic_string<i8>, value: *const u8) {
        FormatForComparison::format_str(ret, &raw const value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonI8Ptr<OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<OtherOperand>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> Format<*mut i8, ()> for FormatForComparisonI8Ptr<*mut T> {
    #[inline(always)]
    unsafe fn format(ret: *mut basic_string<i8>, value: *mut i8) {
        FormatForComparisonI8Ptr::<*mut T>::format(ret, value)
    }
}

impl<T: Copy> FormatForComparisonI8Ptr<*mut T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut basic_string<i8>, value: *mut i8) {
        gtest_printers::print_to_string_void(ret, &(value as *const rt::c_void));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonStr<OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<OtherOperand>,
}

pub type FormatForComparisonStrStringView = FormatForComparisonStr<basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "unittests")]
impl<OtherOperand: Copy> Format<*const i8, ()> for FormatForComparisonStr<OtherOperand> {
    #[inline(always)]
    unsafe fn format(ret: *mut basic_string<i8>, value: *const i8) {
        FormatForComparisonStr::<OtherOperand>::format(ret, value)
    }
}

impl<OtherOperand: Copy> FormatForComparisonStr<OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut basic_string<i8>, value: *const i8) {
        gtest_printers::print_to_string_void(ret, &(value as *const rt::c_void));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonI8PtrString {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl Format<*mut i8, ()> for FormatForComparisonI8PtrString {
    #[inline(always)]
    unsafe fn format(ret: *mut basic_string<i8>, value: *mut i8) { FormatForComparisonI8PtrString::format(ret, value) }
}

impl FormatForComparisonI8PtrString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format(ret: *mut basic_string<i8>, value: *mut i8) { print_to_string_i8_ptr(ret, &raw const value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparisonStrString {
    pub _empty: u8,
}

impl Format<*const i8, ()> for FormatForComparisonStrString {
    #[inline(always)]
    unsafe fn format(ret: *mut basic_string<i8>, value: *const i8) { FormatForComparisonStrString::format(ret, value) }
}

impl FormatForComparisonStrString {
    #[inline]
    pub unsafe fn format(ret: *mut basic_string<i8>, value: *const i8) {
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
    ret: *mut basic_string<i8>,
    value: T,
    p2: U,
) where
    V: Format<T, W>,
{
    <V as Format<T, W>>::format(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_2<T1: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) {
    FormatForComparison::format_2::<T1>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_bool<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const bool,
    p2: *const T2,
) {
    FormatForComparison::format_bool(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_i8<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i8,
    p2: *const T2,
) {
    FormatForComparison::format_i8(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_i8_array<const N: usize, T2: Copy, T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const [i8; N],
    p2: *const T2,
) where
    T: Format<*const i8, ()>,
{
    FormatForComparisonArray::<[i8; N], T2>::format::<T>(ret, value as *const i8);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_str<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *const u8,
    p2: *const T2,
) {
    FormatForComparison::format_str(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_void<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *const rt::c_void,
    p2: *const T2,
) {
    FormatForComparison::format_void(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_3<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) where
    T: Print<T1>,
{
    FormatForComparison::format_3::<T1, T>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_4<T1: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) where
    *const T1: PrintWithFallback<T1>,
{
    FormatForComparison::format_4::<T1>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_5<T1: Copy, T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: T,
) where
    U: Print<*const T1>,
{
    FormatForComparison::format_5::<T1, U>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_f64<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const f64,
    p2: *const T2,
) {
    FormatForComparison::format_f64(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_f32(ret: *mut basic_string<i8>, value: *const f32, p2: *const f32) {
    FormatForComparison::format_f32(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_6<T1: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) where
    basic_ostream: Shl<T1>,
{
    FormatForComparison::format_6::<T1>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_i32<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const [i32; 3],
    p2: *const T2,
) {
    FormatForComparisonArray::<[i32; 3], T2>::format_i32(ret, value as *const i32);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_i8_2<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i8,
    p2: *const T2,
) {
    FormatForComparison::format_i8_2(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_mutrtcvoid<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut rt::c_void,
    p2: *const T2,
) {
    FormatForComparison::format_mutrtcvoid(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_f64_optional(
    ret: *mut basic_string<i8>,
    value: *const optional<f64>,
    p2: nullopt_t,
) {
    FormatForComparison::format_f64_optional(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_optional<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const optional<T>,
    p2: U,
) where
    basic_ostream: Shl<T>,
{
    FormatForComparison::format_optional::<T>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_7<T1: Copy, T2: Copy, T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) where
    *const T1: PrintTo_2<T, U>,
{
    FormatForComparison::format_7::<T1, T, U>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_string<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const basic_string<i8>,
    p2: *const T2,
) {
    FormatForComparison::format_string(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_string_view<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const basic_string_view<i8, CharTraitsI8>,
    p2: *const T2,
) {
    FormatForComparison::format_string_view(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8_ptr<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut u8,
    p2: *const T2,
) {
    FormatForComparison::format_u8_ptr(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u8,
    p2: *const T2,
) {
    FormatForComparison::format_u8(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_u8_array<const N: usize, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const [u8; N],
    p2: *const T2,
) {
    FormatForComparisonArray::<[u8; N], T2>::format_str(ret, value as *const u8);
}

pub unsafe fn format_for_comparison_failure_message_8<T1: Copy, T2: Copy, T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) where
    *mut basic_ostream: PrintArrayType<*const T1, T>,
{
    FormatForComparison::format_8::<T1, T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_stack_slot<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const StackSlot,
    p2: *const T2,
) {
    FormatForComparison::format_stack_slot(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_object<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const TaggedObject,
    p2: *const T2,
) {
    FormatForComparison::format_object(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn format_for_comparison_failure_message_smi<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const TaggedSmi,
    p2: *const T2,
) {
    FormatForComparison::format_smi(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_9<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u32,
    p2: *const T2,
) {
    FormatForComparison::format_9(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_fn<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Option<T>,
    p2: U,
) where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    FormatForComparison::format_fn::<T>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_void_2<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut rt::c_void,
    p2: *const T2,
) {
    FormatForComparison::format_void_2(ret, value);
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
pub unsafe fn print_to_ptr<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    PointerPrinter: PrintValue<T, U>,
{
    print_with_fallback_ptr::<T, U>(value, os);
}

pub unsafe fn print_to_2<T: Copy>(value: *const T, os: *mut basic_ostream) { print_with_fallback::<T>(value, os); }

pub trait PrintTo: Sized {
    unsafe fn print_to(value: Self, os: *mut basic_ostream);
}

pub unsafe fn print_to_3<T: Copy, T_2: Copy>(value: T, os: *mut basic_ostream)
where
    T: PrintWithFallback<T_2>,
{
    <T as PrintWithFallback<T_2>>::print_with_fallback(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_4<T: Copy>(value: *const T, os: *mut basic_ostream)
where
    T: ToDerivedGCedPtr,
{
    print_with_fallback_2::<T>(value, os);
}

pub unsafe fn print_to_5<T: Copy, U: Copy>(value: *const T, os: *mut basic_ostream)
where
    T: ToGCedPtr<U>,
{
    print_with_fallback_3::<T, U>(value, os);
}

pub unsafe fn print_to_6<T: Copy>(value: T, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    print_with_fallback_4::<T>(value, os);
}

pub unsafe fn print_to<T: Copy, U: Copy, T_2: Copy>(value: T, os: *mut basic_ostream)
where
    U: PrintValue_3<T, T_2>,
{
    print_with_fallback_5::<T, U, T_2>(value, os);
}

pub unsafe fn print_to_7<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintGcEpoch<T, U, V>,
{
    print_with_fallback_6::<T, U, V>(value, os);
}

pub unsafe fn print_to_set<T: Copy, U: Copy>(
    value: *const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>,
    os: *mut basic_ostream,
) where
    set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>: Begin<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>
        + End<*const set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>, __tree_const_iterator<T, *mut U>>,
    U: GetValue<T>,
    basic_ostream: Shl<T>,
{
    print_with_fallback_set::<T, U>(value, os);
}

pub unsafe fn print_to_vector<T: Copy>(value: *const vector<T, allocator<T>>, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    print_with_fallback_vector::<T>(value, os);
}

pub unsafe fn print_to_flags<T: Copy>(value: Flags<T, u32, u32>, os: *mut basic_ostream) {
    print_with_fallback_flags::<T>(value, os);
}

pub unsafe fn print_to_8<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintArrayType<T, U>,
{
    print_with_fallback_7::<T, U>(value, os);
}

pub unsafe fn print_to_t_node<T: Copy>(value: TNode<T>, os: *mut basic_ostream) {
    print_with_fallback_t_node::<T>(value, os);
}

pub unsafe fn print_to_tagged<T: Copy>(value: Tagged<T>, os: *mut basic_ostream) {
    print_with_fallback_tagged::<T>(value, os);
}

pub unsafe fn print_to_read_only_tagged<T: Copy>(
    value: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    os: *mut basic_ostream,
) {
    print_with_fallback_read_only_tagged::<T>(value, os);
}

pub unsafe fn print_to_9<T: Copy, U: Copy>(value: *const T, os: *mut basic_ostream)
where
    T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
{
    print_with_fallback_8::<T, U>(value, os);
}

pub unsafe fn print_to_10<T: Copy>(value: *const T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintOpcode<T>,
{
    print_with_fallback_9::<T>(value, os);
}

pub unsafe fn print_to_11<T: Copy>(value: *const T, os: *mut basic_ostream) { print_with_fallback_10::<T>(value, os); }

pub unsafe fn print_to_12(value: u32, os: *mut basic_ostream) { print_with_fallback_11(value, os); }

pub unsafe fn print_to_fn<T: Copy>(value: Option<T>, os: *mut basic_ostream)
where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    print_with_fallback_fn::<T>(value, os);
}

pub unsafe fn print_to_void(value: *mut rt::c_void, os: *mut basic_ostream) { print_with_fallback_void(value, os); }

pub unsafe fn print_to_13<T: Copy>(value: *const T, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    print_with_fallback_12::<T>(value, os);
}

#[cfg(feature = "unittests")]
impl PrintTo for DetailLevel {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_detail_level(value, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicCrossThreadPersistent<DerivedGCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to_4::<BasicCrossThreadPersistent<DerivedGCed, T>>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicPersistent<DerivedGCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_4::<BasicPersistent<DerivedGCed, T>>(value, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicCrossThreadPersistent<GCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to_5::<BasicCrossThreadPersistent<GCed, T>, GCed>(value, os)
    }
}

impl<T: Copy, U: Copy, V: Copy> PrintTo for *const BasicMember<T, U, V> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_5::<BasicMember<T, U, V>, T>(value, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PrintTo for *const BasicPersistent<GCed, T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_5::<BasicPersistent<GCed, T>, GCed>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BasicMemberCompactableGCed {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_compactable_g_ced(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_large_sampled_object(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BasicPersistent<SubClass, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_sub_class(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BasicPersistent<SuperClass, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_super_class(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const array<i8, 4> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i8_array(value, os) }
}

#[cfg(feature = "unittests")]
impl<const N: usize> PrintTo for *const array<u8, N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const array<u8, N>, ContainerPrinter, array<u8, N>>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const VectorWasmType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const VectorWasmType, ContainerPrinter, VectorWasmType>(value, os)
    }
}

impl PrintTo for AddressRegion {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<AddressRegion, StreamPrinter, AddressRegion>(value, os)
    }
}

impl PrintTo for StrongAlias<SharedFlagTag, bool> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<StrongAlias<SharedFlagTag, bool>, StreamPrinter, StrongAlias<SharedFlagTag, bool>>(value, os)
    }
}

impl PrintTo for *const Time {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to::<*const Time, StreamPrinter, Time>(value, os) }
}

impl PrintTo for AllocationSpace {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<AllocationSpace, StreamPrinter, AllocationSpace>(value, os)
    }
}

impl PrintTo for AtomicMemoryOrder {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<AtomicMemoryOrder, StreamPrinter, AtomicMemoryOrder>(value, os)
    }
}

impl PrintTo for BranchHint {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<BranchHint, StreamPrinter, BranchHint>(value, os)
    }
}

impl PrintTo for ElementsKind {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<ElementsKind, StreamPrinter, ElementsKind>(value, os)
    }
}

impl PrintTo for ExtendedMapKind {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<ExtendedMapKind, StreamPrinter, ExtendedMapKind>(value, os)
    }
}

impl PrintTo for ExternalReference {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<ExternalReference, StreamPrinter, ExternalReference>(value, os)
    }
}

impl PrintTo for FunctionSyntaxKind {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<FunctionSyntaxKind, StreamPrinter, FunctionSyntaxKind>(value, os)
    }
}

impl PrintTo for InstanceType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<InstanceType, StreamPrinter, InstanceType>(value, os)
    }
}

impl PrintTo for LanguageMode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<LanguageMode, StreamPrinter, LanguageMode>(value, os)
    }
}

impl PrintTo for MachineRepresentation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<MachineRepresentation, StreamPrinter, MachineRepresentation>(value, os)
    }
}

impl PrintTo for MachineType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<MachineType, StreamPrinter, MachineType>(value, os)
    }
}

impl PrintTo for FunctionId {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<FunctionId, StreamPrinter, FunctionId>(value, os)
    }
}

impl PrintTo for ScopeType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<ScopeType, StreamPrinter, ScopeType>(value, os)
    }
}

impl PrintTo for VariableAllocationInfo {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<VariableAllocationInfo, StreamPrinter, VariableAllocationInfo>(value, os)
    }
}

impl PrintTo for *const AddressingMode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const AddressingMode, StreamPrinter, AddressingMode>(value, os)
    }
}

impl PrintTo for *const ArchOpcode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const ArchOpcode, StreamPrinter, ArchOpcode>(value, os)
    }
}

impl PrintTo for *const ElementAccess {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const ElementAccess, StreamPrinter, ElementAccess>(value, os)
    }
}

impl PrintTo for *const FieldAccess {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const FieldAccess, StreamPrinter, FieldAccess>(value, os)
    }
}

impl PrintTo for *const FlagsCondition {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const FlagsCondition, StreamPrinter, FlagsCondition>(value, os)
    }
}

impl PrintTo for *const FlagsMode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const FlagsMode, StreamPrinter, FlagsMode>(value, os)
    }
}

impl PrintTo for *const FrameStateInfo {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const FrameStateInfo, StreamPrinter, FrameStateInfo>(value, os)
    }
}

impl PrintTo for *const IfValueParameters {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const IfValueParameters, StreamPrinter, IfValueParameters>(value, os)
    }
}

impl PrintTo for IrOpcodeValue {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<IrOpcodeValue, StreamPrinter, IrOpcodeValue>(value, os)
    }
}

impl PrintTo for NumberOperationHint {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<NumberOperationHint, StreamPrinter, NumberOperationHint>(value, os)
    }
}

impl PrintTo for StoreRepresentation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<StoreRepresentation, StreamPrinter, StoreRepresentation>(value, os)
    }
}

impl PrintTo for *const WasmTypeCheckConfig {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const WasmTypeCheckConfig, StreamPrinter, WasmTypeCheckConfig>(value, os)
    }
}

impl PrintTo for WriteBarrierKind {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<WriteBarrierKind, StreamPrinter, WriteBarrierKind>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const SharedOperator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const SharedOperator, StreamPrinter, SharedOperator>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const js_operator_unittest::SharedOperator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const js_operator_unittest::SharedOperator, StreamPrinter, js_operator_unittest::SharedOperator>(
            value, os,
        )
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const PureOperator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const PureOperator, StreamPrinter, PureOperator>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for BinaryOperation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<BinaryOperation, StreamPrinter, BinaryOperation>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for LoadWithToInt64Extension {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<LoadWithToInt64Extension, StreamPrinter, LoadWithToInt64Extension>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for MemoryAccess {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<MemoryAccess, StreamPrinter, MemoryAccess>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const AddOrSub128 {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const AddOrSub128, StreamPrinter, AddOrSub128>(value, os)
    }
}

impl PrintTo for BlockIndex {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<BlockIndex, StreamPrinter, BlockIndex>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BoundedLoop {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const BoundedLoop, StreamPrinter, BoundedLoop>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BoundedPartialLoop {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const BoundedPartialLoop, StreamPrinter, BoundedPartialLoop>(value, os)
    }
}

impl PrintTo for ComparisonOpKind {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<ComparisonOpKind, StreamPrinter, ComparisonOpKind>(value, os)
    }
}

impl PrintTo for MemoryRepresentation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<MemoryRepresentation, StreamPrinter, MemoryRepresentation>(value, os)
    }
}

impl PrintTo for OpIndex {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to::<OpIndex, StreamPrinter, OpIndex>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const OverflowBinopOp {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const OverflowBinopOp, StreamPrinter, OverflowBinopOp>(value, os)
    }
}

impl PrintTo for *const Type {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to::<*const Type, StreamPrinter, Type>(value, os) }
}

impl PrintTo for *const Bytecode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const Bytecode, StreamPrinter, Bytecode>(value, os)
    }
}

impl PrintTo for *const OperandScale {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<*const OperandScale, StreamPrinter, OperandScale>(value, os)
    }
}

impl PrintTo for AddressType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<AddressType, StreamPrinter, AddressType>(value, os)
    }
}

impl PrintTo for LiftoffRegList {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<LiftoffRegList, StreamPrinter, LiftoffRegList>(value, os)
    }
}

impl PrintTo for ValueType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to::<ValueType, StreamPrinter, ValueType>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const AtomicUsize {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_usize_atomic(value, os) }
}

impl PrintTo for *const path {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_7::<path, i8, CharTraitsI8>(value, os) }
}

impl<T: Copy> PrintTo for *const StrongAlias<T, u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_7::<StrongAlias<T, u32>, T, u32>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const MapI32I32PairAllocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i32_map(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const MapI32UseCounterFeature {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_use_counter_feature_map(value, os) }
}

impl PrintTo for *const SetI32Allocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_set::<i32, __tree_node_2<i32>>(value, os) }
}

impl PrintTo for *const SetUsizeAllocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) {
        print_to_set::<usize, __tree_node<usize, usize>>(value, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const SetVoid {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_void_ptr_set(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const span<i32, *const i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i32_span(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const span<i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i32_span_2(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const UnorderedSetString {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_string_unordered_set(value, os) }
}

impl PrintTo for *const VectorI32Allocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_vector::<i32>(value, os) }
}

impl PrintTo for *const VectorU32Allocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_vector::<u32>(value, os) }
}

impl PrintTo for *const VectorU16Allocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_vector::<u16>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const VectorI32PairAllocatorI32 {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i32_pair_vector(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const VectorStringAllocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_string_vector(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const VectorSnapshotScopeId {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_snapshot_scope_id(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const VectorObjectTaggedAllocator {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_object(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for UseCounterFeature {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_use_counter_feature(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for PromiseState {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_promise_state(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for SourceLocation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_source_location(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for Flag1 {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_flag1(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for TestFlag {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_test_flag(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for Option_ {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_option(value, os) }
}

impl<T: Copy> PrintTo for Flags<T, u32, u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_flags::<T>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for Flags<OperatorProperty, u8> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_operator_property_flags(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const ConstVector<i8> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i8_vector(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const ConstVector<i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i32_vector(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const ConstVector<u8> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { gtest_printers::print_to_u8(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const Vector<i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_i32_vector_2(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for FlagValue<u32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_u32_flag_value(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for HeapEntryType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_heap_entry_type(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for HeapGraphEdgeType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_heap_graph_edge_type(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for MemoryReducerId {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_memory_reducer_id(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for ParseRestriction {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_parse_restriction(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for RoundingMode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_rounding_mode(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for ScopeInfoFlags {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_scope_info_flags(value, os) }
}

impl<T: Copy> PrintTo for TNode<T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_t_node::<T>(value, os) }
}

impl<T: Copy> PrintTo for Tagged<T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_tagged::<T>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for TaggedHeapObject {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_heap_object(value, os) }
}

impl<T: Copy> PrintTo for TaggedReadOnly<ReadOnly<T>, Tagged<T>> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_read_only_tagged::<T>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for TaggedNumber {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_number(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for VariableLocation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_variable_location(value, os) }
}

impl<T: Copy> PrintTo for *const ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_9::<ZoneVector<*mut T>, T>(value, os) }
}

impl PrintTo for *const BasicBlock {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_9::<BasicBlock, Node>(value, os) }
}

impl PrintTo for *const DeoptimizeParameters {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_10::<DeoptimizeParameters>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const SourcePosition {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_10::<SourcePosition>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for DisplacementMode {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_displacement_mode(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for InstructionOperandKind {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_instruction_operand_kind(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const NodeInputs {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_node_inputs(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const NodeUses {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_node_uses(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for OperatorProperty {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_operator_property(value, os) }
}

impl<const N: usize> PrintTo for *const FloatType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_11::<FloatType<N>>(value, os) }
}

impl<const N: usize> PrintTo for *const WordType<N> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_11::<WordType<N>>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for RegisterRepresentation {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_register_representation(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BitMask<u32, 16> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_u32_bit_mask(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for *const BitMaskUsize {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_usize_bit_mask(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for CanonicalTypeIndex {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_canonical_type_index(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for CompileType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_compile_type(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for IndependentHeapType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_independent_heap_type(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for IndependentValueType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_independent_value_type(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for TrapHandlerStyle {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_trap_handler_style(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo for WasmDebugSymbolsType {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_wasm_debug_symbols_type(value, os) }
}

impl PrintTo for *const u32 {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_13::<u32>(value, os) }
}

impl PrintTo for *const usize {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_13::<usize>(value, os) }
}

#[inline]
pub unsafe fn print_to_i8(c: i8, os: *mut basic_ostream) {
    // When printing a plain char, we always treat it as unsigned.  This
    // way, the output won't be affected by whether the compiler thinks
    // char is signed or not.
    crate::third_party::googletest::src::googletest::src::gtest_printers::print_to(c as u8, os);
}

/// Overloads for other simple built-in types.
#[inline]
pub unsafe fn print_to_bool(x: bool, os: *mut basic_ostream) {
    print_str(os, if x { c"true".as_ptr() } else { c"false".as_ptr() });
}

/// The default resolution used to print floating-point values uses only
/// 6 digits, which can be confusing if a test compares two values whose
/// difference lies in the 7th digit.  So we'd like to print out numbers
/// in full precision.
/// However if the value is something simple like 1.1, full will print a
/// long string like 1.100000001 due to floating-point numbers not using
/// a base of 10.  This routiune returns an appropriate resolution for a
/// given floating-point number, that is, 6 if it will be accurate, or a
/// max_digits10 value (full precision) if it won't,  for values between
/// 0.0001 and one million.
/// It does this by computing what those digits would be (by multiplying
/// by an appropriate power of 10), then dividing by that power again to
/// see if gets the original value back.
/// A similar algorithm applies for values larger than one million; note
/// that for those values, we must divide to get a six-digit number, and
/// then multiply to possibly get the original value again.
pub unsafe fn appropriate_resolution_f64(mut val: f64) -> i32 {
    let full: i32 = 17;
    if val < 0.0 {
        val = -val;
    }
    if val < 1e06 {
        let mut mulfor6: f64 = 1e10;
        // Without these static casts, the template instantiation for float would
        // fail to compile when -Wdouble-promotion is enabled, as the arithmetic and
        // comparison logic would promote floats to doubles.
        if val >= 100000.0 {
            // 100,000 to 999,999
            mulfor6 = 1.0;
        } else if val >= 10000.0 {
            mulfor6 = 1e1;
        } else if val >= 1000.0 {
            mulfor6 = 1e2;
        } else if val >= 100.0 {
            mulfor6 = 1e3;
        } else if val >= 10.0 {
            mulfor6 = 1e4;
        } else if val >= 1.0 {
            mulfor6 = 1e5;
        } else if val >= 0.1 {
            mulfor6 = 1e6;
        } else if val >= 0.01 {
            mulfor6 = 1e7;
        } else if val >= 0.001 {
            mulfor6 = 1e8;
        } else if val >= 0.0001 {
            mulfor6 = 1e9;
        }
        if rt::f64_to_i32(val * mulfor6 + 0.5) as f64 / mulfor6 == val {
            return 6;
        }
    } else if val < 1e10 {
        let mut divfor6: f64 = 1.0;
        if val >= 1e9 {
            // 1,000,000,000 to 9,999,999,999
            divfor6 = 1e04;
        } else if val >= 1e8 {
            // 100,000,000 to 999,999,999
            divfor6 = 1e03;
        } else if val >= 1e7 {
            // 10,000,000 to 99,999,999
            divfor6 = 1e02;
        } else if val >= 1e6 {
            // 1,000,000 to 9,999,999
            divfor6 = 1e01;
        }
        if rt::f64_to_i32(val / divfor6 + 0.5) as f64 * divfor6 == val {
            return 6;
        }
    }
    full
}

pub unsafe fn appropriate_resolution_f32(mut val: f32) -> i32 {
    let full: i32 = 9;
    if val < 0.0 {
        val = -val;
    }
    if val < 1e06 {
        let mut mulfor6 = 1e10f64 as f32;
        // Without these static casts, the template instantiation for float would
        // fail to compile when -Wdouble-promotion is enabled, as the arithmetic and
        // comparison logic would promote floats to doubles.
        if val >= 100000.0f64 as f32 {
            // 100,000 to 999,999
            mulfor6 = 1.0f64 as f32;
        } else if val >= 10000.0f64 as f32 {
            mulfor6 = 1e1f64 as f32;
        } else if val >= 1000.0f64 as f32 {
            mulfor6 = 1e2f64 as f32;
        } else if val >= 100.0f64 as f32 {
            mulfor6 = 1e3f64 as f32;
        } else if val >= 10.0f64 as f32 {
            mulfor6 = 1e4f64 as f32;
        } else if val >= 1.0f64 as f32 {
            mulfor6 = 1e5f64 as f32;
        } else if val >= 0.1f64 as f32 {
            mulfor6 = 1e6f64 as f32;
        } else if val >= 0.01f64 as f32 {
            mulfor6 = 1e7f64 as f32;
        } else if val >= 0.001f64 as f32 {
            mulfor6 = 1e8f64 as f32;
        } else if val >= 0.0001f64 as f32 {
            mulfor6 = 1e9f64 as f32;
        }
        if rt::f32_to_i32(val * mulfor6 + 0.5f64 as f32) as f32 / mulfor6 == val {
            return 6;
        }
    } else if val < 1e10f64 as f32 {
        let mut divfor6 = 1.0f64 as f32;
        if val >= 1e9f64 as f32 {
            // 1,000,000,000 to 9,999,999,999
            divfor6 = 1e04;
        } else if val >= 1e8f64 as f32 {
            // 100,000,000 to 999,999,999
            divfor6 = 1e03;
        } else if val >= 1e7f64 as f32 {
            // 10,000,000 to 99,999,999
            divfor6 = 1e02;
        } else if val >= 1e6f64 as f32 {
            // 1,000,000 to 9,999,999
            divfor6 = 1e01;
        }
        if rt::f32_to_i32(val / divfor6 + 0.5f64 as f32) as f32 * divfor6 == val {
            return 6;
        }
    }
    full
}

#[inline]
pub unsafe fn print_to_f32(f: f32, os: *mut basic_ostream) {
    let old_precision = ios_base::precision(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
    ios_base::precision_with_prec(
        rt::virtual_base::<basic_ostream, ios_base>(os, -3),
        appropriate_resolution_f32(f) as isize,
    );
    basic_ostream::shl_f32(os, f);
    ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), old_precision);
}

#[inline]
pub unsafe fn print_to_f64(d: f64, os: *mut basic_ostream) {
    let old_precision = ios_base::precision(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
    ios_base::precision_with_prec(
        rt::virtual_base::<basic_ostream, ios_base>(os, -3),
        appropriate_resolution_f64(d) as isize,
    );
    basic_ostream::shl_f64(os, d);
    ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), old_precision);
}

#[inline]
pub unsafe fn print_to_i8_ptr(s: *mut i8, os: *mut basic_ostream) {
    crate::third_party::googletest::src::googletest::src::gtest_printers::print_to_str(s, os);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_str(s: *const u8, os: *mut basic_ostream) { print_to_void_ptr(s as *const rt::c_void, os); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_to_u8(s: *mut u8, os: *mut basic_ostream) { print_to_void_ptr(s as *const rt::c_void, os); }

#[inline]
pub unsafe fn print_to_string_(s: *const basic_string<i8>, os: *mut basic_ostream) {
    print_string_to(<basic_string<i8>>::to_string_view(s), os);
}

#[inline]
pub unsafe fn print_to_string_view(s: basic_string_view<i8, CharTraitsI8>, os: *mut basic_ostream) {
    print_string_to(s, os);
}

#[inline]
pub unsafe fn print_to_wstring(s: *const BasicStringI32, os: *mut basic_ostream) {
    print_wide_string_to(BasicStringI32::to_wstring_view(s), os);
}

#[inline]
pub unsafe fn print_to_mutrtcvoid(p1: *mut rt::c_void, os: *mut basic_ostream) { print_str(os, c"(nullptr)".as_ptr()); }

pub unsafe fn print_smart_pointer<T: Copy, U: Copy>(ptr: *const unique_ptr<T, U>, os: *mut basic_ostream, p3: i32) {
    if eq_unique_ptr::<T, U>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        print_str(os, c"(nullptr)".as_ptr());
    } else {
        print_str(
            basic_ostream::shl_void(print_str(os, c"(ptr = ".as_ptr()), (*ptr).get() as *const rt::c_void),
            c", value = ".as_ptr(),
        );
        UniversalPrinter::print_2::<T>((*ptr).deref(), os);
        print_str(os, c")".as_ptr());
    }
}

pub unsafe fn print_to_unique_ptr<T: Copy, D: Copy>(ptr: *const unique_ptr<T, D>, os: *mut basic_ostream) {
    print_smart_pointer::<T, D>(ptr, os, 0);
}

pub trait PrintTo_2<T, D>: Sized {
    unsafe fn print_to(ptr: Self, os: *mut basic_ostream);
}

impl<T: Copy, D: Copy> PrintTo_2<T, D> for *const unique_ptr<T, D> {
    #[inline(always)]
    unsafe fn print_to(ptr: Self, os: *mut basic_ostream) { print_to_unique_ptr::<T, D>(ptr, os) }
}

pub unsafe fn print_tuple_to_tuple_1<T: Copy>(
    t: *const tuple<T>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) {
    UniversalPrinter::print_2::<T>(get_t::<T>(t), os);
}

pub trait PrintTupleTo_2: Sized {
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream);
}

pub unsafe fn print_tuple_to_tuple_2<T: Copy, U: Copy>(
    t: *const tuple_2<T, U>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) where
    *const tuple_2<T, U>: PrintTupleTo_2,
{
    <*const tuple_2<T, U> as PrintTupleTo_2>::print_tuple_to(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_2::<U>(get_t_1_tuple_2::<T, U>(t), os);
}

pub unsafe fn print_tuple_to_unique_ptr_tuple_1<T: Copy>(
    t: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) {
    UniversalPrinter::print_5::<unique_ptr<T, default_delete<T>>, T, default_delete<T>>(
        get_t_0_tuple_2::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(t),
        os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn print_tuple_to_unique_ptr_tuple_2<T: Copy>(
    t: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) {
    print_tuple_to_unique_ptr_tuple_1::<T>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinterSourceLocation::print(
        get_t_1_tuple_3::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(t),
        os,
    );
}

pub trait PrintTupleTo<const I: usize>: Sized {
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream);
}

pub unsafe fn print_tuple_to<T: Copy, U: Copy>(
    t: *const tuple_2<*mut T, U>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) {
    UniversalPrinter::print_ptr::<*mut T, T>(*get_t_0_tuple_2::<*mut T, U>(t), os);
}

pub unsafe fn print_tuple_to_ptr_tuple<T: Copy>(
    t: *const tuple<*mut T>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) {
    UniversalPrinter::print_ptr::<*mut T, T>(*get_t::<*mut T>(t), os);
}

pub unsafe fn print_tuple_to_tuple_1_2<T: Copy, U: Copy>(
    t: *const tuple_2<T, U>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) where
    T: PrintTo,
{
    UniversalPrinter::print_3::<T>(*get_t_0_tuple_2::<T, U>(t), os);
}

pub unsafe fn print_tuple_to_tuple_2_2<T: Copy, U: Copy>(
    t: *const tuple_2<T, U>,
    p2: integral_constant<usize>,
    os: *mut basic_ostream,
) where
    T: PrintTo,
    U: PrintTo,
{
    print_tuple_to_tuple_1_2::<T, U>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print_3::<U>(*get_t_1_tuple_2::<T, U>(t), os);
}

#[cfg(feature = "unittests")]
impl PrintTupleTo_2 for *const tuple_2<i32, TestCaseData> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_i32(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTupleTo<1> for *const tuple<usize> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_usize(t, p2, os)
    }
}

impl<T: Copy, U: Copy> PrintTupleTo_2 for *const tuple_2<*mut T, U> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to::<T, U>(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTupleTo<2> for *const tuple_2<*mut Isolate, u32> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_isolate(t, p2, os)
    }
}

impl<T: Copy> PrintTupleTo<1> for *const tuple<*mut T> {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_ptr_tuple::<T>(t, p2, os)
    }
}

impl<T: Copy> PrintTupleTo<2> for *const tuple_2<MachineRepresentation, T>
where
    T: PrintTo,
{
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_tuple_2_2::<MachineRepresentation, T>(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTupleTo<2> for *const TupleSharedFlagStrongAliasValueType {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_tuple_2_2::<ValueType, StrongAlias<SharedFlagTag, bool>>(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTupleTo<3> for *const TupleNodePtrNodeU32 {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_node_3(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTupleTo<4> for *const TupleNodePtrNodeNode_3 {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_node_4(t, p2, os)
    }
}

#[cfg(feature = "unittests")]
impl PrintTupleTo<3> for *const TupleBoolValueType {
    #[inline(always)]
    unsafe fn print_tuple_to(t: Self, p2: integral_constant<usize>, os: *mut basic_ostream) {
        print_tuple_to_value_type_3(t, p2, os)
    }
}

pub unsafe fn print_to_tuple_tuple<Types0: Copy>(t: *const tuple<Types0>, os: *mut basic_ostream) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_tuple_1::<Types0>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple_2<Types0: Copy, Types1: Copy>(t: *const tuple_2<Types0, Types1>, os: *mut basic_ostream)
where
    *const tuple_2<Types0, Types1>: PrintTupleTo_2,
{
    print_str(os, c"(".as_ptr());
    print_tuple_to_tuple_2::<Types0, Types1>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

#[cfg(feature = "unittests")]
pub unsafe fn print_to_tuple_source_location<T: Copy>(
    t: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    os: *mut basic_ostream,
) {
    print_str(os, c"(".as_ptr());
    print_tuple_to_unique_ptr_tuple_2::<T>(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to_tuple<T: Copy, const N: usize>(t: *const T, os: *mut basic_ostream)
where
    *const T: PrintTupleTo<N>,
{
    print_str(os, c"(".as_ptr());
    <*const T as PrintTupleTo<N>>::print_tuple_to(t, rt::zeroed!(integral_constant<usize>), os);
    print_str(os, c")".as_ptr());
}

/// Overload for std::pair.
pub unsafe fn print_to_pair_i32(value: *const pair<i32, i32>, os: *mut basic_ostream) {
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::print::<i32>((*value).first, os);
    print_str(os, c", ".as_ptr());
    UniversalPrinter::print::<i32>((*value).second, os);
    print_i8(os, b')' as i8);
}

pub unsafe fn print_to_pair<T1: Copy>(value: *const pair<T1, i32>, os: *mut basic_ostream)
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

impl PrintTo_2<i32, i32> for *const pair<i32, i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_pair_i32(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo_2<UseCounterFeature, i32> for *const pair<UseCounterFeature, i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_pair::<UseCounterFeature>(value, os) }
}

impl PrintTo_2<VariableAllocationInfo, i32> for *const pair<VariableAllocationInfo, i32> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_pair::<VariableAllocationInfo>(value, os) }
}

#[cfg(feature = "unittests")]
impl PrintTo_2<u32, u8> for *const pair<u32, u8> {
    #[inline(always)]
    unsafe fn print_to(value: Self, os: *mut basic_ostream) { print_to_u32(value, os) }
}

/// Implements printing a non-reference type T by letting the compiler
/// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter {
    pub _empty: u8,
}

impl UniversalPrinter {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_ptr<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
    where
        PointerPrinter: PrintValue<T, U>,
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
    pub unsafe fn print_2<T: Copy>(value: *const T, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_2::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<T: Copy>(value: T, os: *mut basic_ostream)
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
    pub unsafe fn print_4<T: Copy, T_2: Copy>(value: T, os: *mut basic_ostream)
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
        print_to_3::<T, T_2>(value, os);
    }

    #[inline]
    pub unsafe fn print<T: Copy>(value: T, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_6::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut basic_ostream)
    where
        *const T: PrintTo_2<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <*const T as PrintTo_2<U, V>>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<T: Copy>(value: *const tuple<T>, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_tuple::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple_2<T: Copy, U: Copy>(value: *const tuple_2<T, U>, os: *mut basic_ostream)
    where
        *const tuple_2<T, U>: PrintTupleTo_2,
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
    pub unsafe fn print_unique_ptr_tuple<T: Copy>(
        value: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        os: *mut basic_ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple_source_location::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple_3<T: Copy, const N: usize>(value: *const T, os: *mut basic_ostream)
    where
        *const T: PrintTupleTo<N>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple::<T, N>(value, os);
    }

    #[inline]
    pub unsafe fn print_6<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
    where
        *mut basic_ostream: PrintArrayType<T, U>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_8::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_7(value: u32, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_12(value, os);
    }

    #[inline]
    pub unsafe fn print_fn<T: Copy>(value: Option<T>, os: *mut basic_ostream)
    where
        FunctionPointerPrinter: PrintValue_2<T>,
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

    #[inline]
    pub unsafe fn print_bool(value: bool, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_bool(value, os);
    }

    #[inline]
    pub unsafe fn print_i8(value: i8, os: *mut basic_ostream) {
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
    pub unsafe fn print_f64(value: f64, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_f64(value, os);
    }

    #[inline]
    pub unsafe fn print_f32(value: f32, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_f32(value, os);
    }

    #[inline]
    pub unsafe fn print_mutrtcvoid(value: *const *mut rt::c_void, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), os);
    }

    #[inline]
    pub unsafe fn print_string(value: *const basic_string<i8>, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_string_(value, os);
    }

    #[inline]
    pub unsafe fn print_wstring(value: *const BasicStringI32, os: *mut basic_ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_wstring(value, os);
    }

    #[inline]
    pub unsafe fn print_void_2(value: *mut rt::c_void, os: *mut basic_ostream) {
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
}

pub trait Print<T>: Sized {
    unsafe fn print(value: T, os: *mut basic_ostream);
}

impl<T: Copy> Print<T> for UniversalPrinter
where
    T: PrintTo,
{
    #[inline(always)]
    unsafe fn print(value: T, os: *mut basic_ostream) { UniversalPrinter::print_3::<T>(value, os) }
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
    pub unsafe fn print(value: *const optional<T>, os: *mut basic_ostream) {
        if !(*value).to_bool() {
            universal_print_3::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_2::<T>(optional::<T>::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_optional(value: *const optional<T>, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        if !(*value).to_bool() {
            universal_print_3::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print::<T>(*optional::<T>::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }
}

impl UniversalPrinterOptional<optional<f64>> {
    #[inline]
    pub unsafe fn print_f64(value: *const optional<f64>, os: *mut basic_ostream) {
        if !(*value).to_bool() {
            universal_print_3::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_f64(*optional::<f64>::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }
}

impl<T: Copy> Print<*const optional<T>> for UniversalPrinterOptional<optional<T>> {
    #[inline(always)]
    unsafe fn print(value: *const optional<T>, os: *mut basic_ostream) {
        UniversalPrinterOptional::<optional<T>>::print(value, os)
    }
}

#[cfg(feature = "unittests")]
impl Print<*const OptionalStringBasicString> for UniversalPrinterOptional<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn print(value: *const OptionalStringBasicString, os: *mut basic_ostream) {
        UniversalPrinterOptional::<OptionalStringBasicString>::print_string(value, os)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinterNulloptT {
    pub _empty: u8,
}

impl UniversalPrinterNulloptT {
    #[inline]
    pub unsafe fn print(p1: nullopt_t, os: *mut basic_ostream) { print_str(os, c"(nullopt)".as_ptr()); }
}

impl Print<nullopt_t> for UniversalPrinterNulloptT {
    #[inline(always)]
    unsafe fn print(p1: nullopt_t, os: *mut basic_ostream) { UniversalPrinterNulloptT::print(p1, os) }
}

#[cfg(feature = "unittests")]
impl Print<*const [u32; 4]> for UniversalPrinterU32 {
    #[inline(always)]
    unsafe fn print(a: *const [u32; 4], os: *mut basic_ostream) { UniversalPrinterU32::print(a, os) }
}

// Prints a value tersely: for a reference type, the referenced value
// (but not the address) is printed; for a (const) char pointer, the
// NUL-terminated string (but not the pointer) is printed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter {
    pub _empty: u8,
}

impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn print_ptr<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
    where
        PointerPrinter: PrintValue<T, U>,
    {
        universal_print_ptr::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_2<T: Copy>(value: *const T, os: *mut basic_ostream) { universal_print_2::<T>(value, os); }

    #[inline]
    pub unsafe fn print<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
    where
        U: Print<T>,
    {
        universal_print_3::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<T: Copy, T_2: Copy>(value: T, os: *mut basic_ostream)
    where
        T: PrintWithFallback<T_2>,
    {
        universal_print_4::<T, T_2>(value, os);
    }

    #[inline]
    pub unsafe fn print_4<T: Copy>(value: T, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        universal_print::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_optional<T: Copy>(value: *const optional<T>, os: *mut basic_ostream)
    where
        basic_ostream: Shl<T>,
    {
        universal_print_optional::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut basic_ostream)
    where
        *const T: PrintTo_2<U, V>,
    {
        universal_print_5::<T, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<T: Copy, const N: usize>(value: *const T, os: *mut basic_ostream)
    where
        *const T: PrintTupleTo<N>,
    {
        universal_print_tuple_3::<T, N>(value, os);
    }

    #[inline]
    pub unsafe fn print_6<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
    where
        *mut basic_ostream: PrintArrayType<T, U>,
    {
        universal_print_6::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn print_7(value: u32, os: *mut basic_ostream) { universal_print_7(value, os); }

    #[inline]
    pub unsafe fn print_fn<T: Copy>(value: Option<T>, os: *mut basic_ostream)
    where
        FunctionPointerPrinter: PrintValue_2<T>,
    {
        universal_print_fn::<T>(value, os);
    }

    #[inline]
    pub unsafe fn print_bool(value: bool, os: *mut basic_ostream) { universal_print_bool(value, os); }

    #[inline]
    pub unsafe fn print_i8(value: i8, os: *mut basic_ostream) { universal_print_i8(value, os); }

    #[inline]
    pub unsafe fn print_f64(value: f64, os: *mut basic_ostream) { universal_print_f64(value, os); }

    #[inline]
    pub unsafe fn print_f32(value: f32, os: *mut basic_ostream) { universal_print_f32(value, os); }

    #[inline]
    pub unsafe fn print_mutrtcvoid(value: *const *mut rt::c_void, os: *mut basic_ostream) {
        universal_print_mutrtcvoid(value, os);
    }

    #[inline]
    pub unsafe fn print_f64_optional(value: *const optional<f64>, os: *mut basic_ostream) {
        universal_print_f64_optional(value, os);
    }

    #[inline]
    pub unsafe fn print_void_2(value: *mut rt::c_void, os: *mut basic_ostream) { universal_print_void(value, os); }
}

pub trait Print_2<T, U>: Sized {
    unsafe fn print(value: T, os: *mut basic_ostream);
}

impl<T: Copy, U: Copy> Print_2<T, U> for UniversalTersePrinter
where
    U: Print<T>,
{
    #[inline(always)]
    unsafe fn print(value: T, os: *mut basic_ostream) { UniversalTersePrinter::print::<T, U>(value, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinterStr {
    pub _empty: u8,
}

impl UniversalTersePrinterStr {
    #[inline]
    pub unsafe fn print(str_: *const i8, os: *mut basic_ostream) {
        if str_.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), str_, rt::zeroed!(allocator<i8>));
                universal_print_string(t.live(), os);
            }
        }
    }
}

impl Print_2<*const i8, ()> for UniversalTersePrinterStr {
    #[inline(always)]
    unsafe fn print(str_: *const i8, os: *mut basic_ostream) { UniversalTersePrinterStr::print(str_, os) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinterI32 {
    pub _empty: u8,
}

impl UniversalTersePrinterI32 {
    #[inline]
    pub unsafe fn print(str_: *const i32, os: *mut basic_ostream) {
        if str_.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            {
                rt::temp!(t, BasicStringI32);
                BasicStringI32::construct_with_s(t.p(), str_, rt::zeroed!(allocator<i32>));
                universal_print_wstring(t.live(), os);
            }
        }
    }
}

impl Print_2<*const i32, ()> for UniversalTersePrinterI32 {
    #[inline(always)]
    unsafe fn print(str_: *const i32, os: *mut basic_ostream) { UniversalTersePrinterI32::print(str_, os) }
}

pub trait UniversalTersePrint: Sized {
    unsafe fn universal_terse_print(value: Self, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
impl UniversalTersePrint for *const i8 {
    #[inline(always)]
    unsafe fn universal_terse_print(value: Self, os: *mut basic_ostream) { universal_terse_print_str(value, os) }
}

#[cfg(feature = "unittests")]
impl UniversalTersePrint for f64 {
    #[inline(always)]
    unsafe fn universal_terse_print(value: Self, os: *mut basic_ostream) { universal_terse_print_f64(value, os) }
}

#[cfg(feature = "unittests")]
impl UniversalTersePrint for f32 {
    #[inline(always)]
    unsafe fn universal_terse_print(value: Self, os: *mut basic_ostream) { universal_terse_print_f32(value, os) }
}

#[cfg(feature = "unittests")]
impl UniversalTersePrint for i32 {
    #[inline(always)]
    unsafe fn universal_terse_print(value: Self, os: *mut basic_ostream) { universal_terse_print_i32(value, os) }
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
pub unsafe fn universal_print_ptr<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    PointerPrinter: PrintValue<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_ptr::<T, U>(value, os);
}

pub unsafe fn universal_print_2<T: Copy>(value: *const T, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_2::<T>(value, os);
}

pub unsafe fn universal_print_bool(value: bool, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_bool(value, os);
}

pub unsafe fn universal_print_i8(value: i8, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i8(value, os);
}

pub unsafe fn universal_print_3<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    U: Print<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    <U as Print<T>>::print(value, os);
}

pub unsafe fn universal_print_4<T: Copy, T_2: Copy>(value: T, os: *mut basic_ostream)
where
    T: PrintWithFallback<T_2>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_4::<T, T_2>(value, os);
}

pub unsafe fn universal_print_f64(value: f64, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_f64(value, os);
}

pub unsafe fn universal_print_f32(value: f32, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_f32(value, os);
}

pub unsafe fn universal_print<T: Copy>(value: T, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print::<T>(value, os);
}

pub unsafe fn universal_print_mutrtcvoid(value: *const *mut rt::c_void, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_mutrtcvoid(value, os);
}

pub unsafe fn universal_print_f64_optional(value: *const optional<f64>, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinterOptional::<optional<f64>>::print_f64(value, os);
}

pub unsafe fn universal_print_optional<T: Copy>(value: *const optional<T>, os: *mut basic_ostream)
where
    basic_ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinterOptional::<optional<T>>::print_optional(value, os);
}

pub unsafe fn universal_print_5<T: Copy, U: Copy, V: Copy>(value: *const T, os: *mut basic_ostream)
where
    *const T: PrintTo_2<U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_5::<T, U, V>(value, os);
}

pub unsafe fn universal_print_string(value: *const basic_string<i8>, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_string(value, os);
}

pub unsafe fn universal_print_tuple<T: Copy>(value: *const tuple<T>, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_tuple::<T>(value, os);
}

pub unsafe fn universal_print_tuple_2<T: Copy, U: Copy>(value: *const tuple_2<T, U>, os: *mut basic_ostream)
where
    *const tuple_2<T, U>: PrintTupleTo_2,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_tuple_2::<T, U>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn universal_print_unique_ptr_tuple<T: Copy>(
    value: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    os: *mut basic_ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_unique_ptr_tuple::<T>(value, os);
}

pub unsafe fn universal_print_tuple_3<T: Copy, const N: usize>(value: *const T, os: *mut basic_ostream)
where
    *const T: PrintTupleTo<N>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_tuple_3::<T, N>(value, os);
}

pub unsafe fn universal_print_wstring(value: *const BasicStringI32, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_wstring(value, os);
}

pub unsafe fn universal_print_6<T: Copy, U: Copy>(value: T, os: *mut basic_ostream)
where
    *mut basic_ostream: PrintArrayType<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_6::<T, U>(value, os);
}

pub unsafe fn universal_print_7(value: u32, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_7(value, os);
}

pub unsafe fn universal_print_fn<T: Copy>(value: Option<T>, os: *mut basic_ostream)
where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_fn::<T>(value, os);
}

pub unsafe fn universal_print_void(value: *mut rt::c_void, os: *mut basic_ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_void_2(value, os);
}

pub unsafe fn terse_print_prefix_to_strings<T: Copy>(
    t: *const tuple<T>,
    p2: integral_constant<usize>,
    strings: *mut VectorStringAllocator,
) where
    T: UniversalTersePrint,
{
    rt::object!(ss = basic_stringstream::construct());
    <T as UniversalTersePrint>::universal_terse_print(
        *get_t::<T>(t),
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    {
        rt::temp!(t_2, basic_string<i8>);
        basic_stringstream::str(t_2.p(), ss);
        VectorStringAllocator::push_back_move_string_basic_string(strings, t_2.live());
    }
}

/// Prints the fields of a tuple tersely to a string vector, one
/// element for each field.  See the comment before
/// UniversalTersePrint() for how we define "tersely".
pub unsafe fn universal_terse_print_tuple_fields_to_strings<T: Copy>(
    ret: *mut VectorStringAllocator,
    value: *const tuple<T>,
) where
    T: UniversalTersePrint,
{
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    terse_print_prefix_to_strings::<T>(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub unsafe fn print_to_string_ptr<T: Copy, U: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    PointerPrinter: PrintValue<T, U>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_ptr::<T, U>(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_2<T: Copy>(ret: *mut basic_string<i8>, value: *const T) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_2::<T>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_bool(ret: *mut basic_string<i8>, value: *const bool) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_bool(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_i8(ret: *mut basic_string<i8>, value: *const i8) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_i8(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_3<T: Copy, U: Copy, V: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    U: Print_2<T, V>,
{
    rt::object!(ss = basic_stringstream::construct());
    <U as Print_2<T, V>>::print(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_4<T: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    *const T: PrintWithFallback<T>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_3::<*const T, T>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_5<T: Copy, U: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    U: Print<*const T>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print::<*const T, U>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_f64(ret: *mut basic_string<i8>, value: *const f64) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_f64(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_f32(ret: *mut basic_string<i8>, value: *const f32) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_f32(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string<T: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    basic_ostream: Shl<T>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_4::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_mutrtcvoid(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_mutrtcvoid(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_f64_optional(ret: *mut basic_string<i8>, value: *const optional<f64>) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_f64_optional(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_optional<T: Copy>(ret: *mut basic_string<i8>, value: *const optional<T>)
where
    basic_ostream: Shl<T>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_optional::<T>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_6<T: Copy, U: Copy, V: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    *const T: PrintTo_2<U, V>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_5::<T, U, V>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_tuple<T: Copy, const N: usize>(ret: *mut basic_string<i8>, value: *const T)
where
    *const T: PrintTupleTo<N>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_tuple::<T, N>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_7<T: Copy, U: Copy>(ret: *mut basic_string<i8>, value: *const T)
where
    *mut basic_ostream: PrintArrayType<*const T, U>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_6::<*const T, U>(
        value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_8(ret: *mut basic_string<i8>, value: *const u32) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_7(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_fn<T: Copy>(ret: *mut basic_string<i8>, value: *const Option<T>)
where
    FunctionPointerPrinter: PrintValue_2<T>,
{
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_fn::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_void(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
    rt::object!(ss = basic_stringstream::construct());
    UniversalTersePrinter::print_void_2(
        *value,
        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
    );
    basic_stringstream::str(ret, ss);
}
