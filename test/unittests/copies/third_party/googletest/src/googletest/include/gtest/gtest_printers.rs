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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8, ostream,
};
use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMember_CompactableGCed_9dbc;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, atomic_usize};
use crate::lib::__filesystem::path::{op_shl_i8_char_traits_i8, path};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_node_string_void_ptr};
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_i32};
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_5da7,
    __tree_const_iterator_9e97, __tree_const_iterator_i32_50d3, __tree_const_iterator_usize_1501,
    __tree_const_iterator_void_ptr_6bc2, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_u32_i32_void_ptr,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    vector_BigO, vector_JsType, vector_SnapshotScopeId, vector_Tagged_Object, vector_i32, vector_pair_i32_i32,
    vector_string, vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_i32_i32, map_u32_i32};
use crate::lib::set::{set_i32, set_usize, set_void_ptr};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_get_T_1094_2d401, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_016c, tuple_122e, tuple_Isolate_ptr_8b82,
    tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr_458a, tuple_Node_ptr_Node_ptr,
    tuple_Node_ptr_Node_ptr_u32, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag,
    tuple_bool_bool, tuple_ce01, tuple_d5eb, tuple_i32_TestCaseData, tuple_unique_ptr_Task_cb6d,
    tuple_unique_ptr_Task_e724,
};
use crate::lib::unordered_set::unordered_set_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::address_region::{AddressRegion, op_shl};
use crate::src::base::division_by_constant::MagicNumbersForDivision;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::Stack_StackSlot;
use crate::src::base::platform::time::Time;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, op_shl_MachineRepresentation};
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, LanguageMode, ParseRestriction, ScopeType, VariableAllocationInfo,
    op_shl_AllocationSpace, op_shl_ExtendedMapKind, op_shl_LanguageMode,
};
use crate::src::compiler::backend::instruction::{
    op_shl_AddressingMode_ref, op_shl_ArchOpcode_ref, op_shl_FlagsCondition_ref, op_shl_FlagsMode_ref,
};
use crate::src::compiler::backend::instruction_codes::{AddressingMode, ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::compiler::common_operator::{
    DeoptimizeParameters, IfValueParameters, op_shl_BranchHint, op_shl_DeoptimizeParameters,
    op_shl_IfValueParameters_ref,
};
use crate::src::compiler::frame_states::{FrameStateInfo, op_shl_FrameStateInfo_ref};
use crate::src::compiler::machine_operator::{StoreRepresentation, op_shl_StoreRepresentation};
use crate::src::compiler::node::{Node, Node_Inputs, Node_Inputs_const_iterator, Node_Uses, Node_Uses_const_iterator};
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{
    ElementAccess, FieldAccess, NumberOperationHint, op_shl_ElementAccess_ref, op_shl_FieldAccess_ref,
    op_shl_NumberOperationHint,
};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp_Kind, op_shl_BlockIndex, op_shl_OpIndex, turboshaft_op_shl_ostream_ref_Kind_a565f,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_shl_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::types::{Type, op_shl_Type_ref};
use crate::src::compiler::wasm_compiler_definitions::{WasmTypeCheckConfig, op_shl_WasmTypeCheckConfig_ref};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::{Handle, op_shl_HeapObject};
use crate::src::interpreter::bytecode_operands::{OperandScale, op_shl_OperandScale_ref};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::{op_shl_InstanceType, op_shl_Tagged_Object};
use crate::src::objects::scope_info::{ScopeInfo_Flags, op_shl_VariableAllocationInfo};
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMask_usize_8_3, op_ne};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Number, Tagged_Object, Tagged_Smi};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, IndependentHeapType, IndependentValueType, ValueType, op_shl_ValueType,
};
use crate::src::wasm::wasm_module::{AddressType, WasmModule};
use crate::test_::unittests::base::division_by_constant_unittest::{op_shl_u32, op_shl_usize};
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, op_shl_BoundedLoop_ref, op_shl_BoundedPartialLoop_ref,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, BinaryOperation, LoadWithToInt64Extension, MemoryAccess, OverflowBinopOp, op_shl_BinaryOperation_ref,
    op_shl_LoadWithToInt64Extension_ref, op_shl_MemoryAccess_ref, op_shl_OverflowBinopOp_ref,
};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_1598, get_0_7da7, get_0_9277, get_0_93c3, get_0_Isolate_ptr_9114, get_0_Isolate_ptr_Local_Object,
    get_0_Isolate_ptr_u32, get_0_Node_ptr_7fec, get_0_Node_ptr_Node_ptr, get_0_Node_ptr_Node_ptr_u32,
    get_0_ParameterType_i32, get_0_ValueType_SharedFlag, get_0_ValueType_bool_SharedFlag, get_0_a7ce,
    get_0_bool_bool_1094, get_0_e22a, get_0_i32_TestCaseData, get_1_6615, get_1_7693, get_1_7997,
    get_1_Isolate_ptr_Local_Object, get_1_Isolate_ptr_cf86, get_1_Isolate_ptr_u32, get_1_Node_ptr_9774,
    get_1_Node_ptr_Node_ptr, get_1_Node_ptr_Node_ptr_u32, get_1_ParameterType_i32, get_1_ValueType_SharedFlag,
    get_1_ValueType_bool_SharedFlag, get_1_bool_bool_1094, get_1_e0c7, get_1_f146, get_1_f588, get_1_i32_TestCaseData,
    get_2_2714, get_2_Node_ptr_6f47, get_2_Node_ptr_Node_ptr_u32, get_2_ValueType_bool_SharedFlag, get_3_Node_ptr_02ea,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::heap::cppgc::workloads_unittest::{SubClass, SuperClass};
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::test_utils::PrintTo_Tagged_Object;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    ContainerPrinter, ConvertibleToIntegerPrinter, FormatForComparison_const_i8_ptr_string,
    FormatForComparison_i8_ptr_string, FunctionPointerPrinter, PointerPrinter, PrintTo_i8_ptr, PrintTo_string_view,
    StreamPrinter, UniversalPrint_nullopt_t, UniversalPrint_string, UniversalPrint_void_ptr, UniversalTersePrinter,
    UniversalTersePrinter_const_i8_ptr, internal_FormatForComparison_e6b9b, internal_PrintTo_u8_ptr_ostream_ptr_d578b,
    internal_PrintTo_u8_ptr_ostream_ptr_fe65d, internal_UniversalPrint_T_ostream_ptr_1190_3f3cd,
    internal_UniversalPrint_T_ostream_ptr_1190_3fe17, internal_UniversalPrint_T_ostream_ptr_1190_6190b,
    internal_UniversalPrint_T_ostream_ptr_1190_9d097, internal_UniversalPrinter_13655, internal_UniversalPrinter_b752d,
};
use crate::third_party::googletest::src::googletest::src::gtest_printers::internal_PrintTo_u8_ostream_ptr_f6d5c;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::offset_of;

impl ContainerPrinter {
    #[inline]
    pub unsafe fn PrintValue_array_i8_4_void(container: *const __Cr_array_b7f31<i8, 4>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            __Cr_array_b7f31::<i8, 4>::begin_const(container).__i_,
            __Cr_array_b7f31::<i8, 4>::end_const(container).__i_,
        ) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_i8(
                *elem, os,
            );
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_map_i32_i32_void(container: *const map_i32_i32, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = map_i32_i32::begin_const::<__tree_node___value_type_i32_i32_void_ptr>(container);
        let end_1 = map_i32_i32::end_const::<__tree_node___value_type_i32_i32_void_ptr>(container);
        while __Cr_op_ne_T_T_02a41::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_1, end_1) {
            let elem =
                __map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_deref_const_cfabb(&raw const begin_1);
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_9d097(elem, os);
            count = count.wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_5da7>::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_map_UseCounterFeature_i32_void(container: *const map_u32_i32, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = map_u32_i32::begin_const::<__tree_node___value_type_u32_i32_void_ptr>(container);
        let end_1 = map_u32_i32::end_const::<__tree_node___value_type_u32_i32_void_ptr>(container);
        while __Cr_op_ne_T_T_02a41::<Isolate_UseCounterFeature, i32, __tree_node___value_type_u32_i32_void_ptr>(
            begin_1, end_1,
        ) {
            let elem =
                __map_const_iterator::<__tree_const_iterator_9e97>::__Cr_op_deref_const_cfabb(&raw const begin_1);
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_pair_const_UseCounterFeature_i32(elem, os);
            count = count.wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_9e97>::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_set_i32_void(container: *const set_i32, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(container);
        let end_1 = set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(container);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_1, end_1) {
            let elem = __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_1);
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(*elem, os);
            count = count.wrapping_add(1);
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_set_usize_void(container: *const set_usize, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = set_usize::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<usize, usize>>(container);
        let end_1 = set_usize::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<usize, usize>>(container);
        while __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(begin_1, end_1) {
            let elem = __tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_usize(
                *elem, os,
            );
            count = count.wrapping_add(1);
            __tree_const_iterator_usize_1501::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_set_void_ptr_void(container: *const set_void_ptr, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 =
            set_void_ptr::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(container);
        let end_1 =
            set_void_ptr::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(container);
        while __Cr_op_ne_T_T_76893::<*mut rt::c_void, __Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(
            begin_1, end_1,
        ) {
            let elem = __tree_const_iterator_void_ptr_6bc2::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_void_ptr(*elem, os);
            count = count.wrapping_add(1);
            __tree_const_iterator_void_ptr_6bc2::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_span_const_i32_void(container: *const __Cr_span_af3c9<i32, *const i32>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin().__i_, (*container).__Cr_end_const_2c54d().__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_span_i32_void(container: *const __Cr_span_af3c9<i32>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin().__i_, (*container).__Cr_end_const_0c91f().__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_unordered_set_string_void(container: *const unordered_set_string, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = unordered_set_string::__Cr_begin_const_3158d(container);
        let end_1 = unordered_set_string::__Cr_end_const_f7e45(container);
        while __Cr_op_ne_T_T_abc4b::<basic_string<i8>, basic_string<i8>>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_string(elem, os);
            count = count.wrapping_add(1);
            __hash_const_iterator::<*mut __hash_node_string_void_ptr>::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_i32_void(container: *const vector_i32, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(vector_i32::begin_const(container).__i_, vector_i32::end_const(container).__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_pair_i32_i32_void(container: *const vector_pair_i32_i32, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in
            rt::each(vector_pair_i32_i32::begin_const(container).__i_, vector_pair_i32_i32::end_const(container).__i_)
        {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_9d097(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_string_void(container: *const vector_string, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(vector_string::begin_const(container).__i_, vector_string::end_const(container).__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_string(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_u8_void(container: *const vector_JsType, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(vector_JsType::begin_const(container).__i_, vector_JsType::end_const(container).__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_u8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_u32_void(container: *const vector_BigO, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(vector_BigO::begin_const(container).__i_, vector_BigO::end_const(container).__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_u32(
                *elem, os,
            );
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_u16_void(container: *const vector_u16, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(vector_u16::begin_const(container).__i_, vector_u16::end_const(container).__i_) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_u16(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_SnapshotScopeId_void(container: *const vector_SnapshotScopeId, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            vector_SnapshotScopeId::begin_const(container).__i_,
            vector_SnapshotScopeId::end_const(container).__i_,
        ) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_6190b::<SnapshotScopeId>(elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_vector_Tagged_Object_void(container: *const vector_Tagged_Object, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in
            rt::each(vector_Tagged_Object::begin_const(container).__i_, vector_Tagged_Object::end_const(container).__i_)
        {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_Tagged_Object(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_Vector_const_i8_void(container: *const base_Vector_d161b<i8>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_i8(
                *elem, os,
            );
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_Vector_const_i32_void(container: *const base_Vector_d161b<i32>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_Vector_const_u8_void(container: *const base_Vector_d161b<u8>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_u8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_Vector_i32_void(container: *const base_Vector_02473<i32>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each((*container).begin(), (*container).end()) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_BasicBlock_void(container: *const BasicBlock, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(BasicBlock::begin_const(container), BasicBlock::end_const(container)) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<Node>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_Inputs_void(container: *const Node_Inputs, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = (*container).begin();
        let end_1 = (*container).end();
        while begin_1.op_ne(end_1) {
            let elem = begin_1.op_deref();
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<Node>(elem, os);
            count = count.wrapping_add(1);
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_Uses_void(container: *const Node_Uses, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = (*container).begin();
        let end_1 = (*container).end();
        while begin_1.op_ne(end_1) {
            let elem = begin_1.op_deref();
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<Node>(elem, os);
            count = count.wrapping_add(1);
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_BitMask_u32_16_void(container: *const BitMask<u32, 16>, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = (*container).begin();
        let end_1 = (*container).swiss_table_end_const_335d4();
        while op_ne(begin_1, end_1) {
            let elem = begin_1.swiss_table_op_deref_const_b9213();
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(elem, os);
            count = count.wrapping_add(1);
            <BitMask<u32, 16>>::swiss_table_op_inc_5c417(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintValue_BitMask_usize_8_3_void(container: *const BitMask_usize_8_3, os: *mut ostream) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        let mut begin_1 = (*container).begin();
        let end_1 = (*container).swiss_table_end_const_7247f();
        while crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers::op_ne(begin_1, end_1) {
            let elem = begin_1.swiss_table_op_deref_const_616fa();
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(elem, os);
            count = count.wrapping_add(1);
            BitMask_usize_8_3::swiss_table_op_inc_8ec50(&raw mut begin_1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }
}

impl FunctionPointerPrinter {
    #[inline]
    pub unsafe fn internal_PrintValue_fn_void_fn_ostream_ptr_209_32429(
        p: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        os: *mut ostream,
    ) {
        if p.is_none() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is a function type, so '*os << p' doesn't do what we want
            // (it just prints p as bool).  We want to print p as a const
            // void*.
            ostream::op_shl_void_ptr(os, rt::fn_address(p) as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn internal_PrintValue_fn_void_fn_ostream_ptr_209_8546f(
        p: Option<unsafe fn(*mut rt::c_void)>,
        os: *mut ostream,
    ) {
        if p.is_none() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is a function type, so '*os << p' doesn't do what we want
            // (it just prints p as bool).  We want to print p as a const
            // void*.
            ostream::op_shl_void_ptr(os, rt::fn_address(p) as *const rt::c_void);
        }
    }
}

impl PointerPrinter {
    #[inline]
    pub unsafe fn PrintValue_const_void(p: *const rt::c_void, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p);
        }
    }
}

impl StreamPrinter {
    #[inline]
    pub unsafe fn PrintValue_3a79(value: *const BasicMember_CompactableGCed_9dbc, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(
            os,
            BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(value) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn PrintValue_27aa(
        value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(
            os,
            BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::to_LargeSampledObject_ptr(value)
                as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn PrintValue_394d(value: *const BasicPersistent<SubClass, StrongPersistentPolicy>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(
            os,
            BasicPersistent::<SubClass, StrongPersistentPolicy>::to_SubClass_ptr(value) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn PrintValue_5a78(value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(
            os,
            BasicPersistent::<SuperClass, StrongPersistentPolicy>::to_SuperClass_ptr(value) as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn PrintValue_i64_void(value: i64, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_i64(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_i16_void(value: i16, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_i16(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_atomic_usize_void(value: *const atomic_usize, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_usize(
            os,
            <__Cr___atomic_base_65f19<usize>>::to_usize(value as *const __Cr___atomic_base_65f19<usize>),
        );
    }

    #[inline]
    pub unsafe fn PrintValue_path_void(value: *const path, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_i8_char_traits_i8(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_u64_void(value: u64, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u64(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_u16_void(value: u16, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u16(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_SourceLocation_void(value: SourceLocation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_bool(os, value.to_bool());
    }

    #[inline]
    pub unsafe fn PrintValue_AddressRegion_void(value: AddressRegion, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Flags_Property_u8_void(value: Flags<u8>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_char_traits_i8_u8(os, value.base_to_u8_const_a53a3());
    }

    #[inline]
    pub unsafe fn PrintValue_MagicNumbersForDivision_u32_void(
        value: *const MagicNumbersForDivision<u32>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_u32(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_f19d(value: *const MagicNumbersForDivision<usize>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_usize(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_SharedFlag_void(value: StrongAlias<SharedFlagTag, bool>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::common::globals::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Time_void(value: *const Time, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::base::platform::time::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_AllocationSpace_void(value: AllocationSpace, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_AllocationSpace(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_AtomicMemoryOrder_void(value: AtomicMemoryOrder, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::codegen::atomic_memory_order::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_BranchHint_void(value: BranchHint, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_BranchHint(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_ElementsKind_void(value: ElementsKind, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::objects::elements_kind::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_ExtendedMapKind_void(value: ExtendedMapKind, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_ExtendedMapKind(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_ExternalReference_void(value: ExternalReference, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::codegen::external_reference::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_FlagValue_u32_void(value: FlagValue<u32>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u32(os, value.to_u32());
    }

    #[inline]
    pub unsafe fn PrintValue_FunctionSyntaxKind_void(value: FunctionSyntaxKind, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::objects::function_syntax_kind::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Handle_HeapObject_void(value: Handle<HeapObject>, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_HeapObject(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_InstanceType_void(value: InstanceType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_InstanceType(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_LanguageMode_void(value: LanguageMode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_LanguageMode(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_MachineRepresentation_void(value: MachineRepresentation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_MachineRepresentation(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_MachineType_void(value: MachineType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::codegen::machine_type::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_ParseRestriction_void(value: ParseRestriction, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_bool(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_FunctionId_void(value: Runtime_FunctionId, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::runtime::runtime::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Flags_void(value: ScopeInfo_Flags, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u32(os, value.base.to_u32());
    }

    #[inline]
    pub unsafe fn PrintValue_ScopeType_void(value: ScopeType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::objects::scope_info::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Tagged_HeapObject_void(value: Tagged_HeapObject, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_Tagged_Object(os, Tagged_Object::new_TaggedImpl_1_usize(value.base));
    }

    #[inline]
    pub unsafe fn PrintValue_Tagged_Number_void(value: Tagged_Number, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_Tagged_Object(os, value.base);
    }

    #[inline]
    pub unsafe fn PrintValue_VariableAllocationInfo_void(value: VariableAllocationInfo, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_VariableAllocationInfo(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_AddressingMode_void(value: *const AddressingMode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_AddressingMode_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_ArchOpcode_void(value: *const ArchOpcode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_ArchOpcode_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_DeoptimizeParameters_void(value: *const DeoptimizeParameters, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_DeoptimizeParameters(os, *value);
    }

    #[inline]
    pub unsafe fn PrintValue_ElementAccess_void(value: *const ElementAccess, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_ElementAccess_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_FieldAccess_void(value: *const FieldAccess, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_FieldAccess_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_FlagsCondition_void(value: *const FlagsCondition, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_FlagsCondition_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_FlagsMode_void(value: *const FlagsMode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_FlagsMode_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_FrameStateInfo_void(value: *const FrameStateInfo, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_FrameStateInfo_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_IfValueParameters_void(value: *const IfValueParameters, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_IfValueParameters_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Value_void(value: IrOpcode_Value, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::compiler::opcodes::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_NumberOperationHint_void(value: NumberOperationHint, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_NumberOperationHint(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_StoreRepresentation_void(value: StoreRepresentation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_StoreRepresentation(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_WasmTypeCheckConfig_void(value: *const WasmTypeCheckConfig, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_WasmTypeCheckConfig_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_WriteBarrierKind_void(value: WriteBarrierKind, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::compiler::write_barrier_kind::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_SharedOperator_void_SharedOperator_ref_ostream_ptr_254_468a9(
        value: *const SharedOperator,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::test_::unittests::compiler::common_operator_unittest::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_SharedOperator_void_SharedOperator_ref_ostream_ptr_254_a461c(
        value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::test_::unittests::compiler::js_operator_unittest::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_PureOperator_void(value: *const PureOperator, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::test_::unittests::compiler::simplified_operator_unittest::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_BinaryOperation_void(value: BinaryOperation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_BinaryOperation_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_LoadWithToInt64Extension_void(value: LoadWithToInt64Extension, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_LoadWithToInt64Extension_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_MemoryAccess_void(value: MemoryAccess, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_MemoryAccess_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_AddOrSub128_void(value: *const AddOrSub128, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_BlockIndex_void(value: BlockIndex, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_BlockIndex(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_BoundedLoop_void(value: *const BoundedLoop, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_BoundedLoop_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_BoundedPartialLoop_void(value: *const BoundedPartialLoop, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_BoundedPartialLoop_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Kind_void(value: ComparisonOp_Kind, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        turboshaft_op_shl_ostream_ref_Kind_a565f(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_MemoryRepresentation_void(value: MemoryRepresentation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::compiler::turboshaft::representations::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_OpIndex_void(value: OpIndex, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_OpIndex(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_OverflowBinopOp_void(value: *const OverflowBinopOp, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_OverflowBinopOp_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_RegisterRepresentation_void(value: RegisterRepresentation, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_MaybeRegisterRepresentation(os, value.base);
    }

    #[inline]
    pub unsafe fn PrintValue_Type_void(value: *const Type, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_Type_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_Bytecode_void(value: *const Bytecode, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::interpreter::bytecodes::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_OperandScale_void(value: *const OperandScale, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_OperandScale_ref(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_SourcePosition_void(value: *const SourcePosition, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::torque::source_positions::op_shl(os, *value);
    }

    #[inline]
    pub unsafe fn PrintValue_AddressType_void(value: AddressType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::wasm::wasm_module::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_CanonicalTypeIndex_void(value: CanonicalTypeIndex, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::wasm::value_type::op_shl(os, value.base);
    }

    #[inline]
    pub unsafe fn PrintValue_IndependentHeapType_void(value: IndependentHeapType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_ValueType(os, value.base.to_ValueType());
    }

    #[inline]
    pub unsafe fn PrintValue_IndependentValueType_void(value: IndependentValueType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_ValueType(os, value.to_ValueType());
    }

    #[inline]
    pub unsafe fn PrintValue_LiftoffRegList_void(value: LiftoffRegList, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::src::wasm::baseline::liftoff_register::op_shl(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_ValueType_void(value: ValueType, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_ValueType(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_u32_void_u32_ref_ostream_ptr_254_58025(
        value: *const u32,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u32(os, rt::load_volatile(value));
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_usize_void_usize_ref_ostream_ptr_254_bf8e9(
        value: *const usize,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_usize(os, rt::load_volatile(value));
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
pub unsafe fn PrintWithFallback_const_void_ptr(value: *const rt::c_void, os: *mut ostream) {
    PointerPrinter::PrintValue_const_void(value, os);
}

pub unsafe fn PrintWithFallback_Foo_ptr(value: *const *mut Foo, os: *mut ostream) {
    PointerPrinter::internal_PrintValue_T_ostream_ptr_223_b4b83::<Foo>(rt::load_volatile::<*mut Foo>(value), os);
}

pub unsafe fn PrintWithFallback_f07f(value: *const BasicMember_CompactableGCed_9dbc, os: *mut ostream) {
    StreamPrinter::PrintValue_3a79(value, os);
}

pub unsafe fn PrintWithFallback_c7dc(
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    StreamPrinter::PrintValue_27aa(value, os);
}

pub unsafe fn PrintWithFallback_c191(
    value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    StreamPrinter::PrintValue_394d(value, os);
}

pub unsafe fn PrintWithFallback_e15b(
    value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    StreamPrinter::PrintValue_5a78(value, os);
}

pub unsafe fn PrintWithFallback_GCInfo_array(value: *const [GCInfo; 0], os: *mut ostream) {
    PointerPrinter::internal_PrintValue_T_ostream_ptr_223_6d2ff::<GCInfo>(value as *const GCInfo, os);
}

pub unsafe fn PrintWithFallback_i64(value: i64, os: *mut ostream) { StreamPrinter::PrintValue_i64_void(value, os); }

pub unsafe fn PrintWithFallback_i16(value: i16, os: *mut ostream) { StreamPrinter::PrintValue_i16_void(value, os); }

pub unsafe fn PrintWithFallback_array_i8_4(value: *const __Cr_array_b7f31<i8, 4>, os: *mut ostream) {
    ContainerPrinter::PrintValue_array_i8_4_void(value, os);
}

pub unsafe fn PrintWithFallback_atomic_usize(value: *const atomic_usize, os: *mut ostream) {
    StreamPrinter::PrintValue_atomic_usize_void(value, os);
}

pub unsafe fn PrintWithFallback_path(value: *const path, os: *mut ostream) {
    StreamPrinter::PrintValue_path_void(value, os);
}

pub unsafe fn PrintWithFallback_map_i32_i32(value: *const map_i32_i32, os: *mut ostream) {
    ContainerPrinter::PrintValue_map_i32_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_map_UseCounterFeature_i32(value: *const map_u32_i32, os: *mut ostream) {
    ContainerPrinter::PrintValue_map_UseCounterFeature_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_set_i32(value: *const set_i32, os: *mut ostream) {
    ContainerPrinter::PrintValue_set_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_set_usize(value: *const set_usize, os: *mut ostream) {
    ContainerPrinter::PrintValue_set_usize_void(value, os);
}

pub unsafe fn PrintWithFallback_set_void_ptr(value: *const set_void_ptr, os: *mut ostream) {
    ContainerPrinter::PrintValue_set_void_ptr_void(value, os);
}

pub unsafe fn PrintWithFallback_span_const_i32(value: *const __Cr_span_af3c9<i32, *const i32>, os: *mut ostream) {
    ContainerPrinter::PrintValue_span_const_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_span_i32(value: *const __Cr_span_af3c9<i32>, os: *mut ostream) {
    ContainerPrinter::PrintValue_span_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_unordered_set_string(value: *const unordered_set_string, os: *mut ostream) {
    ContainerPrinter::PrintValue_unordered_set_string_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_i32(value: *const vector_i32, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_pair_i32_i32(value: *const vector_pair_i32_i32, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_pair_i32_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_string(value: *const vector_string, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_string_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_u8(value: *const vector_JsType, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_u8_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_u32(value: *const vector_BigO, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_u32_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_u16(value: *const vector_u16, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_u16_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_SnapshotScopeId(value: *const vector_SnapshotScopeId, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_SnapshotScopeId_void(value, os);
}

pub unsafe fn PrintWithFallback_vector_Tagged_Object(value: *const vector_Tagged_Object, os: *mut ostream) {
    ContainerPrinter::PrintValue_vector_Tagged_Object_void(value, os);
}

pub unsafe fn PrintWithFallback_u64(value: u64, os: *mut ostream) { StreamPrinter::PrintValue_u64_void(value, os); }

pub unsafe fn PrintWithFallback_u16(value: u16, os: *mut ostream) { StreamPrinter::PrintValue_u16_void(value, os); }

pub unsafe fn PrintWithFallback_SourceLocation(value: SourceLocation, os: *mut ostream) {
    StreamPrinter::PrintValue_SourceLocation_void(value, os);
}

pub unsafe fn PrintWithFallback_AddressRegion(value: AddressRegion, os: *mut ostream) {
    StreamPrinter::PrintValue_AddressRegion_void(value, os);
}

pub unsafe fn PrintWithFallback_Flags_Property_u8(value: Flags<u8>, os: *mut ostream) {
    StreamPrinter::PrintValue_Flags_Property_u8_void(value, os);
}

pub unsafe fn PrintWithFallback_MagicNumbersForDivision_u32(
    value: *const MagicNumbersForDivision<u32>,
    os: *mut ostream,
) {
    StreamPrinter::PrintValue_MagicNumbersForDivision_u32_void(value, os);
}

pub unsafe fn PrintWithFallback_MagicNumbersForDivision_usize(
    value: *const MagicNumbersForDivision<usize>,
    os: *mut ostream,
) {
    StreamPrinter::PrintValue_f19d(value, os);
}

pub unsafe fn PrintWithFallback_StackSlot(value: Stack_StackSlot, os: *mut ostream) {
    ConvertibleToIntegerPrinter::PrintValue(value.to_usize() as isize, os);
}

pub unsafe fn PrintWithFallback_SharedFlag(value: StrongAlias<SharedFlagTag, bool>, os: *mut ostream) {
    StreamPrinter::PrintValue_SharedFlag_void(value, os);
}

pub unsafe fn PrintWithFallback_Time(value: *const Time, os: *mut ostream) {
    StreamPrinter::PrintValue_Time_void(value, os);
}

pub unsafe fn PrintWithFallback_Vector_const_i8(value: *const base_Vector_d161b<i8>, os: *mut ostream) {
    ContainerPrinter::PrintValue_Vector_const_i8_void(value, os);
}

pub unsafe fn PrintWithFallback_Vector_const_i32(value: *const base_Vector_d161b<i32>, os: *mut ostream) {
    ContainerPrinter::PrintValue_Vector_const_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_Vector_const_u8(value: *const base_Vector_d161b<u8>, os: *mut ostream) {
    ContainerPrinter::PrintValue_Vector_const_u8_void(value, os);
}

pub unsafe fn PrintWithFallback_Vector_i32(value: *const base_Vector_02473<i32>, os: *mut ostream) {
    ContainerPrinter::PrintValue_Vector_i32_void(value, os);
}

pub unsafe fn PrintWithFallback_AllocationSpace(value: AllocationSpace, os: *mut ostream) {
    StreamPrinter::PrintValue_AllocationSpace_void(value, os);
}

pub unsafe fn PrintWithFallback_AtomicMemoryOrder(value: AtomicMemoryOrder, os: *mut ostream) {
    StreamPrinter::PrintValue_AtomicMemoryOrder_void(value, os);
}

pub unsafe fn PrintWithFallback_BranchHint(value: BranchHint, os: *mut ostream) {
    StreamPrinter::PrintValue_BranchHint_void(value, os);
}

pub unsafe fn PrintWithFallback_ElementsKind(value: ElementsKind, os: *mut ostream) {
    StreamPrinter::PrintValue_ElementsKind_void(value, os);
}

pub unsafe fn PrintWithFallback_ExtendedMapKind(value: ExtendedMapKind, os: *mut ostream) {
    StreamPrinter::PrintValue_ExtendedMapKind_void(value, os);
}

pub unsafe fn PrintWithFallback_ExternalReference(value: ExternalReference, os: *mut ostream) {
    StreamPrinter::PrintValue_ExternalReference_void(value, os);
}

pub unsafe fn PrintWithFallback_FlagValue_u32(value: FlagValue<u32>, os: *mut ostream) {
    StreamPrinter::PrintValue_FlagValue_u32_void(value, os);
}

pub unsafe fn PrintWithFallback_FunctionSyntaxKind(value: FunctionSyntaxKind, os: *mut ostream) {
    StreamPrinter::PrintValue_FunctionSyntaxKind_void(value, os);
}

pub unsafe fn PrintWithFallback_Handle_HeapObject(value: Handle<HeapObject>, os: *mut ostream) {
    StreamPrinter::PrintValue_Handle_HeapObject_void(value, os);
}

pub unsafe fn PrintWithFallback_InstanceType(value: InstanceType, os: *mut ostream) {
    StreamPrinter::PrintValue_InstanceType_void(value, os);
}

pub unsafe fn PrintWithFallback_LanguageMode(value: LanguageMode, os: *mut ostream) {
    StreamPrinter::PrintValue_LanguageMode_void(value, os);
}

pub unsafe fn PrintWithFallback_MachineRepresentation(value: MachineRepresentation, os: *mut ostream) {
    StreamPrinter::PrintValue_MachineRepresentation_void(value, os);
}

pub unsafe fn PrintWithFallback_MachineType(value: MachineType, os: *mut ostream) {
    StreamPrinter::PrintValue_MachineType_void(value, os);
}

pub unsafe fn PrintWithFallback_ParseRestriction(value: ParseRestriction, os: *mut ostream) {
    StreamPrinter::PrintValue_ParseRestriction_void(value, os);
}

pub unsafe fn PrintWithFallback_FunctionId(value: Runtime_FunctionId, os: *mut ostream) {
    StreamPrinter::PrintValue_FunctionId_void(value, os);
}

pub unsafe fn PrintWithFallback_Flags(value: ScopeInfo_Flags, os: *mut ostream) {
    StreamPrinter::PrintValue_Flags_void(value, os);
}

pub unsafe fn PrintWithFallback_ScopeType(value: ScopeType, os: *mut ostream) {
    StreamPrinter::PrintValue_ScopeType_void(value, os);
}

pub unsafe fn PrintWithFallback_Tagged_HeapObject(value: Tagged_HeapObject, os: *mut ostream) {
    StreamPrinter::PrintValue_Tagged_HeapObject_void(value, os);
}

pub unsafe fn PrintWithFallback_Tagged_Number(value: Tagged_Number, os: *mut ostream) {
    StreamPrinter::PrintValue_Tagged_Number_void(value, os);
}

pub unsafe fn PrintWithFallback_VariableAllocationInfo(value: VariableAllocationInfo, os: *mut ostream) {
    StreamPrinter::PrintValue_VariableAllocationInfo_void(value, os);
}

pub unsafe fn PrintWithFallback_AddressingMode(value: *const AddressingMode, os: *mut ostream) {
    StreamPrinter::PrintValue_AddressingMode_void(value, os);
}

pub unsafe fn PrintWithFallback_ArchOpcode(value: *const ArchOpcode, os: *mut ostream) {
    StreamPrinter::PrintValue_ArchOpcode_void(value, os);
}

pub unsafe fn PrintWithFallback_BasicBlock(value: *const BasicBlock, os: *mut ostream) {
    ContainerPrinter::PrintValue_BasicBlock_void(value, os);
}

pub unsafe fn PrintWithFallback_DeoptimizeParameters(value: *const DeoptimizeParameters, os: *mut ostream) {
    StreamPrinter::PrintValue_DeoptimizeParameters_void(value, os);
}

pub unsafe fn PrintWithFallback_ElementAccess(value: *const ElementAccess, os: *mut ostream) {
    StreamPrinter::PrintValue_ElementAccess_void(value, os);
}

pub unsafe fn PrintWithFallback_FieldAccess(value: *const FieldAccess, os: *mut ostream) {
    StreamPrinter::PrintValue_FieldAccess_void(value, os);
}

pub unsafe fn PrintWithFallback_FlagsCondition(value: *const FlagsCondition, os: *mut ostream) {
    StreamPrinter::PrintValue_FlagsCondition_void(value, os);
}

pub unsafe fn PrintWithFallback_FlagsMode(value: *const FlagsMode, os: *mut ostream) {
    StreamPrinter::PrintValue_FlagsMode_void(value, os);
}

pub unsafe fn PrintWithFallback_FrameStateInfo(value: *const FrameStateInfo, os: *mut ostream) {
    StreamPrinter::PrintValue_FrameStateInfo_void(value, os);
}

pub unsafe fn PrintWithFallback_IfValueParameters(value: *const IfValueParameters, os: *mut ostream) {
    StreamPrinter::PrintValue_IfValueParameters_void(value, os);
}

pub unsafe fn PrintWithFallback_Value(value: IrOpcode_Value, os: *mut ostream) {
    StreamPrinter::PrintValue_Value_void(value, os);
}

pub unsafe fn PrintWithFallback_Inputs(value: *const Node_Inputs, os: *mut ostream) {
    ContainerPrinter::PrintValue_Inputs_void(value, os);
}

pub unsafe fn PrintWithFallback_Uses(value: *const Node_Uses, os: *mut ostream) {
    ContainerPrinter::PrintValue_Uses_void(value, os);
}

pub unsafe fn PrintWithFallback_NumberOperationHint(value: NumberOperationHint, os: *mut ostream) {
    StreamPrinter::PrintValue_NumberOperationHint_void(value, os);
}

pub unsafe fn PrintWithFallback_StoreRepresentation(value: StoreRepresentation, os: *mut ostream) {
    StreamPrinter::PrintValue_StoreRepresentation_void(value, os);
}

pub unsafe fn PrintWithFallback_WasmTypeCheckConfig(value: *const WasmTypeCheckConfig, os: *mut ostream) {
    StreamPrinter::PrintValue_WasmTypeCheckConfig_void(value, os);
}

pub unsafe fn PrintWithFallback_WriteBarrierKind(value: WriteBarrierKind, os: *mut ostream) {
    StreamPrinter::PrintValue_WriteBarrierKind_void(value, os);
}

pub unsafe fn internal_PrintWithFallback_SharedOperator_SharedOperator_ref_ostream_ptr_354_7c559(
    value: *const SharedOperator,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_SharedOperator_void_SharedOperator_ref_ostream_ptr_254_468a9(value, os);
}

pub unsafe fn internal_PrintWithFallback_SharedOperator_SharedOperator_ref_ostream_ptr_354_df8b6(
    value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_SharedOperator_void_SharedOperator_ref_ostream_ptr_254_a461c(value, os);
}

pub unsafe fn PrintWithFallback_PureOperator(value: *const PureOperator, os: *mut ostream) {
    StreamPrinter::PrintValue_PureOperator_void(value, os);
}

pub unsafe fn PrintWithFallback_BinaryOperation(value: BinaryOperation, os: *mut ostream) {
    StreamPrinter::PrintValue_BinaryOperation_void(value, os);
}

pub unsafe fn PrintWithFallback_LoadWithToInt64Extension(value: LoadWithToInt64Extension, os: *mut ostream) {
    StreamPrinter::PrintValue_LoadWithToInt64Extension_void(value, os);
}

pub unsafe fn PrintWithFallback_MemoryAccess(value: MemoryAccess, os: *mut ostream) {
    StreamPrinter::PrintValue_MemoryAccess_void(value, os);
}

pub unsafe fn PrintWithFallback_AddOrSub128(value: *const AddOrSub128, os: *mut ostream) {
    StreamPrinter::PrintValue_AddOrSub128_void(value, os);
}

pub unsafe fn PrintWithFallback_BlockIndex(value: BlockIndex, os: *mut ostream) {
    StreamPrinter::PrintValue_BlockIndex_void(value, os);
}

pub unsafe fn PrintWithFallback_BoundedLoop(value: *const BoundedLoop, os: *mut ostream) {
    StreamPrinter::PrintValue_BoundedLoop_void(value, os);
}

pub unsafe fn PrintWithFallback_BoundedPartialLoop(value: *const BoundedPartialLoop, os: *mut ostream) {
    StreamPrinter::PrintValue_BoundedPartialLoop_void(value, os);
}

pub unsafe fn PrintWithFallback_Kind(value: ComparisonOp_Kind, os: *mut ostream) {
    StreamPrinter::PrintValue_Kind_void(value, os);
}

pub unsafe fn PrintWithFallback_MemoryRepresentation(value: MemoryRepresentation, os: *mut ostream) {
    StreamPrinter::PrintValue_MemoryRepresentation_void(value, os);
}

pub unsafe fn PrintWithFallback_OpIndex(value: OpIndex, os: *mut ostream) {
    StreamPrinter::PrintValue_OpIndex_void(value, os);
}

pub unsafe fn PrintWithFallback_OverflowBinopOp(value: *const OverflowBinopOp, os: *mut ostream) {
    StreamPrinter::PrintValue_OverflowBinopOp_void(value, os);
}

pub unsafe fn PrintWithFallback_RegisterRepresentation(value: RegisterRepresentation, os: *mut ostream) {
    StreamPrinter::PrintValue_RegisterRepresentation_void(value, os);
}

pub unsafe fn PrintWithFallback_Type(value: *const Type, os: *mut ostream) {
    StreamPrinter::PrintValue_Type_void(value, os);
}

pub unsafe fn PrintWithFallback_Bytecode(value: *const Bytecode, os: *mut ostream) {
    StreamPrinter::PrintValue_Bytecode_void(value, os);
}

pub unsafe fn PrintWithFallback_OperandScale(value: *const OperandScale, os: *mut ostream) {
    StreamPrinter::PrintValue_OperandScale_void(value, os);
}

pub unsafe fn PrintWithFallback_BitMask_u32_16(value: *const BitMask<u32, 16>, os: *mut ostream) {
    ContainerPrinter::PrintValue_BitMask_u32_16_void(value, os);
}

pub unsafe fn PrintWithFallback_BitMask_usize_8_3(value: *const BitMask_usize_8_3, os: *mut ostream) {
    ContainerPrinter::PrintValue_BitMask_usize_8_3_void(value, os);
}

pub unsafe fn PrintWithFallback_SourcePosition(value: *const SourcePosition, os: *mut ostream) {
    StreamPrinter::PrintValue_SourcePosition_void(value, os);
}

pub unsafe fn PrintWithFallback_AddressType(value: AddressType, os: *mut ostream) {
    StreamPrinter::PrintValue_AddressType_void(value, os);
}

pub unsafe fn PrintWithFallback_CanonicalTypeIndex(value: CanonicalTypeIndex, os: *mut ostream) {
    StreamPrinter::PrintValue_CanonicalTypeIndex_void(value, os);
}

pub unsafe fn PrintWithFallback_IndependentHeapType(value: IndependentHeapType, os: *mut ostream) {
    StreamPrinter::PrintValue_IndependentHeapType_void(value, os);
}

pub unsafe fn PrintWithFallback_IndependentValueType(value: IndependentValueType, os: *mut ostream) {
    StreamPrinter::PrintValue_IndependentValueType_void(value, os);
}

pub unsafe fn PrintWithFallback_LiftoffRegList(value: LiftoffRegList, os: *mut ostream) {
    StreamPrinter::PrintValue_LiftoffRegList_void(value, os);
}

pub unsafe fn PrintWithFallback_ValueType(value: ValueType, os: *mut ostream) {
    StreamPrinter::PrintValue_ValueType_void(value, os);
}

pub unsafe fn PrintWithFallback_fn(value: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) {
    FunctionPointerPrinter::internal_PrintValue_fn_void_fn_ostream_ptr_209_8546f(value, os);
}

pub unsafe fn PrintWithFallback_u32(value: *const u32, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_u32_void_u32_ref_ostream_ptr_254_58025(value, os);
}

pub unsafe fn PrintWithFallback_usize(value: *const usize, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_usize_void_usize_ref_ostream_ptr_254_bf8e9(value, os);
}

impl internal_FormatForComparison_e6b9b {
    #[inline]
    pub unsafe fn Format_Foo_ptr_ref(ret: *mut basic_string<i8>, value: *const *mut Foo) {
        PrintToString_Foo_ptr(ret, value);
    }

    #[inline]
    pub unsafe fn Format_BasicMember_CompactableGCed_9dbc_ref(
        ret: *mut basic_string<i8>,
        value: *const BasicMember_CompactableGCed_9dbc,
    ) {
        PrintToString_9214(ret, value);
    }

    #[inline]
    pub unsafe fn Format_BasicPersistent_d534_ref(
        ret: *mut basic_string<i8>,
        value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    ) {
        PrintToString_fdcf(ret, value);
    }

    #[inline]
    pub unsafe fn Format_BasicPersistent_SubClass_StrongPersistentPolicy_ref(
        ret: *mut basic_string<i8>,
        value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
    ) {
        PrintToString_bf57(ret, value);
    }

    #[inline]
    pub unsafe fn Format_BasicPersistent_SuperClass_5a92_ref(
        ret: *mut basic_string<i8>,
        value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    ) {
        PrintToString_f819(ret, value);
    }

    #[inline]
    pub unsafe fn Format_GCInfo_array_ref(ret: *mut basic_string<i8>, value: *const [GCInfo; 0]) {
        PrintToString_GCInfo_array(ret, value);
    }

    #[inline]
    pub unsafe fn Format_i64_ref(ret: *mut basic_string<i8>, value: *const i64) { PrintToString_i64(ret, value); }

    #[inline]
    pub unsafe fn Format_array_i8_4_ref(ret: *mut basic_string<i8>, value: *const __Cr_array_b7f31<i8, 4>) {
        PrintToString_array_i8_4(ret, value);
    }

    #[inline]
    pub unsafe fn Format_atomic_usize_ref(ret: *mut basic_string<i8>, value: *const atomic_usize) {
        PrintToString_atomic_usize(ret, value);
    }

    #[inline]
    pub unsafe fn Format_map_i32_i32_ref(ret: *mut basic_string<i8>, value: *const map_i32_i32) {
        PrintToString_map_i32_i32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_optional_i32_ref(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<i32>) {
        PrintToString_optional_i32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_optional_string_ref(ret: *mut basic_string<i8>, value: *const optional_string) {
        PrintToString_optional_string(ret, value);
    }

    #[inline]
    pub unsafe fn Format_pair_u32_u8_ref(ret: *mut basic_string<i8>, value: *const pair<u32, u8>) {
        PrintToString_pair_u32_u8(ret, value);
    }

    #[inline]
    pub unsafe fn Format_pair_VariableAllocationInfo_i32_ref(ret: *mut basic_string<i8>, value: *const pair<i32, i32>) {
        PrintToString_pair_VariableAllocationInfo_i32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_set_i32_ref(ret: *mut basic_string<i8>, value: *const set_i32) {
        PrintToString_set_i32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_set_usize_ref(ret: *mut basic_string<i8>, value: *const set_usize) {
        PrintToString_set_usize(ret, value);
    }

    #[inline]
    pub unsafe fn Format_set_void_ptr_ref(ret: *mut basic_string<i8>, value: *const set_void_ptr) {
        PrintToString_set_void_ptr(ret, value);
    }

    #[inline]
    pub unsafe fn Format_shared_ptr_const_WasmModule_ref(
        ret: *mut basic_string<i8>,
        value: *const shared_ptr<WasmModule, *const WasmModule>,
    ) {
        PrintToString_shared_ptr_const_WasmModule(ret, value);
    }

    #[inline]
    pub unsafe fn Format_unique_ptr_i32_ref(ret: *mut basic_string<i8>, value: *const unique_ptr_i32) {
        PrintToString_unique_ptr_i32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_pair_i32_i32_ref(ret: *mut basic_string<i8>, value: *const vector_pair_i32_i32) {
        PrintToString_vector_pair_i32_i32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_string_ref(ret: *mut basic_string<i8>, value: *const vector_string) {
        PrintToString_vector_string(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_u8_ref(ret: *mut basic_string<i8>, value: *const vector_JsType) {
        PrintToString_vector_u8(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_u32_ref(ret: *mut basic_string<i8>, value: *const vector_BigO) {
        PrintToString_vector_u32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_u16_ref(ret: *mut basic_string<i8>, value: *const vector_u16) {
        PrintToString_vector_u16(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_SnapshotScopeId_ref(ret: *mut basic_string<i8>, value: *const vector_SnapshotScopeId) {
        PrintToString_vector_SnapshotScopeId(ret, value);
    }

    #[inline]
    pub unsafe fn Format_vector_Tagged_Object_ref(ret: *mut basic_string<i8>, value: *const vector_Tagged_Object) {
        PrintToString_vector_Tagged_Object(ret, value);
    }

    #[inline]
    pub unsafe fn Format_u64_ref(ret: *mut basic_string<i8>, value: *const u64) { PrintToString_u64(ret, value); }

    #[inline]
    pub unsafe fn Format_SourceLocation_ref(ret: *mut basic_string<i8>, value: *const SourceLocation) {
        PrintToString_SourceLocation(ret, value);
    }

    #[inline]
    pub unsafe fn Format_AddressRegion_ref(ret: *mut basic_string<i8>, value: *const AddressRegion) {
        PrintToString_AddressRegion(ret, value);
    }

    #[inline]
    pub unsafe fn Format_MagicNumbersForDivision_u32_ref(
        ret: *mut basic_string<i8>,
        value: *const MagicNumbersForDivision<u32>,
    ) {
        PrintToString_MagicNumbersForDivision_u32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_MagicNumbersForDivision_usize_ref(
        ret: *mut basic_string<i8>,
        value: *const MagicNumbersForDivision<usize>,
    ) {
        PrintToString_MagicNumbersForDivision_usize(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Time_ref(ret: *mut basic_string<i8>, value: *const Time) { PrintToString_Time(ret, value); }

    #[inline]
    pub unsafe fn Format_Vector_const_i8_ref(ret: *mut basic_string<i8>, value: *const base_Vector_d161b<i8>) {
        PrintToString_Vector_const_i8(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Vector_const_u8_ref(ret: *mut basic_string<i8>, value: *const base_Vector_d161b<u8>) {
        PrintToString_Vector_const_u8(ret, value);
    }

    #[inline]
    pub unsafe fn Format_AllocationSpace_ref(ret: *mut basic_string<i8>, value: *const AllocationSpace) {
        PrintToString_AllocationSpace(ret, value);
    }

    #[inline]
    pub unsafe fn Format_AtomicMemoryOrder_ref(ret: *mut basic_string<i8>, value: *const AtomicMemoryOrder) {
        PrintToString_AtomicMemoryOrder(ret, value);
    }

    #[inline]
    pub unsafe fn Format_BranchHint_ref(ret: *mut basic_string<i8>, value: *const BranchHint) {
        PrintToString_BranchHint(ret, value);
    }

    #[inline]
    pub unsafe fn Format_ElementsKind_ref(ret: *mut basic_string<i8>, value: *const ElementsKind) {
        PrintToString_ElementsKind(ret, value);
    }

    #[inline]
    pub unsafe fn Format_ExtendedMapKind_ref(ret: *mut basic_string<i8>, value: *const ExtendedMapKind) {
        PrintToString_ExtendedMapKind(ret, value);
    }

    #[inline]
    pub unsafe fn Format_FlagValue_u32_ref(ret: *mut basic_string<i8>, value: *const FlagValue<u32>) {
        PrintToString_FlagValue_u32(ret, value);
    }

    #[inline]
    pub unsafe fn Format_FunctionSyntaxKind_ref(ret: *mut basic_string<i8>, value: *const FunctionSyntaxKind) {
        PrintToString_FunctionSyntaxKind(ret, value);
    }

    #[inline]
    pub unsafe fn Format_InstanceType_ref(ret: *mut basic_string<i8>, value: *const InstanceType) {
        PrintToString_InstanceType(ret, value);
    }

    #[inline]
    pub unsafe fn Format_LanguageMode_ref(ret: *mut basic_string<i8>, value: *const LanguageMode) {
        PrintToString_LanguageMode(ret, value);
    }

    #[inline]
    pub unsafe fn Format_MachineRepresentation_ref(ret: *mut basic_string<i8>, value: *const MachineRepresentation) {
        PrintToString_MachineRepresentation(ret, value);
    }

    #[inline]
    pub unsafe fn Format_MachineType_ref(ret: *mut basic_string<i8>, value: *const MachineType) {
        PrintToString_MachineType(ret, value);
    }

    #[inline]
    pub unsafe fn Format_ParseRestriction_ref(ret: *mut basic_string<i8>, value: *const ParseRestriction) {
        PrintToString_ParseRestriction(ret, value);
    }

    #[inline]
    pub unsafe fn Format_FunctionId_ref(ret: *mut basic_string<i8>, value: *const Runtime_FunctionId) {
        PrintToString_FunctionId(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Flags_ref(ret: *mut basic_string<i8>, value: *const ScopeInfo_Flags) {
        PrintToString_Flags(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Tagged_HeapObject_ref(ret: *mut basic_string<i8>, value: *const Tagged_HeapObject) {
        PrintToString_Tagged_HeapObject(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Tagged_Number_ref(ret: *mut basic_string<i8>, value: *const Tagged_Number) {
        PrintToString_Tagged_Number(ret, value);
    }

    #[inline]
    pub unsafe fn Format_VariableAllocationInfo_ref(ret: *mut basic_string<i8>, value: *const VariableAllocationInfo) {
        PrintToString_VariableAllocationInfo(ret, value);
    }

    #[inline]
    pub unsafe fn Format_AddressingMode_ref(ret: *mut basic_string<i8>, value: *const AddressingMode) {
        PrintToString_AddressingMode(ret, value);
    }

    #[inline]
    pub unsafe fn Format_ArchOpcode_ref(ret: *mut basic_string<i8>, value: *const ArchOpcode) {
        PrintToString_ArchOpcode(ret, value);
    }

    #[inline]
    pub unsafe fn Format_DeoptimizeParameters_ref(ret: *mut basic_string<i8>, value: *const DeoptimizeParameters) {
        PrintToString_DeoptimizeParameters(ret, value);
    }

    #[inline]
    pub unsafe fn Format_ElementAccess_ref(ret: *mut basic_string<i8>, value: *const ElementAccess) {
        PrintToString_ElementAccess(ret, value);
    }

    #[inline]
    pub unsafe fn Format_FlagsCondition_ref(ret: *mut basic_string<i8>, value: *const FlagsCondition) {
        PrintToString_FlagsCondition(ret, value);
    }

    #[inline]
    pub unsafe fn Format_FlagsMode_ref(ret: *mut basic_string<i8>, value: *const FlagsMode) {
        PrintToString_FlagsMode(ret, value);
    }

    #[inline]
    pub unsafe fn Format_FrameStateInfo_ref(ret: *mut basic_string<i8>, value: *const FrameStateInfo) {
        PrintToString_FrameStateInfo(ret, value);
    }

    #[inline]
    pub unsafe fn Format_IfValueParameters_ref(ret: *mut basic_string<i8>, value: *const IfValueParameters) {
        PrintToString_IfValueParameters(ret, value);
    }

    #[inline]
    pub unsafe fn Format_NumberOperationHint_ref(ret: *mut basic_string<i8>, value: *const NumberOperationHint) {
        PrintToString_NumberOperationHint(ret, value);
    }

    #[inline]
    pub unsafe fn Format_StoreRepresentation_ref(ret: *mut basic_string<i8>, value: *const StoreRepresentation) {
        PrintToString_StoreRepresentation(ret, value);
    }

    #[inline]
    pub unsafe fn Format_WasmTypeCheckConfig_ref(ret: *mut basic_string<i8>, value: *const WasmTypeCheckConfig) {
        PrintToString_WasmTypeCheckConfig(ret, value);
    }

    #[inline]
    pub unsafe fn Format_WriteBarrierKind_ref(ret: *mut basic_string<i8>, value: *const WriteBarrierKind) {
        PrintToString_WriteBarrierKind(ret, value);
    }

    #[inline]
    pub unsafe fn Format_BlockIndex_ref(ret: *mut basic_string<i8>, value: *const BlockIndex) {
        PrintToString_BlockIndex(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Kind_ref(ret: *mut basic_string<i8>, value: *const ComparisonOp_Kind) {
        PrintToString_Kind(ret, value);
    }

    #[inline]
    pub unsafe fn Format_MemoryRepresentation_ref(ret: *mut basic_string<i8>, value: *const MemoryRepresentation) {
        PrintToString_MemoryRepresentation(ret, value);
    }

    #[inline]
    pub unsafe fn Format_OpIndex_ref(ret: *mut basic_string<i8>, value: *const OpIndex) {
        PrintToString_OpIndex(ret, value);
    }

    #[inline]
    pub unsafe fn Format_RegisterRepresentation_ref(ret: *mut basic_string<i8>, value: *const RegisterRepresentation) {
        PrintToString_RegisterRepresentation(ret, value);
    }

    #[inline]
    pub unsafe fn Format_Bytecode_ref(ret: *mut basic_string<i8>, value: *const Bytecode) {
        PrintToString_Bytecode(ret, value);
    }

    #[inline]
    pub unsafe fn Format_OperandScale_ref(ret: *mut basic_string<i8>, value: *const OperandScale) {
        PrintToString_OperandScale(ret, value);
    }

    #[inline]
    pub unsafe fn Format_SourcePosition_ref(ret: *mut basic_string<i8>, value: *const SourcePosition) {
        PrintToString_SourcePosition(ret, value);
    }

    #[inline]
    pub unsafe fn Format_CanonicalTypeIndex_ref(ret: *mut basic_string<i8>, value: *const CanonicalTypeIndex) {
        PrintToString_CanonicalTypeIndex(ret, value);
    }

    #[inline]
    pub unsafe fn Format_IndependentHeapType_ref(ret: *mut basic_string<i8>, value: *const IndependentHeapType) {
        PrintToString_IndependentHeapType(ret, value);
    }

    #[inline]
    pub unsafe fn Format_IndependentValueType_ref(ret: *mut basic_string<i8>, value: *const IndependentValueType) {
        PrintToString_IndependentValueType(ret, value);
    }

    #[inline]
    pub unsafe fn Format_LiftoffRegList_ref(ret: *mut basic_string<i8>, value: *const LiftoffRegList) {
        PrintToString_LiftoffRegList(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_fn_ref_c6b1d(
        ret: *mut basic_string<i8>,
        value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        testing_PrintToString_fn_fn_ref_1230_3025e(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_u32_ref_24445(ret: *mut basic_string<i8>, value: *const u32) {
        PrintToString_u32(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_usize_ref_4e6f3(ret: *mut basic_string<i8>, value: *const usize) {
        PrintToString_usize(ret, value);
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
pub unsafe fn FormatForComparisonFailureMessage_i8_ptr_string(
    ret: *mut basic_string<i8>,
    value: *mut i8,
    p2: *const basic_string<i8>,
) {
    FormatForComparison_i8_ptr_string::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_const_i8_ptr_string(
    ret: *mut basic_string<i8>,
    value: *const i8,
    p2: *const basic_string<i8>,
) {
    FormatForComparison_const_i8_ptr_string::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Foo_ptr_const_void_ptr(
    ret: *mut basic_string<i8>,
    value: *const *mut Foo,
    p2: *const *const rt::c_void,
) {
    internal_FormatForComparison_e6b9b::Format_Foo_ptr_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_642b(
    ret: *mut basic_string<i8>,
    value: *const BasicMember_CompactableGCed_9dbc,
    p2: *const *mut CompactableGCed,
) {
    internal_FormatForComparison_e6b9b::Format_BasicMember_CompactableGCed_9dbc_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_4e03(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    p2: *const *mut rt::c_void,
) {
    internal_FormatForComparison_e6b9b::Format_BasicPersistent_d534_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_2a47(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
    p2: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
) {
    internal_FormatForComparison_e6b9b::Format_BasicPersistent_SubClass_StrongPersistentPolicy_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_c16e(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    p2: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
) {
    internal_FormatForComparison_e6b9b::Format_BasicPersistent_SuperClass_5a92_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_GCInfo_array_GCInfo_array(
    ret: *mut basic_string<i8>,
    value: *const [GCInfo; 0],
    p2: *const [GCInfo; 0],
) {
    internal_FormatForComparison_e6b9b::Format_GCInfo_array_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i64_i64(ret: *mut basic_string<i8>, value: *const i64, p2: *const i64) {
    internal_FormatForComparison_e6b9b::Format_i64_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_array_i8_4_array_i8_4(
    ret: *mut basic_string<i8>,
    value: *const __Cr_array_b7f31<i8, 4>,
    p2: *const __Cr_array_b7f31<i8, 4>,
) {
    internal_FormatForComparison_e6b9b::Format_array_i8_4_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_atomic_usize_u32(
    ret: *mut basic_string<i8>,
    value: *const atomic_usize,
    p2: *const u32,
) {
    internal_FormatForComparison_e6b9b::Format_atomic_usize_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_map_i32_i32_map_i32_i32(
    ret: *mut basic_string<i8>,
    value: *const map_i32_i32,
    p2: *const map_i32_i32,
) {
    internal_FormatForComparison_e6b9b::Format_map_i32_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_optional_i32_i32(
    ret: *mut basic_string<i8>,
    value: *const __Cr_optional_15d95<i32>,
    p2: *const i32,
) {
    internal_FormatForComparison_e6b9b::Format_optional_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_optional_string_nullopt_t(
    ret: *mut basic_string<i8>,
    value: *const optional_string,
    p2: nullopt_t,
) {
    internal_FormatForComparison_e6b9b::Format_optional_string_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_pair_u32_u8_pair_u32_u8(
    ret: *mut basic_string<i8>,
    value: *const pair<u32, u8>,
    p2: *const pair<u32, u8>,
) {
    internal_FormatForComparison_e6b9b::Format_pair_u32_u8_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ae45(
    ret: *mut basic_string<i8>,
    value: *const pair<i32, i32>,
    p2: *const pair<i32, i32>,
) {
    internal_FormatForComparison_e6b9b::Format_pair_VariableAllocationInfo_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_set_i32_set_i32(
    ret: *mut basic_string<i8>,
    value: *const set_i32,
    p2: *const set_i32,
) {
    internal_FormatForComparison_e6b9b::Format_set_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_set_usize_set_usize(
    ret: *mut basic_string<i8>,
    value: *const set_usize,
    p2: *const set_usize,
) {
    internal_FormatForComparison_e6b9b::Format_set_usize_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_set_void_ptr_set_void_ptr(
    ret: *mut basic_string<i8>,
    value: *const set_void_ptr,
    p2: *const set_void_ptr,
) {
    internal_FormatForComparison_e6b9b::Format_set_void_ptr_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_a025(
    ret: *mut basic_string<i8>,
    value: *const shared_ptr<WasmModule, *const WasmModule>,
    p2: *const *mut rt::c_void,
) {
    internal_FormatForComparison_e6b9b::Format_shared_ptr_const_WasmModule_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_unique_ptr_i32_mutrtcvoid(
    ret: *mut basic_string<i8>,
    value: *const unique_ptr_i32,
    p2: *const *mut rt::c_void,
) {
    internal_FormatForComparison_e6b9b::Format_unique_ptr_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_13c6(
    ret: *mut basic_string<i8>,
    value: *const vector_pair_i32_i32,
    p2: *const vector_pair_i32_i32,
) {
    internal_FormatForComparison_e6b9b::Format_vector_pair_i32_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_vector_string_vector_string(
    ret: *mut basic_string<i8>,
    value: *const vector_string,
    p2: *const vector_string,
) {
    internal_FormatForComparison_e6b9b::Format_vector_string_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_vector_u8_vector_u8(
    ret: *mut basic_string<i8>,
    value: *const vector_JsType,
    p2: *const vector_JsType,
) {
    internal_FormatForComparison_e6b9b::Format_vector_u8_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_vector_u32_vector_u32(
    ret: *mut basic_string<i8>,
    value: *const vector_BigO,
    p2: *const vector_BigO,
) {
    internal_FormatForComparison_e6b9b::Format_vector_u32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_vector_u16_vector_u16(
    ret: *mut basic_string<i8>,
    value: *const vector_u16,
    p2: *const vector_u16,
) {
    internal_FormatForComparison_e6b9b::Format_vector_u16_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_1e19(
    ret: *mut basic_string<i8>,
    value: *const vector_SnapshotScopeId,
    p2: *const vector_SnapshotScopeId,
) {
    internal_FormatForComparison_e6b9b::Format_vector_SnapshotScopeId_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_9e73(
    ret: *mut basic_string<i8>,
    value: *const vector_Tagged_Object,
    p2: *const vector_Tagged_Object,
) {
    internal_FormatForComparison_e6b9b::Format_vector_Tagged_Object_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_u64_u64(ret: *mut basic_string<i8>, value: *const u64, p2: *const u64) {
    internal_FormatForComparison_e6b9b::Format_u64_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_SourceLocation_bool(
    ret: *mut basic_string<i8>,
    value: *const SourceLocation,
    p2: *const bool,
) {
    internal_FormatForComparison_e6b9b::Format_SourceLocation_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_AddressRegion_AddressRegion(
    ret: *mut basic_string<i8>,
    value: *const AddressRegion,
    p2: *const AddressRegion,
) {
    internal_FormatForComparison_e6b9b::Format_AddressRegion_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_e184(
    ret: *mut basic_string<i8>,
    value: *const MagicNumbersForDivision<u32>,
    p2: *const MagicNumbersForDivision<u32>,
) {
    internal_FormatForComparison_e6b9b::Format_MagicNumbersForDivision_u32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_cf66(
    ret: *mut basic_string<i8>,
    value: *const MagicNumbersForDivision<usize>,
    p2: *const MagicNumbersForDivision<usize>,
) {
    internal_FormatForComparison_e6b9b::Format_MagicNumbersForDivision_usize_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Time_Time(
    ret: *mut basic_string<i8>,
    value: *const Time,
    p2: *const Time,
) {
    internal_FormatForComparison_e6b9b::Format_Time_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Vector_const_i8_Vector_const_i8(
    ret: *mut basic_string<i8>,
    value: *const base_Vector_d161b<i8>,
    p2: *const base_Vector_d161b<i8>,
) {
    internal_FormatForComparison_e6b9b::Format_Vector_const_i8_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Vector_const_u8_5174(
    ret: *mut basic_string<i8>,
    value: *const base_Vector_d161b<u8>,
    p2: *const UniqueArray<u8, *const u8>,
) {
    internal_FormatForComparison_e6b9b::Format_Vector_const_u8_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_AllocationSpace_AllocationSpace(
    ret: *mut basic_string<i8>,
    value: *const AllocationSpace,
    p2: *const AllocationSpace,
) {
    internal_FormatForComparison_e6b9b::Format_AllocationSpace_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_bdee(
    ret: *mut basic_string<i8>,
    value: *const AtomicMemoryOrder,
    p2: *const AtomicMemoryOrder,
) {
    internal_FormatForComparison_e6b9b::Format_AtomicMemoryOrder_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_BranchHint_BranchHint(
    ret: *mut basic_string<i8>,
    value: *const BranchHint,
    p2: *const BranchHint,
) {
    internal_FormatForComparison_e6b9b::Format_BranchHint_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ElementsKind_ElementsKind(
    ret: *mut basic_string<i8>,
    value: *const ElementsKind,
    p2: *const ElementsKind,
) {
    internal_FormatForComparison_e6b9b::Format_ElementsKind_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ExtendedMapKind_ExtendedMapKind(
    ret: *mut basic_string<i8>,
    value: *const ExtendedMapKind,
    p2: *const ExtendedMapKind,
) {
    internal_FormatForComparison_e6b9b::Format_ExtendedMapKind_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_FlagValue_u32_f64(
    ret: *mut basic_string<i8>,
    value: *const FlagValue<u32>,
    p2: *const f64,
) {
    internal_FormatForComparison_e6b9b::Format_FlagValue_u32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ca34(
    ret: *mut basic_string<i8>,
    value: *const FunctionSyntaxKind,
    p2: *const FunctionSyntaxKind,
) {
    internal_FormatForComparison_e6b9b::Format_FunctionSyntaxKind_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_InstanceType_InstanceType(
    ret: *mut basic_string<i8>,
    value: *const InstanceType,
    p2: *const InstanceType,
) {
    internal_FormatForComparison_e6b9b::Format_InstanceType_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_LanguageMode_LanguageMode(
    ret: *mut basic_string<i8>,
    value: *const LanguageMode,
    p2: *const LanguageMode,
) {
    internal_FormatForComparison_e6b9b::Format_LanguageMode_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_291f(
    ret: *mut basic_string<i8>,
    value: *const MachineRepresentation,
    p2: *const MachineRepresentation,
) {
    internal_FormatForComparison_e6b9b::Format_MachineRepresentation_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_MachineType_MachineType(
    ret: *mut basic_string<i8>,
    value: *const MachineType,
    p2: *const MachineType,
) {
    internal_FormatForComparison_e6b9b::Format_MachineType_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ParseRestriction_05d9(
    ret: *mut basic_string<i8>,
    value: *const ParseRestriction,
    p2: *const ParseRestriction,
) {
    internal_FormatForComparison_e6b9b::Format_ParseRestriction_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_FunctionId_FunctionId(
    ret: *mut basic_string<i8>,
    value: *const Runtime_FunctionId,
    p2: *const Runtime_FunctionId,
) {
    internal_FormatForComparison_e6b9b::Format_FunctionId_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Flags_Flags(
    ret: *mut basic_string<i8>,
    value: *const ScopeInfo_Flags,
    p2: *const ScopeInfo_Flags,
) {
    internal_FormatForComparison_e6b9b::Format_Flags_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_8f32(
    ret: *mut basic_string<i8>,
    value: *const Tagged_HeapObject,
    p2: *const Tagged_HeapObject,
) {
    internal_FormatForComparison_e6b9b::Format_Tagged_HeapObject_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Tagged_Number_Tagged_Smi(
    ret: *mut basic_string<i8>,
    value: *const Tagged_Number,
    p2: *const Tagged_Smi,
) {
    internal_FormatForComparison_e6b9b::Format_Tagged_Number_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_b6cb(
    ret: *mut basic_string<i8>,
    value: *const VariableAllocationInfo,
    p2: *const VariableAllocationInfo,
) {
    internal_FormatForComparison_e6b9b::Format_VariableAllocationInfo_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_AddressingMode_AddressingMode(
    ret: *mut basic_string<i8>,
    value: *const AddressingMode,
    p2: *const AddressingMode,
) {
    internal_FormatForComparison_e6b9b::Format_AddressingMode_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ArchOpcode_ArchOpcode(
    ret: *mut basic_string<i8>,
    value: *const ArchOpcode,
    p2: *const ArchOpcode,
) {
    internal_FormatForComparison_e6b9b::Format_ArchOpcode_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_3e2f(
    ret: *mut basic_string<i8>,
    value: *const DeoptimizeParameters,
    p2: *const DeoptimizeParameters,
) {
    internal_FormatForComparison_e6b9b::Format_DeoptimizeParameters_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ElementAccess_ElementAccess(
    ret: *mut basic_string<i8>,
    value: *const ElementAccess,
    p2: *const ElementAccess,
) {
    internal_FormatForComparison_e6b9b::Format_ElementAccess_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_FlagsCondition_FlagsCondition(
    ret: *mut basic_string<i8>,
    value: *const FlagsCondition,
    p2: *const FlagsCondition,
) {
    internal_FormatForComparison_e6b9b::Format_FlagsCondition_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_FlagsMode_FlagsMode(
    ret: *mut basic_string<i8>,
    value: *const FlagsMode,
    p2: *const FlagsMode,
) {
    internal_FormatForComparison_e6b9b::Format_FlagsMode_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_FrameStateInfo_FrameStateInfo(
    ret: *mut basic_string<i8>,
    value: *const FrameStateInfo,
    p2: *const FrameStateInfo,
) {
    internal_FormatForComparison_e6b9b::Format_FrameStateInfo_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_b8b7(
    ret: *mut basic_string<i8>,
    value: *const IfValueParameters,
    p2: *const IfValueParameters,
) {
    internal_FormatForComparison_e6b9b::Format_IfValueParameters_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_d485(
    ret: *mut basic_string<i8>,
    value: *const NumberOperationHint,
    p2: *const NumberOperationHint,
) {
    internal_FormatForComparison_e6b9b::Format_NumberOperationHint_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_48f6(
    ret: *mut basic_string<i8>,
    value: *const StoreRepresentation,
    p2: *const StoreRepresentation,
) {
    internal_FormatForComparison_e6b9b::Format_StoreRepresentation_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_dcaa(
    ret: *mut basic_string<i8>,
    value: *const WasmTypeCheckConfig,
    p2: *const WasmTypeCheckConfig,
) {
    internal_FormatForComparison_e6b9b::Format_WasmTypeCheckConfig_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_WriteBarrierKind_bf48(
    ret: *mut basic_string<i8>,
    value: *const WriteBarrierKind,
    p2: *const WriteBarrierKind,
) {
    internal_FormatForComparison_e6b9b::Format_WriteBarrierKind_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_BlockIndex_BlockIndex(
    ret: *mut basic_string<i8>,
    value: *const BlockIndex,
    p2: *const BlockIndex,
) {
    internal_FormatForComparison_e6b9b::Format_BlockIndex_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Kind_Kind(
    ret: *mut basic_string<i8>,
    value: *const ComparisonOp_Kind,
    p2: *const ComparisonOp_Kind,
) {
    internal_FormatForComparison_e6b9b::Format_Kind_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_bd9f(
    ret: *mut basic_string<i8>,
    value: *const MemoryRepresentation,
    p2: *const MemoryRepresentation,
) {
    internal_FormatForComparison_e6b9b::Format_MemoryRepresentation_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_OpIndex_OpIndex(
    ret: *mut basic_string<i8>,
    value: *const OpIndex,
    p2: *const OpIndex,
) {
    internal_FormatForComparison_e6b9b::Format_OpIndex_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_1514(
    ret: *mut basic_string<i8>,
    value: *const RegisterRepresentation,
    p2: *const RegisterRepresentation,
) {
    internal_FormatForComparison_e6b9b::Format_RegisterRepresentation_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Bytecode_Bytecode(
    ret: *mut basic_string<i8>,
    value: *const Bytecode,
    p2: *const Bytecode,
) {
    internal_FormatForComparison_e6b9b::Format_Bytecode_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_OperandScale_OperandScale(
    ret: *mut basic_string<i8>,
    value: *const OperandScale,
    p2: *const OperandScale,
) {
    internal_FormatForComparison_e6b9b::Format_OperandScale_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_SourcePosition_SourcePosition(
    ret: *mut basic_string<i8>,
    value: *const SourcePosition,
    p2: *const SourcePosition,
) {
    internal_FormatForComparison_e6b9b::Format_SourcePosition_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_e082(
    ret: *mut basic_string<i8>,
    value: *const CanonicalTypeIndex,
    p2: *const CanonicalTypeIndex,
) {
    internal_FormatForComparison_e6b9b::Format_CanonicalTypeIndex_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_IndependentHeapType_ValueType(
    ret: *mut basic_string<i8>,
    value: *const IndependentHeapType,
    p2: *const ValueType,
) {
    internal_FormatForComparison_e6b9b::Format_IndependentHeapType_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_IndependentValueType_ValueType(
    ret: *mut basic_string<i8>,
    value: *const IndependentValueType,
    p2: *const ValueType,
) {
    internal_FormatForComparison_e6b9b::Format_IndependentValueType_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_LiftoffRegList_LiftoffRegList(
    ret: *mut basic_string<i8>,
    value: *const LiftoffRegList,
    p2: *const LiftoffRegList,
) {
    internal_FormatForComparison_e6b9b::Format_LiftoffRegList_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_fn_fn(
    ret: *mut basic_string<i8>,
    value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    p2: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_fn_ref_c6b1d(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_u32_u32(ret: *mut basic_string<i8>, value: *const u32, p2: *const u32) {
    internal_FormatForComparison_e6b9b::internal_Format_u32_ref_24445(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_usize_usize(
    ret: *mut basic_string<i8>,
    value: *const usize,
    p2: *const usize,
) {
    internal_FormatForComparison_e6b9b::internal_Format_usize_ref_4e6f3(ret, value);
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
pub unsafe fn PrintTo_const_void_ptr(value: *const rt::c_void, os: *mut ostream) {
    PrintWithFallback_const_void_ptr(value, os);
}

pub unsafe fn PrintTo_Foo_ptr(value: *const *mut Foo, os: *mut ostream) { PrintWithFallback_Foo_ptr(value, os); }

pub unsafe fn PrintTo_1a0f(value: *const BasicMember_CompactableGCed_9dbc, os: *mut ostream) {
    PrintWithFallback_f07f(value, os);
}

pub unsafe fn PrintTo_bc12(
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    PrintWithFallback_c7dc(value, os);
}

pub unsafe fn PrintTo_8858(value: *const BasicPersistent<SubClass, StrongPersistentPolicy>, os: *mut ostream) {
    PrintWithFallback_c191(value, os);
}

pub unsafe fn PrintTo_dd75(value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>, os: *mut ostream) {
    PrintWithFallback_e15b(value, os);
}

pub unsafe fn PrintTo_GCInfo_array(value: *const [GCInfo; 0], os: *mut ostream) {
    PrintWithFallback_GCInfo_array(value, os);
}

pub unsafe fn PrintTo_i64(value: i64, os: *mut ostream) { PrintWithFallback_i64(value, os); }

pub unsafe fn PrintTo_i16(value: i16, os: *mut ostream) { PrintWithFallback_i16(value, os); }

pub unsafe fn PrintTo_array_i8_4(value: *const __Cr_array_b7f31<i8, 4>, os: *mut ostream) {
    PrintWithFallback_array_i8_4(value, os);
}

pub unsafe fn PrintTo_atomic_usize(value: *const atomic_usize, os: *mut ostream) {
    PrintWithFallback_atomic_usize(value, os);
}

pub unsafe fn PrintTo_path(value: *const path, os: *mut ostream) { PrintWithFallback_path(value, os); }

pub unsafe fn PrintTo_map_i32_i32(value: *const map_i32_i32, os: *mut ostream) {
    PrintWithFallback_map_i32_i32(value, os);
}

pub unsafe fn PrintTo_map_UseCounterFeature_i32(value: *const map_u32_i32, os: *mut ostream) {
    PrintWithFallback_map_UseCounterFeature_i32(value, os);
}

pub unsafe fn PrintTo_set_i32(value: *const set_i32, os: *mut ostream) { PrintWithFallback_set_i32(value, os); }

pub unsafe fn PrintTo_set_usize(value: *const set_usize, os: *mut ostream) { PrintWithFallback_set_usize(value, os); }

pub unsafe fn PrintTo_set_void_ptr(value: *const set_void_ptr, os: *mut ostream) {
    PrintWithFallback_set_void_ptr(value, os);
}

pub unsafe fn PrintTo_span_const_i32(value: *const __Cr_span_af3c9<i32, *const i32>, os: *mut ostream) {
    PrintWithFallback_span_const_i32(value, os);
}

pub unsafe fn PrintTo_span_i32(value: *const __Cr_span_af3c9<i32>, os: *mut ostream) {
    PrintWithFallback_span_i32(value, os);
}

pub unsafe fn PrintTo_unordered_set_string(value: *const unordered_set_string, os: *mut ostream) {
    PrintWithFallback_unordered_set_string(value, os);
}

pub unsafe fn PrintTo_vector_i32(value: *const vector_i32, os: *mut ostream) {
    PrintWithFallback_vector_i32(value, os);
}

pub unsafe fn PrintTo_vector_pair_i32_i32(value: *const vector_pair_i32_i32, os: *mut ostream) {
    PrintWithFallback_vector_pair_i32_i32(value, os);
}

pub unsafe fn PrintTo_vector_string(value: *const vector_string, os: *mut ostream) {
    PrintWithFallback_vector_string(value, os);
}

pub unsafe fn PrintTo_vector_u8(value: *const vector_JsType, os: *mut ostream) {
    PrintWithFallback_vector_u8(value, os);
}

pub unsafe fn PrintTo_vector_u32(value: *const vector_BigO, os: *mut ostream) {
    PrintWithFallback_vector_u32(value, os);
}

pub unsafe fn PrintTo_vector_u16(value: *const vector_u16, os: *mut ostream) {
    PrintWithFallback_vector_u16(value, os);
}

pub unsafe fn PrintTo_vector_SnapshotScopeId(value: *const vector_SnapshotScopeId, os: *mut ostream) {
    PrintWithFallback_vector_SnapshotScopeId(value, os);
}

pub unsafe fn PrintTo_vector_Tagged_Object(value: *const vector_Tagged_Object, os: *mut ostream) {
    PrintWithFallback_vector_Tagged_Object(value, os);
}

pub unsafe fn PrintTo_u64(value: u64, os: *mut ostream) { PrintWithFallback_u64(value, os); }

pub unsafe fn PrintTo_u16(value: u16, os: *mut ostream) { PrintWithFallback_u16(value, os); }

pub unsafe fn PrintTo_SourceLocation(value: SourceLocation, os: *mut ostream) {
    PrintWithFallback_SourceLocation(value, os);
}

pub unsafe fn PrintTo_AddressRegion(value: AddressRegion, os: *mut ostream) {
    PrintWithFallback_AddressRegion(value, os);
}

pub unsafe fn PrintTo_Flags_Property_u8(value: Flags<u8>, os: *mut ostream) {
    PrintWithFallback_Flags_Property_u8(value, os);
}

pub unsafe fn PrintTo_MagicNumbersForDivision_u32(value: *const MagicNumbersForDivision<u32>, os: *mut ostream) {
    PrintWithFallback_MagicNumbersForDivision_u32(value, os);
}

pub unsafe fn PrintTo_MagicNumbersForDivision_usize(value: *const MagicNumbersForDivision<usize>, os: *mut ostream) {
    PrintWithFallback_MagicNumbersForDivision_usize(value, os);
}

pub unsafe fn PrintTo_StackSlot(value: Stack_StackSlot, os: *mut ostream) { PrintWithFallback_StackSlot(value, os); }

pub unsafe fn PrintTo_SharedFlag(value: StrongAlias<SharedFlagTag, bool>, os: *mut ostream) {
    PrintWithFallback_SharedFlag(value, os);
}

pub unsafe fn PrintTo_Time(value: *const Time, os: *mut ostream) { PrintWithFallback_Time(value, os); }

pub unsafe fn PrintTo_Vector_const_i8(value: *const base_Vector_d161b<i8>, os: *mut ostream) {
    PrintWithFallback_Vector_const_i8(value, os);
}

pub unsafe fn PrintTo_Vector_const_i32(value: *const base_Vector_d161b<i32>, os: *mut ostream) {
    PrintWithFallback_Vector_const_i32(value, os);
}

pub unsafe fn PrintTo_Vector_const_u8(value: *const base_Vector_d161b<u8>, os: *mut ostream) {
    PrintWithFallback_Vector_const_u8(value, os);
}

pub unsafe fn PrintTo_Vector_i32(value: *const base_Vector_02473<i32>, os: *mut ostream) {
    PrintWithFallback_Vector_i32(value, os);
}

pub unsafe fn PrintTo_AllocationSpace(value: AllocationSpace, os: *mut ostream) {
    PrintWithFallback_AllocationSpace(value, os);
}

pub unsafe fn PrintTo_AtomicMemoryOrder(value: AtomicMemoryOrder, os: *mut ostream) {
    PrintWithFallback_AtomicMemoryOrder(value, os);
}

pub unsafe fn PrintTo_BranchHint(value: BranchHint, os: *mut ostream) { PrintWithFallback_BranchHint(value, os); }

pub unsafe fn PrintTo_ElementsKind(value: ElementsKind, os: *mut ostream) { PrintWithFallback_ElementsKind(value, os); }

pub unsafe fn PrintTo_ExtendedMapKind(value: ExtendedMapKind, os: *mut ostream) {
    PrintWithFallback_ExtendedMapKind(value, os);
}

pub unsafe fn PrintTo_ExternalReference(value: ExternalReference, os: *mut ostream) {
    PrintWithFallback_ExternalReference(value, os);
}

pub unsafe fn PrintTo_FlagValue_u32(value: FlagValue<u32>, os: *mut ostream) {
    PrintWithFallback_FlagValue_u32(value, os);
}

pub unsafe fn PrintTo_FunctionSyntaxKind(value: FunctionSyntaxKind, os: *mut ostream) {
    PrintWithFallback_FunctionSyntaxKind(value, os);
}

pub unsafe fn PrintTo_Handle_HeapObject(value: Handle<HeapObject>, os: *mut ostream) {
    PrintWithFallback_Handle_HeapObject(value, os);
}

pub unsafe fn PrintTo_InstanceType(value: InstanceType, os: *mut ostream) { PrintWithFallback_InstanceType(value, os); }

pub unsafe fn PrintTo_LanguageMode(value: LanguageMode, os: *mut ostream) { PrintWithFallback_LanguageMode(value, os); }

pub unsafe fn PrintTo_MachineRepresentation(value: MachineRepresentation, os: *mut ostream) {
    PrintWithFallback_MachineRepresentation(value, os);
}

pub unsafe fn PrintTo_MachineType(value: MachineType, os: *mut ostream) { PrintWithFallback_MachineType(value, os); }

pub unsafe fn PrintTo_ParseRestriction(value: ParseRestriction, os: *mut ostream) {
    PrintWithFallback_ParseRestriction(value, os);
}

pub unsafe fn PrintTo_FunctionId(value: Runtime_FunctionId, os: *mut ostream) {
    PrintWithFallback_FunctionId(value, os);
}

pub unsafe fn PrintTo_Flags(value: ScopeInfo_Flags, os: *mut ostream) { PrintWithFallback_Flags(value, os); }

pub unsafe fn PrintTo_ScopeType(value: ScopeType, os: *mut ostream) { PrintWithFallback_ScopeType(value, os); }

pub unsafe fn PrintTo_Tagged_HeapObject(value: Tagged_HeapObject, os: *mut ostream) {
    PrintWithFallback_Tagged_HeapObject(value, os);
}

pub unsafe fn PrintTo_Tagged_Number(value: Tagged_Number, os: *mut ostream) {
    PrintWithFallback_Tagged_Number(value, os);
}

pub unsafe fn PrintTo_VariableAllocationInfo(value: VariableAllocationInfo, os: *mut ostream) {
    PrintWithFallback_VariableAllocationInfo(value, os);
}

pub unsafe fn PrintTo_AddressingMode(value: *const AddressingMode, os: *mut ostream) {
    PrintWithFallback_AddressingMode(value, os);
}

pub unsafe fn PrintTo_ArchOpcode(value: *const ArchOpcode, os: *mut ostream) {
    PrintWithFallback_ArchOpcode(value, os);
}

pub unsafe fn PrintTo_BasicBlock(value: *const BasicBlock, os: *mut ostream) {
    PrintWithFallback_BasicBlock(value, os);
}

pub unsafe fn PrintTo_DeoptimizeParameters(value: *const DeoptimizeParameters, os: *mut ostream) {
    PrintWithFallback_DeoptimizeParameters(value, os);
}

pub unsafe fn PrintTo_ElementAccess(value: *const ElementAccess, os: *mut ostream) {
    PrintWithFallback_ElementAccess(value, os);
}

pub unsafe fn PrintTo_FieldAccess(value: *const FieldAccess, os: *mut ostream) {
    PrintWithFallback_FieldAccess(value, os);
}

pub unsafe fn PrintTo_FlagsCondition(value: *const FlagsCondition, os: *mut ostream) {
    PrintWithFallback_FlagsCondition(value, os);
}

pub unsafe fn PrintTo_FlagsMode(value: *const FlagsMode, os: *mut ostream) { PrintWithFallback_FlagsMode(value, os); }

pub unsafe fn PrintTo_FrameStateInfo(value: *const FrameStateInfo, os: *mut ostream) {
    PrintWithFallback_FrameStateInfo(value, os);
}

pub unsafe fn PrintTo_IfValueParameters(value: *const IfValueParameters, os: *mut ostream) {
    PrintWithFallback_IfValueParameters(value, os);
}

pub unsafe fn PrintTo_Value(value: IrOpcode_Value, os: *mut ostream) { PrintWithFallback_Value(value, os); }

pub unsafe fn PrintTo_Inputs(value: *const Node_Inputs, os: *mut ostream) { PrintWithFallback_Inputs(value, os); }

pub unsafe fn PrintTo_Uses(value: *const Node_Uses, os: *mut ostream) { PrintWithFallback_Uses(value, os); }

pub unsafe fn PrintTo_NumberOperationHint(value: NumberOperationHint, os: *mut ostream) {
    PrintWithFallback_NumberOperationHint(value, os);
}

pub unsafe fn PrintTo_StoreRepresentation(value: StoreRepresentation, os: *mut ostream) {
    PrintWithFallback_StoreRepresentation(value, os);
}

pub unsafe fn PrintTo_WasmTypeCheckConfig(value: *const WasmTypeCheckConfig, os: *mut ostream) {
    PrintWithFallback_WasmTypeCheckConfig(value, os);
}

pub unsafe fn PrintTo_WriteBarrierKind(value: WriteBarrierKind, os: *mut ostream) {
    PrintWithFallback_WriteBarrierKind(value, os);
}

pub unsafe fn internal_PrintTo_SharedOperator_SharedOperator_ref_ostream_ptr_492_144f8(
    value: *const SharedOperator,
    os: *mut ostream,
) {
    internal_PrintWithFallback_SharedOperator_SharedOperator_ref_ostream_ptr_354_7c559(value, os);
}

pub unsafe fn internal_PrintTo_SharedOperator_SharedOperator_ref_ostream_ptr_492_7ab36(
    value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    os: *mut ostream,
) {
    internal_PrintWithFallback_SharedOperator_SharedOperator_ref_ostream_ptr_354_df8b6(value, os);
}

pub unsafe fn PrintTo_PureOperator(value: *const PureOperator, os: *mut ostream) {
    PrintWithFallback_PureOperator(value, os);
}

pub unsafe fn PrintTo_BinaryOperation(value: BinaryOperation, os: *mut ostream) {
    PrintWithFallback_BinaryOperation(value, os);
}

pub unsafe fn PrintTo_LoadWithToInt64Extension(value: LoadWithToInt64Extension, os: *mut ostream) {
    PrintWithFallback_LoadWithToInt64Extension(value, os);
}

pub unsafe fn PrintTo_MemoryAccess(value: MemoryAccess, os: *mut ostream) { PrintWithFallback_MemoryAccess(value, os); }

pub unsafe fn PrintTo_AddOrSub128(value: *const AddOrSub128, os: *mut ostream) {
    PrintWithFallback_AddOrSub128(value, os);
}

pub unsafe fn PrintTo_BlockIndex(value: BlockIndex, os: *mut ostream) { PrintWithFallback_BlockIndex(value, os); }

pub unsafe fn PrintTo_BoundedLoop(value: *const BoundedLoop, os: *mut ostream) {
    PrintWithFallback_BoundedLoop(value, os);
}

pub unsafe fn PrintTo_BoundedPartialLoop(value: *const BoundedPartialLoop, os: *mut ostream) {
    PrintWithFallback_BoundedPartialLoop(value, os);
}

pub unsafe fn PrintTo_Kind(value: ComparisonOp_Kind, os: *mut ostream) { PrintWithFallback_Kind(value, os); }

pub unsafe fn PrintTo_MemoryRepresentation(value: MemoryRepresentation, os: *mut ostream) {
    PrintWithFallback_MemoryRepresentation(value, os);
}

pub unsafe fn PrintTo_OpIndex(value: OpIndex, os: *mut ostream) { PrintWithFallback_OpIndex(value, os); }

pub unsafe fn PrintTo_OverflowBinopOp(value: *const OverflowBinopOp, os: *mut ostream) {
    PrintWithFallback_OverflowBinopOp(value, os);
}

pub unsafe fn PrintTo_RegisterRepresentation(value: RegisterRepresentation, os: *mut ostream) {
    PrintWithFallback_RegisterRepresentation(value, os);
}

pub unsafe fn PrintTo_Type(value: *const Type, os: *mut ostream) { PrintWithFallback_Type(value, os); }

pub unsafe fn PrintTo_Bytecode(value: *const Bytecode, os: *mut ostream) { PrintWithFallback_Bytecode(value, os); }

pub unsafe fn PrintTo_OperandScale(value: *const OperandScale, os: *mut ostream) {
    PrintWithFallback_OperandScale(value, os);
}

pub unsafe fn PrintTo_BitMask_u32_16(value: *const BitMask<u32, 16>, os: *mut ostream) {
    PrintWithFallback_BitMask_u32_16(value, os);
}

pub unsafe fn PrintTo_BitMask_usize_8_3(value: *const BitMask_usize_8_3, os: *mut ostream) {
    PrintWithFallback_BitMask_usize_8_3(value, os);
}

pub unsafe fn PrintTo_SourcePosition(value: *const SourcePosition, os: *mut ostream) {
    PrintWithFallback_SourcePosition(value, os);
}

pub unsafe fn PrintTo_AddressType(value: AddressType, os: *mut ostream) { PrintWithFallback_AddressType(value, os); }

pub unsafe fn PrintTo_CanonicalTypeIndex(value: CanonicalTypeIndex, os: *mut ostream) {
    PrintWithFallback_CanonicalTypeIndex(value, os);
}

pub unsafe fn PrintTo_IndependentHeapType(value: IndependentHeapType, os: *mut ostream) {
    PrintWithFallback_IndependentHeapType(value, os);
}

pub unsafe fn PrintTo_IndependentValueType(value: IndependentValueType, os: *mut ostream) {
    PrintWithFallback_IndependentValueType(value, os);
}

pub unsafe fn PrintTo_LiftoffRegList(value: LiftoffRegList, os: *mut ostream) {
    PrintWithFallback_LiftoffRegList(value, os);
}

pub unsafe fn PrintTo_ValueType(value: ValueType, os: *mut ostream) { PrintWithFallback_ValueType(value, os); }

pub unsafe fn PrintTo_fn(value: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) {
    PrintWithFallback_fn(value, os);
}

pub unsafe fn PrintTo_u32(value: *const u32, os: *mut ostream) { PrintWithFallback_u32(value, os); }

pub unsafe fn PrintTo_usize(value: *const usize, os: *mut ostream) { PrintWithFallback_usize(value, os); }

// Overload for C arrays.  Multi-dimensional arrays are printed
// properly.

/// Prints the given number of elements in an array, without printing
/// the curly braces.
pub unsafe fn PrintRawArrayTo_u32(a: *const u32, count: usize, os: *mut ostream) {
    crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_u32(*a.add(0), os);
    let mut i: usize = 1;
    while i != count {
        op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_u32(
            *a.add(i),
            os,
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn PrintSmartPointer_const_WasmModule_132a(
    ptr: *const shared_ptr<WasmModule, *const WasmModule>,
    os: *mut ostream,
    p3: i32,
) {
    if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<WasmModule>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                (*ptr).get() as *const rt::c_void,
            ),
            c", value = ".as_ptr(),
        );
        internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<WasmModule>((*ptr).op_deref(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintSmartPointer_i32_unique_ptr_i32_void(ptr: *const unique_ptr_i32, os: *mut ostream, p3: i32) {
    if op_eq::<i32, __Cr_default_delete_b7b17<i32>>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                (*ptr).get() as *const rt::c_void,
            ),
            c", value = ".as_ptr(),
        );
        internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77(*(*ptr).op_deref(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintTo_i32_default_delete_i32(ptr: *const unique_ptr_i32, os: *mut ostream) {
    PrintSmartPointer_i32_unique_ptr_i32_void(ptr, os, 0);
}

pub unsafe fn PrintTo_const_WasmModule(ptr: *const shared_ptr<WasmModule, *const WasmModule>, os: *mut ostream) {
    PrintSmartPointer_const_WasmModule_132a(ptr, os, 0);
}

pub unsafe fn PrintTupleTo_tuple_bool_bool_1(
    t: *const tuple_bool_bool,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::Print_bool_ref(*get_0_bool_bool_1094(t), os);
}

pub unsafe fn PrintTupleTo_tuple_bool_bool_2(
    t: *const tuple_bool_bool,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_bool_bool_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_bool_ref(*get_1_bool_bool_1094(t), os);
}

pub unsafe fn PrintTupleTo_tuple_f64_1(
    t: *const __Cr_tuple_39ed7<f64>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::Print_f64_ref(*__Cr_get_T_1094_2d401::<f64>(t), os);
}

pub unsafe fn PrintTupleTo_tuple_i32_TestCaseData_1(
    t: *const tuple_i32_TestCaseData,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77(*get_0_i32_TestCaseData(t), os);
}

pub unsafe fn PrintTupleTo_tuple_i32_TestCaseData_2(
    t: *const tuple_i32_TestCaseData,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_i32_TestCaseData_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<TestCaseData>(get_1_i32_TestCaseData(t), os);
}

pub unsafe fn PrintTupleTo_2efe(t: *const tuple_122e, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_b2489::<IdleTask, __Cr_default_delete_b7b17<IdleTask>>(
        get_0_a7ce(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_1704(t: *const tuple_122e, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_2efe(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    UniversalPrinter_SourceLocation_ref::Print(get_1_7693(t), os);
}

pub unsafe fn PrintTupleTo_3b8f(t: *const tuple_unique_ptr_Task_e724, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_b2489::<Task, __Cr_default_delete_b7b17<Task>>(
        get_0_7da7(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_c54a(t: *const tuple_unique_ptr_Task_e724, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_3b8f(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    UniversalPrinter_SourceLocation_ref::Print(get_1_7997(t), os);
}

pub unsafe fn PrintTupleTo_285b(t: *const tuple_unique_ptr_Task_cb6d, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_b2489::<Task, __Cr_default_delete_b7b17<Task>>(
        get_0_93c3(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_fe01(t: *const tuple_unique_ptr_Task_cb6d, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_285b(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_f64_ref(*get_1_6615(t), os);
}

pub unsafe fn PrintTupleTo_1179(t: *const tuple_unique_ptr_Task_cb6d, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_fe01(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    UniversalPrinter_SourceLocation_ref::Print(get_2_2714(t), os);
}

pub unsafe fn PrintTupleTo_tuple_usize_1(
    t: *const __Cr_tuple_39ed7<usize>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_usize_ref_ostream_ptr_67c53(*__Cr_get_T_1094_2d401::<usize>(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Isolate_ptr_u32_1(
    t: *const tuple_Isolate_ptr_u32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Isolate>(*get_0_Isolate_ptr_u32(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Isolate_ptr_u32_2(
    t: *const tuple_Isolate_ptr_u32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_Isolate_ptr_u32_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_u32_ref_ostream_ptr_ff024(*get_1_Isolate_ptr_u32(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Isolate_ptr_Local_Object_1(
    t: *const tuple_Isolate_ptr_Local_Object,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Isolate>(
        *get_0_Isolate_ptr_Local_Object(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_tuple_Isolate_ptr_Local_Object_2(
    t: *const tuple_Isolate_ptr_Local_Object,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_Isolate_ptr_Local_Object_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<Local<Object>>(
        get_1_Isolate_ptr_Local_Object(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_404b(t: *const tuple_Isolate_ptr_8b82, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Isolate>(*get_0_Isolate_ptr_9114(t), os);
}

pub unsafe fn PrintTupleTo_1e95(t: *const tuple_Isolate_ptr_8b82, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_404b(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<Local<SharedArrayBuffer>>(
        get_1_Isolate_ptr_cf86(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_3b30(t: *const tuple_d5eb, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::Print_MachineRepresentation_ref(*get_0_1598(t), os);
}

pub unsafe fn PrintTupleTo_c72c(t: *const tuple_d5eb, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_3b30(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_tuple_016c_ref(get_1_f588(t), os);
}

pub unsafe fn PrintTupleTo_5480(t: *const tuple_ce01, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::Print_MachineRepresentation_ref(*get_0_9277(t), os);
}

pub unsafe fn PrintTupleTo_3b0b(t: *const tuple_ce01, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_5480(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_MachineType_ref(*get_1_e0c7(t), os);
}

pub unsafe fn PrintTupleTo_a226(t: *const tuple_016c, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::Print_MachineRepresentation_ref(*get_0_e22a(t), os);
}

pub unsafe fn PrintTupleTo_6c89(t: *const tuple_016c, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_a226(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_WriteBarrierKind_ref(*get_1_f146(t), os);
}

pub unsafe fn PrintTupleTo_tuple_ParameterType_i32_1(
    t: *const tuple_ParameterType_i32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<ParameterType>(
        get_0_ParameterType_i32(t),
        os,
    );
}

pub unsafe fn PrintTupleTo_tuple_ParameterType_i32_2(
    t: *const tuple_ParameterType_i32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_ParameterType_i32_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77(*get_1_ParameterType_i32(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Node_ptr_Node_ptr_u32_1(
    t: *const tuple_Node_ptr_Node_ptr_u32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_0_Node_ptr_Node_ptr_u32(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Node_ptr_Node_ptr_u32_2(
    t: *const tuple_Node_ptr_Node_ptr_u32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_Node_ptr_Node_ptr_u32_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_1_Node_ptr_Node_ptr_u32(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Node_ptr_Node_ptr_u32_3(
    t: *const tuple_Node_ptr_Node_ptr_u32,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_Node_ptr_Node_ptr_u32_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_u32_ref_ostream_ptr_ff024(*get_2_Node_ptr_Node_ptr_u32(t), os);
}

pub unsafe fn PrintTupleTo_d0c0(t: *const tuple_Node_ptr_458a, p2: integral_constant<usize>, os: *mut ostream) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_0_Node_ptr_7fec(t), os);
}

pub unsafe fn PrintTupleTo_2914(t: *const tuple_Node_ptr_458a, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_d0c0(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_1_Node_ptr_9774(t), os);
}

pub unsafe fn PrintTupleTo_1c8b(t: *const tuple_Node_ptr_458a, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_2914(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_2_Node_ptr_6f47(t), os);
}

pub unsafe fn PrintTupleTo_d5c5(t: *const tuple_Node_ptr_458a, p2: integral_constant<usize>, os: *mut ostream) {
    PrintTupleTo_1c8b(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_3_Node_ptr_02ea(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Node_ptr_Node_ptr_1(
    t: *const tuple_Node_ptr_Node_ptr,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_0_Node_ptr_Node_ptr(t), os);
}

pub unsafe fn PrintTupleTo_tuple_Node_ptr_Node_ptr_2(
    t: *const tuple_Node_ptr_Node_ptr,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_Node_ptr_Node_ptr_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<Node>(*get_1_Node_ptr_Node_ptr(t), os);
}

pub unsafe fn PrintTupleTo_818e(
    t: *const tuple_ValueType_bool_SharedFlag,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::Print_ValueType_ref(*get_0_ValueType_bool_SharedFlag(t), os);
}

pub unsafe fn PrintTupleTo_ad92(
    t: *const tuple_ValueType_bool_SharedFlag,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_818e(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_bool_ref(*get_1_ValueType_bool_SharedFlag(t), os);
}

pub unsafe fn PrintTupleTo_3d94(
    t: *const tuple_ValueType_bool_SharedFlag,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_ad92(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_SharedFlag_ref(*get_2_ValueType_bool_SharedFlag(t), os);
}

pub unsafe fn PrintTupleTo_tuple_ValueType_SharedFlag_1(
    t: *const tuple_ValueType_SharedFlag,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::Print_ValueType_ref(*get_0_ValueType_SharedFlag(t), os);
}

pub unsafe fn PrintTupleTo_tuple_ValueType_SharedFlag_2(
    t: *const tuple_ValueType_SharedFlag,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    PrintTupleTo_tuple_ValueType_SharedFlag_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_SharedFlag_ref(*get_1_ValueType_SharedFlag(t), os);
}

pub unsafe fn PrintTo(t: *const __Cr_tuple_ae173, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_bool_bool(t: *const tuple_bool_bool, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_bool_bool_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_f64(t: *const __Cr_tuple_39ed7<f64>, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_f64_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_i32_TestCaseData(t: *const tuple_i32_TestCaseData, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_i32_TestCaseData_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_95c8(t: *const tuple_122e, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_1704(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_unique_ptr_Task_95b1(t: *const tuple_unique_ptr_Task_e724, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_c54a(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_unique_ptr_Task_c1fc(t: *const tuple_unique_ptr_Task_cb6d, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_1179(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_usize_tuple_usize_ref(t: *const __Cr_tuple_39ed7<usize>, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_usize_1(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_Isolate_ptr_u32(t: *const tuple_Isolate_ptr_u32, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_Isolate_ptr_u32_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_Isolate_ptr_Local_Object(t: *const tuple_Isolate_ptr_Local_Object, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_Isolate_ptr_Local_Object_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_Isolate_ptr_7fa6(t: *const tuple_Isolate_ptr_8b82, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_1e95(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_fecb(t: *const tuple_d5eb, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_c72c(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_5929(t: *const tuple_ce01, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_3b0b(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_7778(t: *const tuple_016c, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_6c89(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_ParameterType_i32(t: *const tuple_ParameterType_i32, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_ParameterType_i32_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_Node_ptr_Node_ptr_u32(t: *const tuple_Node_ptr_Node_ptr_u32, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_Node_ptr_Node_ptr_u32_3(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_Node_ptr_4bac(t: *const tuple_Node_ptr_458a, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_d5c5(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_Node_ptr_Node_ptr(t: *const tuple_Node_ptr_Node_ptr, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_Node_ptr_Node_ptr_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_ValueType_bool_SharedFlag(t: *const tuple_ValueType_bool_SharedFlag, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_3d94(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintTo_ValueType_SharedFlag(t: *const tuple_ValueType_SharedFlag, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintTupleTo_tuple_ValueType_SharedFlag_2(t, rt::zeroed!(integral_constant<usize>), os);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

/// Overload for std::pair.
pub unsafe fn PrintTo_const_UseCounterFeature_i32(value: *const pair<u32, i32>, os: *mut ostream) {
    op_shl_char_traits_i8(os, b'(' as i8);
    // We cannot use UniversalPrint(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_37247((*value).first, os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77((*value).second, os);
    op_shl_char_traits_i8(os, b')' as i8);
}

pub unsafe fn PrintTo_u32_u8(value: *const pair<u32, u8>, os: *mut ostream) {
    op_shl_char_traits_i8(os, b'(' as i8);
    // We cannot use UniversalPrint(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    internal_UniversalPrinter_13655::internal_Print_u32_ref_ostream_ptr_ff024((*value).first, os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::Print_u8_ref((*value).second, os);
    op_shl_char_traits_i8(os, b')' as i8);
}

pub unsafe fn PrintTo_VariableAllocationInfo_i32(value: *const pair<i32, i32>, os: *mut ostream) {
    op_shl_char_traits_i8(os, b'(' as i8);
    // We cannot use UniversalPrint(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    internal_UniversalPrinter_13655::Print_VariableAllocationInfo_ref((*value).first, os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77((*value).second, os);
    op_shl_char_traits_i8(os, b')' as i8);
}

impl internal_UniversalPrinter_13655 {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn internal_Print_i8_ptr_ref_ostream_ptr_3ce65(value: *mut i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_i8_ptr(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_i8_ptr_ref_ostream_ptr_4e2dd(value: *const i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::third_party::googletest::src::googletest::src::gtest_printers::PrintTo_i8_ptr(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_u8_ptr_ref_ostream_ptr_3e4b1(value: *const u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_u8_ptr_ostream_ptr_fe65d(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_void_ptr_ref_ostream_ptr_10612(value: *const rt::c_void, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_const_void_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_Foo_ptr_ref(value: *const *mut Foo, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Foo_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicMember_CompactableGCed_9dbc_ref(
        value: *const BasicMember_CompactableGCed_9dbc,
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
        PrintTo_1a0f(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicPersistent_d534_ref(
        value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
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
        PrintTo_bc12(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicPersistent_SubClass_StrongPersistentPolicy_ref(
        value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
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
        PrintTo_8858(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicPersistent_SuperClass_5a92_ref(
        value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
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
        PrintTo_dd75(value, os);
    }

    #[inline]
    pub unsafe fn Print_GCInfo_array_ref(value: *const [GCInfo; 0], os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_GCInfo_array(value, os);
    }

    #[inline]
    pub unsafe fn Print_i64_ref(value: i64, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_i64(value, os);
    }

    #[inline]
    pub unsafe fn Print_i16_ref(value: i16, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_i16(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_i8_ref_ostream_ptr_e75bd(value: i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::third_party::googletest::src::googletest::src::gtest_printers::PrintTo(value, os);
    }

    #[inline]
    pub unsafe fn Print_array_i8_4_ref(value: *const __Cr_array_b7f31<i8, 4>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_array_i8_4(value, os);
    }

    #[inline]
    pub unsafe fn Print_atomic_usize_ref(value: *const atomic_usize, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_atomic_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_path_ref(value: *const path, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_path(value, os);
    }

    #[inline]
    pub unsafe fn Print_map_i32_i32_ref(value: *const map_i32_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_map_i32_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_map_UseCounterFeature_i32_ref(value: *const map_u32_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_map_UseCounterFeature_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_pair_const_UseCounterFeature_i32_ref(value: *const pair<u32, i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_const_UseCounterFeature_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_pair_u32_u8_ref(value: *const pair<u32, u8>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_u32_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_pair_VariableAllocationInfo_i32_ref(value: *const pair<i32, i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_VariableAllocationInfo_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_set_i32_ref(value: *const set_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_set_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_set_usize_ref(value: *const set_usize, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_set_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_set_void_ptr_ref(value: *const set_void_ptr, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_set_void_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_shared_ptr_const_WasmModule_ref(
        value: *const shared_ptr<WasmModule, *const WasmModule>,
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
        PrintTo_const_WasmModule(value, os);
    }

    #[inline]
    pub unsafe fn Print_span_const_i32_ref(value: *const __Cr_span_af3c9<i32, *const i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_span_const_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_span_i32_ref(value: *const __Cr_span_af3c9<i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_span_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_string_view_ref(value: basic_string_view<i8, char_traits_i8>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_string_view(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ref(value: *const __Cr_tuple_ae173, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_bool_bool_ref(value: *const tuple_bool_bool, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_bool_bool(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_f64_ref(value: *const __Cr_tuple_39ed7<f64>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_f64(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_i32_TestCaseData_ref(value: *const tuple_i32_TestCaseData, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_i32_TestCaseData(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_122e_ref(value: *const tuple_122e, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_95c8(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_unique_ptr_Task_e724_ref(value: *const tuple_unique_ptr_Task_e724, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_unique_ptr_Task_95b1(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_unique_ptr_Task_cb6d_ref(value: *const tuple_unique_ptr_Task_cb6d, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_unique_ptr_Task_c1fc(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_usize_ref(value: *const __Cr_tuple_39ed7<usize>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_usize_tuple_usize_ref(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_Isolate_ptr_u32_ref(value: *const tuple_Isolate_ptr_u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Isolate_ptr_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_Isolate_ptr_Local_Object_ref(
        value: *const tuple_Isolate_ptr_Local_Object,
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
        PrintTo_Isolate_ptr_Local_Object(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_Isolate_ptr_8b82_ref(value: *const tuple_Isolate_ptr_8b82, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Isolate_ptr_7fa6(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_d5eb_ref(value: *const tuple_d5eb, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_fecb(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ce01_ref(value: *const tuple_ce01, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_5929(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_016c_ref(value: *const tuple_016c, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_7778(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ParameterType_i32_ref(value: *const tuple_ParameterType_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ParameterType_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_Node_ptr_Node_ptr_u32_ref(value: *const tuple_Node_ptr_Node_ptr_u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Node_ptr_Node_ptr_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_Node_ptr_458a_ref(value: *const tuple_Node_ptr_458a, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Node_ptr_4bac(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_Node_ptr_Node_ptr_ref(value: *const tuple_Node_ptr_Node_ptr, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Node_ptr_Node_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ValueType_bool_SharedFlag_ref(
        value: *const tuple_ValueType_bool_SharedFlag,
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
        PrintTo_ValueType_bool_SharedFlag(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ValueType_SharedFlag_ref(value: *const tuple_ValueType_SharedFlag, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ValueType_SharedFlag(value, os);
    }

    #[inline]
    pub unsafe fn Print_unique_ptr_i32_ref(value: *const unique_ptr_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_i32_default_delete_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_unordered_set_string_ref(value: *const unordered_set_string, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_unordered_set_string(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_i32_ref(value: *const vector_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_pair_i32_i32_ref(value: *const vector_pair_i32_i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_pair_i32_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_string_ref(value: *const vector_string, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_string(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_u8_ref(value: *const vector_JsType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_u32_ref(value: *const vector_BigO, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_u16_ref(value: *const vector_u16, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_u16(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_SnapshotScopeId_ref(value: *const vector_SnapshotScopeId, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_SnapshotScopeId(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_Tagged_Object_ref(value: *const vector_Tagged_Object, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_vector_Tagged_Object(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_u8_ptr_ref_ostream_ptr_71875(value: *mut u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_u8_ptr_ostream_ptr_d578b(value, os);
    }

    #[inline]
    pub unsafe fn Print_u8_ref(value: u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_u8_ostream_ptr_f6d5c(value, os);
    }

    #[inline]
    pub unsafe fn Print_u64_ref(value: u64, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_u64(value, os);
    }

    #[inline]
    pub unsafe fn Print_u16_ref(value: u16, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_u16(value, os);
    }

    #[inline]
    pub unsafe fn Print_SourceLocation_ref(value: SourceLocation, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_SourceLocation(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddressRegion_ref(value: AddressRegion, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_AddressRegion(value, os);
    }

    #[inline]
    pub unsafe fn Print_Flags_Property_u8_ref(value: Flags<u8>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Flags_Property_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_MagicNumbersForDivision_u32_ref(value: *const MagicNumbersForDivision<u32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_MagicNumbersForDivision_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_MagicNumbersForDivision_usize_ref(
        value: *const MagicNumbersForDivision<usize>,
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
        PrintTo_MagicNumbersForDivision_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_StackSlot_ref(value: Stack_StackSlot, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_StackSlot(value, os);
    }

    #[inline]
    pub unsafe fn Print_SharedFlag_ref(value: StrongAlias<SharedFlagTag, bool>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_SharedFlag(value, os);
    }

    #[inline]
    pub unsafe fn Print_Time_ref(value: *const Time, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Time(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_const_i8_ref(value: *const base_Vector_d161b<i8>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Vector_const_i8(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_const_i32_ref(value: *const base_Vector_d161b<i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Vector_const_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_const_u8_ref(value: *const base_Vector_d161b<u8>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Vector_const_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_i32_ref(value: *const base_Vector_02473<i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Vector_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_AllocationSpace_ref(value: AllocationSpace, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_AllocationSpace(value, os);
    }

    #[inline]
    pub unsafe fn Print_AtomicMemoryOrder_ref(value: AtomicMemoryOrder, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_AtomicMemoryOrder(value, os);
    }

    #[inline]
    pub unsafe fn Print_BranchHint_ref(value: BranchHint, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BranchHint(value, os);
    }

    #[inline]
    pub unsafe fn Print_ElementsKind_ref(value: ElementsKind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ElementsKind(value, os);
    }

    #[inline]
    pub unsafe fn Print_ExtendedMapKind_ref(value: ExtendedMapKind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ExtendedMapKind(value, os);
    }

    #[inline]
    pub unsafe fn Print_ExternalReference_ref(value: ExternalReference, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ExternalReference(value, os);
    }

    #[inline]
    pub unsafe fn Print_FlagValue_u32_ref(value: FlagValue<u32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FlagValue_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_FunctionSyntaxKind_ref(value: FunctionSyntaxKind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FunctionSyntaxKind(value, os);
    }

    #[inline]
    pub unsafe fn Print_Handle_HeapObject_ref(value: Handle<HeapObject>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Handle_HeapObject(value, os);
    }

    #[inline]
    pub unsafe fn Print_InstanceType_ref(value: InstanceType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_InstanceType(value, os);
    }

    #[inline]
    pub unsafe fn Print_LanguageMode_ref(value: LanguageMode, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_LanguageMode(value, os);
    }

    #[inline]
    pub unsafe fn Print_MachineRepresentation_ref(value: MachineRepresentation, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_MachineRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_MachineType_ref(value: MachineType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_MachineType(value, os);
    }

    #[inline]
    pub unsafe fn Print_ParseRestriction_ref(value: ParseRestriction, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ParseRestriction(value, os);
    }

    #[inline]
    pub unsafe fn Print_FunctionId_ref(value: Runtime_FunctionId, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FunctionId(value, os);
    }

    #[inline]
    pub unsafe fn Print_Flags_ref(value: ScopeInfo_Flags, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Flags(value, os);
    }

    #[inline]
    pub unsafe fn Print_ScopeType_ref(value: ScopeType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ScopeType(value, os);
    }

    #[inline]
    pub unsafe fn Print_Tagged_HeapObject_ref(value: Tagged_HeapObject, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Tagged_HeapObject(value, os);
    }

    #[inline]
    pub unsafe fn Print_Tagged_Object_ref(value: Tagged_Object, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Tagged_Object(value, os);
    }

    #[inline]
    pub unsafe fn Print_Tagged_Smi_ref(value: Tagged_Smi, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::test_::unittests::test_utils::PrintTo(value, os);
    }

    #[inline]
    pub unsafe fn Print_Tagged_Number_ref(value: Tagged_Number, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Tagged_Number(value, os);
    }

    #[inline]
    pub unsafe fn Print_VariableAllocationInfo_ref(value: VariableAllocationInfo, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_VariableAllocationInfo(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddressingMode_ref(value: *const AddressingMode, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_AddressingMode(value, os);
    }

    #[inline]
    pub unsafe fn Print_ArchOpcode_ref(value: *const ArchOpcode, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ArchOpcode(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicBlock_ref(value: *const BasicBlock, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BasicBlock(value, os);
    }

    #[inline]
    pub unsafe fn Print_DeoptimizeParameters_ref(value: *const DeoptimizeParameters, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_DeoptimizeParameters(value, os);
    }

    #[inline]
    pub unsafe fn Print_ElementAccess_ref(value: *const ElementAccess, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ElementAccess(value, os);
    }

    #[inline]
    pub unsafe fn Print_FieldAccess_ref(value: *const FieldAccess, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FieldAccess(value, os);
    }

    #[inline]
    pub unsafe fn Print_FlagsCondition_ref(value: *const FlagsCondition, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FlagsCondition(value, os);
    }

    #[inline]
    pub unsafe fn Print_FlagsMode_ref(value: *const FlagsMode, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FlagsMode(value, os);
    }

    #[inline]
    pub unsafe fn Print_FrameStateInfo_ref(value: *const FrameStateInfo, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_FrameStateInfo(value, os);
    }

    #[inline]
    pub unsafe fn Print_IfValueParameters_ref(value: *const IfValueParameters, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_IfValueParameters(value, os);
    }

    #[inline]
    pub unsafe fn Print_Value_ref(value: IrOpcode_Value, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Value(value, os);
    }

    #[inline]
    pub unsafe fn Print_Inputs_ref(value: *const Node_Inputs, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Inputs(value, os);
    }

    #[inline]
    pub unsafe fn Print_Uses_ref(value: *const Node_Uses, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Uses(value, os);
    }

    #[inline]
    pub unsafe fn Print_NumberOperationHint_ref(value: NumberOperationHint, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_NumberOperationHint(value, os);
    }

    #[inline]
    pub unsafe fn Print_StoreRepresentation_ref(value: StoreRepresentation, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_StoreRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_WasmTypeCheckConfig_ref(value: *const WasmTypeCheckConfig, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_WasmTypeCheckConfig(value, os);
    }

    #[inline]
    pub unsafe fn Print_WriteBarrierKind_ref(value: WriteBarrierKind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_WriteBarrierKind(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_SharedOperator_ref_ostream_ptr_0c328(value: *const SharedOperator, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_SharedOperator_SharedOperator_ref_ostream_ptr_492_144f8(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_SharedOperator_ref_ostream_ptr_c3a7a(
        value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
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
        internal_PrintTo_SharedOperator_SharedOperator_ref_ostream_ptr_492_7ab36(value, os);
    }

    #[inline]
    pub unsafe fn Print_PureOperator_ref(value: *const PureOperator, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_PureOperator(value, os);
    }

    #[inline]
    pub unsafe fn Print_BinaryOperation_ref(value: BinaryOperation, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BinaryOperation(value, os);
    }

    #[inline]
    pub unsafe fn Print_LoadWithToInt64Extension_ref(value: LoadWithToInt64Extension, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_LoadWithToInt64Extension(value, os);
    }

    #[inline]
    pub unsafe fn Print_MemoryAccess_ref(value: MemoryAccess, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_MemoryAccess(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddOrSub128_ref(value: *const AddOrSub128, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_AddOrSub128(value, os);
    }

    #[inline]
    pub unsafe fn Print_BlockIndex_ref(value: BlockIndex, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BlockIndex(value, os);
    }

    #[inline]
    pub unsafe fn Print_BoundedLoop_ref(value: *const BoundedLoop, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BoundedLoop(value, os);
    }

    #[inline]
    pub unsafe fn Print_BoundedPartialLoop_ref(value: *const BoundedPartialLoop, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BoundedPartialLoop(value, os);
    }

    #[inline]
    pub unsafe fn Print_Kind_ref(value: ComparisonOp_Kind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Kind(value, os);
    }

    #[inline]
    pub unsafe fn Print_MemoryRepresentation_ref(value: MemoryRepresentation, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_MemoryRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_OpIndex_ref(value: OpIndex, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_OpIndex(value, os);
    }

    #[inline]
    pub unsafe fn Print_OverflowBinopOp_ref(value: *const OverflowBinopOp, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_OverflowBinopOp(value, os);
    }

    #[inline]
    pub unsafe fn Print_RegisterRepresentation_ref(value: RegisterRepresentation, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_RegisterRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_Type_ref(value: *const Type, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Type(value, os);
    }

    #[inline]
    pub unsafe fn Print_Bytecode_ref(value: *const Bytecode, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Bytecode(value, os);
    }

    #[inline]
    pub unsafe fn Print_OperandScale_ref(value: *const OperandScale, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_OperandScale(value, os);
    }

    #[inline]
    pub unsafe fn Print_BitMask_u32_16_ref(value: *const BitMask<u32, 16>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BitMask_u32_16(value, os);
    }

    #[inline]
    pub unsafe fn Print_BitMask_usize_8_3_ref(value: *const BitMask_usize_8_3, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_BitMask_usize_8_3(value, os);
    }

    #[inline]
    pub unsafe fn Print_SourcePosition_ref(value: *const SourcePosition, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_SourcePosition(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddressType_ref(value: AddressType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_AddressType(value, os);
    }

    #[inline]
    pub unsafe fn Print_CanonicalTypeIndex_ref(value: CanonicalTypeIndex, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_CanonicalTypeIndex(value, os);
    }

    #[inline]
    pub unsafe fn Print_IndependentHeapType_ref(value: IndependentHeapType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_IndependentHeapType(value, os);
    }

    #[inline]
    pub unsafe fn Print_IndependentValueType_ref(value: IndependentValueType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_IndependentValueType(value, os);
    }

    #[inline]
    pub unsafe fn Print_LiftoffRegList_ref(value: LiftoffRegList, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_LiftoffRegList(value, os);
    }

    #[inline]
    pub unsafe fn Print_ValueType_ref(value: ValueType, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ValueType(value, os);
    }

    #[inline]
    pub unsafe fn Print_Status_ref(value: *const Status, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        crate::third_party::inspector_protocol::crdtp::status_test_support::PrintTo(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_fn_ref_ostream_ptr_9d4c3(value: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_fn(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_u32_ref_ostream_ptr_bda41(value: *const u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_u32(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_usize_ref_ostream_ptr_80f0d(value: *const usize, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_usize(value, os);
    }
}

impl internal_UniversalPrinter_b752d<__Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn Print_optional_i32_ref(value: *const __Cr_optional_15d95<i32>, os: *mut ostream) {
        if !(*value).__Cr_to_bool_const_b2e93() {
            UniversalPrint_nullopt_t(nullopt, os);
        } else {
            op_shl_char_traits_i8(os, b'(' as i8);
            internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(value),
                os,
            );
            op_shl_char_traits_i8(os, b')' as i8);
        }
    }
}

impl internal_UniversalPrinter_b752d<optional_string> {
    #[inline]
    pub unsafe fn Print_optional_string_ref(value: *const optional_string, os: *mut ostream) {
        if !optional_string::__Cr_to_bool_const_a5a8d(value) {
            UniversalPrint_nullopt_t(nullopt, os);
        } else {
            op_shl_char_traits_i8(os, b'(' as i8);
            UniversalPrint_string(optional_string::__Cr_op_deref_const_09ebd(value), os);
            op_shl_char_traits_i8(os, b')' as i8);
        }
    }
}

impl internal_UniversalPrinter_b752d<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn Print_optional_usize_ref(value: *const __Cr_optional_15d95<usize>, os: *mut ostream) {
        if !(*value).__Cr_to_bool_const_b2e93() {
            UniversalPrint_nullopt_t(nullopt, os);
        } else {
            op_shl_char_traits_i8(os, b'(' as i8);
            crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrint_usize(
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(value),
                os,
            );
            op_shl_char_traits_i8(os, b')' as i8);
        }
    }
}

/// UniversalPrintArray(begin, len, os) prints an array of 'len'
/// elements, starting at address 'begin'.
pub unsafe fn UniversalPrintArray_u32(begin: *const u32, len: usize, os: *mut ostream) {
    if len == 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"{}".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"{ ".as_ptr());
        let kThreshold: usize = 18;
        let kChunkSize: usize = 8;
        // If the array has more than kThreshold elements, we'll have to
        // omit some details by printing only the first and the last
        // kChunkSize elements.
        if len <= kThreshold {
            PrintRawArrayTo_u32(begin, len, os);
        } else {
            PrintRawArrayTo_u32(begin, kChunkSize, os);
            op_shl_char_traits_i8_i8_ptr(os, c", ..., ".as_ptr());
            PrintRawArrayTo_u32(begin.add(len).offset((kChunkSize as isize).wrapping_neg()), kChunkSize, os);
        }
        op_shl_char_traits_i8_i8_ptr(os, c" }".as_ptr());
    }
}

/// Implements printing an array type T[N].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_u32_array {
    pub _empty: u8,
}

impl UniversalPrinter_u32_array {
    /// Prints the given array, omitting some elements when there are too
    /// many.
    #[inline]
    pub unsafe fn Print(a: *const [u32; 4], os: *mut ostream) { UniversalPrintArray_u32(a as *const u32, 4, os); }
}

/// Implements printing a reference type T&.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_SourceLocation_ref {
    pub _empty: u8,
}

impl UniversalPrinter_SourceLocation_ref {
    #[inline]
    pub unsafe fn Print(value: *const SourceLocation, os: *mut ostream) {
        // Prints the address of the value.  We use reinterpret_cast here
        // as static_cast doesn't compile when T is a function type.
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(op_shl_char_traits_i8_i8_ptr(os, c"@".as_ptr()), value as *const rt::c_void),
            c" ".as_ptr(),
        );
        // Then prints the value itself.
        UniversalPrint_SourceLocation(*value, os);
    }
}

impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn internal_Print_u8_ptr_ref_ostream_ptr_8933d(value: *const u8, os: *mut ostream) {
        UniversalPrint_const_u8_ptr(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_void_ptr_ref_ostream_ptr_a7e10(value: *const rt::c_void, os: *mut ostream) {
        UniversalPrint_const_void_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_Foo_ptr_ref(value: *const *mut Foo, os: *mut ostream) { UniversalPrint_Foo_ptr(value, os); }

    #[inline]
    pub unsafe fn Print_BasicMember_CompactableGCed_9dbc_ref(
        value: *const BasicMember_CompactableGCed_9dbc,
        os: *mut ostream,
    ) {
        UniversalPrint_a56b(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicPersistent_d534_ref(
        value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        UniversalPrint_639f(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicPersistent_SubClass_StrongPersistentPolicy_ref(
        value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        UniversalPrint_b46b(value, os);
    }

    #[inline]
    pub unsafe fn Print_BasicPersistent_SuperClass_5a92_ref(
        value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
        os: *mut ostream,
    ) {
        UniversalPrint_8905(value, os);
    }

    #[inline]
    pub unsafe fn Print_GCInfo_array_ref(value: *const [GCInfo; 0], os: *mut ostream) {
        UniversalPrint_GCInfo_array(value, os);
    }

    #[inline]
    pub unsafe fn Print_i64_ref(value: i64, os: *mut ostream) { UniversalPrint_i64(value, os); }

    #[inline]
    pub unsafe fn Print_i16_ref(value: i16, os: *mut ostream) { UniversalPrint_i16(value, os); }

    #[inline]
    pub unsafe fn internal_Print_i8_ref_ostream_ptr_4f838(value: i8, os: *mut ostream) { UniversalPrint_i8(value, os); }

    #[inline]
    pub unsafe fn Print_array_i8_4_ref(value: *const __Cr_array_b7f31<i8, 4>, os: *mut ostream) {
        UniversalPrint_array_i8_4(value, os);
    }

    #[inline]
    pub unsafe fn Print_atomic_usize_ref(value: *const atomic_usize, os: *mut ostream) {
        UniversalPrint_atomic_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_path_ref(value: *const path, os: *mut ostream) { UniversalPrint_path(value, os); }

    #[inline]
    pub unsafe fn Print_map_i32_i32_ref(value: *const map_i32_i32, os: *mut ostream) {
        UniversalPrint_map_i32_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_optional_i32_ref(value: *const __Cr_optional_15d95<i32>, os: *mut ostream) {
        UniversalPrint_optional_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_optional_string_ref(value: *const optional_string, os: *mut ostream) {
        UniversalPrint_optional_string(value, os);
    }

    #[inline]
    pub unsafe fn Print_optional_usize_ref(value: *const __Cr_optional_15d95<usize>, os: *mut ostream) {
        UniversalPrint_optional_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_pair_const_UseCounterFeature_i32_ref(value: *const pair<u32, i32>, os: *mut ostream) {
        UniversalPrint_pair_const_UseCounterFeature_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_pair_u32_u8_ref(value: *const pair<u32, u8>, os: *mut ostream) {
        UniversalPrint_pair_u32_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_pair_VariableAllocationInfo_i32_ref(value: *const pair<i32, i32>, os: *mut ostream) {
        UniversalPrint_pair_VariableAllocationInfo_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_set_i32_ref(value: *const set_i32, os: *mut ostream) { UniversalPrint_set_i32(value, os); }

    #[inline]
    pub unsafe fn Print_set_usize_ref(value: *const set_usize, os: *mut ostream) {
        UniversalPrint_set_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_set_void_ptr_ref(value: *const set_void_ptr, os: *mut ostream) {
        UniversalPrint_set_void_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_shared_ptr_const_WasmModule_ref(
        value: *const shared_ptr<WasmModule, *const WasmModule>,
        os: *mut ostream,
    ) {
        UniversalPrint_shared_ptr_const_WasmModule(value, os);
    }

    #[inline]
    pub unsafe fn Print_string_ref(value: *const basic_string<i8>, os: *mut ostream) {
        UniversalPrint_string(value, os);
    }

    #[inline]
    pub unsafe fn Print_string_view_ref(value: basic_string_view<i8, char_traits_i8>, os: *mut ostream) {
        UniversalPrint_string_view(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_bool_bool_ref(value: *const tuple_bool_bool, os: *mut ostream) {
        UniversalPrint_tuple_bool_bool(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_i32_TestCaseData_ref(value: *const tuple_i32_TestCaseData, os: *mut ostream) {
        UniversalPrint_tuple_i32_TestCaseData(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_d5eb_ref(value: *const tuple_d5eb, os: *mut ostream) { UniversalPrint_70c0(value, os); }

    #[inline]
    pub unsafe fn Print_tuple_ce01_ref(value: *const tuple_ce01, os: *mut ostream) { UniversalPrint_02ec(value, os); }

    #[inline]
    pub unsafe fn Print_tuple_ParameterType_i32_ref(value: *const tuple_ParameterType_i32, os: *mut ostream) {
        UniversalPrint_tuple_ParameterType_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ValueType_bool_SharedFlag_ref(
        value: *const tuple_ValueType_bool_SharedFlag,
        os: *mut ostream,
    ) {
        UniversalPrint_tuple_ValueType_bool_SharedFlag(value, os);
    }

    #[inline]
    pub unsafe fn Print_tuple_ValueType_SharedFlag_ref(value: *const tuple_ValueType_SharedFlag, os: *mut ostream) {
        UniversalPrint_tuple_ValueType_SharedFlag(value, os);
    }

    #[inline]
    pub unsafe fn Print_unique_ptr_i32_ref(value: *const unique_ptr_i32, os: *mut ostream) {
        UniversalPrint_unique_ptr_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_pair_i32_i32_ref(value: *const vector_pair_i32_i32, os: *mut ostream) {
        UniversalPrint_vector_pair_i32_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_string_ref(value: *const vector_string, os: *mut ostream) {
        UniversalPrint_vector_string(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_u8_ref(value: *const vector_JsType, os: *mut ostream) {
        UniversalPrint_vector_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_u32_ref(value: *const vector_BigO, os: *mut ostream) {
        UniversalPrint_vector_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_u16_ref(value: *const vector_u16, os: *mut ostream) {
        UniversalPrint_vector_u16(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_SnapshotScopeId_ref(value: *const vector_SnapshotScopeId, os: *mut ostream) {
        UniversalPrint_vector_SnapshotScopeId(value, os);
    }

    #[inline]
    pub unsafe fn Print_vector_Tagged_Object_ref(value: *const vector_Tagged_Object, os: *mut ostream) {
        UniversalPrint_vector_Tagged_Object(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_u8_ptr_ref_ostream_ptr_acf04(value: *mut u8, os: *mut ostream) {
        UniversalPrint_u8_ptr(value, os);
    }

    #[inline]
    pub unsafe fn Print_u8_ref(value: u8, os: *mut ostream) { UniversalPrint_u8(value, os); }

    #[inline]
    pub unsafe fn Print_u64_ref(value: u64, os: *mut ostream) { UniversalPrint_u64(value, os); }

    #[inline]
    pub unsafe fn Print_u16_ref(value: u16, os: *mut ostream) { UniversalPrint_u16(value, os); }

    #[inline]
    pub unsafe fn Print_SourceLocation_ref(value: SourceLocation, os: *mut ostream) {
        UniversalPrint_SourceLocation(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddressRegion_ref(value: AddressRegion, os: *mut ostream) {
        UniversalPrint_AddressRegion(value, os);
    }

    #[inline]
    pub unsafe fn Print_Flags_Property_u8_ref(value: Flags<u8>, os: *mut ostream) {
        UniversalPrint_Flags_Property_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_MagicNumbersForDivision_u32_ref(value: *const MagicNumbersForDivision<u32>, os: *mut ostream) {
        UniversalPrint_MagicNumbersForDivision_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_MagicNumbersForDivision_usize_ref(
        value: *const MagicNumbersForDivision<usize>,
        os: *mut ostream,
    ) {
        UniversalPrint_MagicNumbersForDivision_usize(value, os);
    }

    #[inline]
    pub unsafe fn Print_StackSlot_ref(value: Stack_StackSlot, os: *mut ostream) { UniversalPrint_StackSlot(value, os); }

    #[inline]
    pub unsafe fn Print_Time_ref(value: *const Time, os: *mut ostream) { UniversalPrint_Time(value, os); }

    #[inline]
    pub unsafe fn Print_Vector_const_i8_ref(value: *const base_Vector_d161b<i8>, os: *mut ostream) {
        UniversalPrint_Vector_const_i8(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_const_i32_ref(value: *const base_Vector_d161b<i32>, os: *mut ostream) {
        UniversalPrint_Vector_const_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_const_u8_ref(value: *const base_Vector_d161b<u8>, os: *mut ostream) {
        UniversalPrint_Vector_const_u8(value, os);
    }

    #[inline]
    pub unsafe fn Print_Vector_i32_ref(value: *const base_Vector_02473<i32>, os: *mut ostream) {
        UniversalPrint_Vector_i32(value, os);
    }

    #[inline]
    pub unsafe fn Print_AllocationSpace_ref(value: AllocationSpace, os: *mut ostream) {
        UniversalPrint_AllocationSpace(value, os);
    }

    #[inline]
    pub unsafe fn Print_AtomicMemoryOrder_ref(value: AtomicMemoryOrder, os: *mut ostream) {
        UniversalPrint_AtomicMemoryOrder(value, os);
    }

    #[inline]
    pub unsafe fn Print_BranchHint_ref(value: BranchHint, os: *mut ostream) { UniversalPrint_BranchHint(value, os); }

    #[inline]
    pub unsafe fn Print_ElementsKind_ref(value: ElementsKind, os: *mut ostream) {
        UniversalPrint_ElementsKind(value, os);
    }

    #[inline]
    pub unsafe fn Print_ExtendedMapKind_ref(value: ExtendedMapKind, os: *mut ostream) {
        UniversalPrint_ExtendedMapKind(value, os);
    }

    #[inline]
    pub unsafe fn Print_FlagValue_u32_ref(value: FlagValue<u32>, os: *mut ostream) {
        UniversalPrint_FlagValue_u32(value, os);
    }

    #[inline]
    pub unsafe fn Print_FunctionSyntaxKind_ref(value: FunctionSyntaxKind, os: *mut ostream) {
        UniversalPrint_FunctionSyntaxKind(value, os);
    }

    #[inline]
    pub unsafe fn Print_InstanceType_ref(value: InstanceType, os: *mut ostream) {
        UniversalPrint_InstanceType(value, os);
    }

    #[inline]
    pub unsafe fn Print_LanguageMode_ref(value: LanguageMode, os: *mut ostream) {
        UniversalPrint_LanguageMode(value, os);
    }

    #[inline]
    pub unsafe fn Print_MachineRepresentation_ref(value: MachineRepresentation, os: *mut ostream) {
        UniversalPrint_MachineRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_MachineType_ref(value: MachineType, os: *mut ostream) { UniversalPrint_MachineType(value, os); }

    #[inline]
    pub unsafe fn Print_ParseRestriction_ref(value: ParseRestriction, os: *mut ostream) {
        UniversalPrint_ParseRestriction(value, os);
    }

    #[inline]
    pub unsafe fn Print_FunctionId_ref(value: Runtime_FunctionId, os: *mut ostream) {
        UniversalPrint_FunctionId(value, os);
    }

    #[inline]
    pub unsafe fn Print_Flags_ref(value: ScopeInfo_Flags, os: *mut ostream) { UniversalPrint_Flags(value, os); }

    #[inline]
    pub unsafe fn Print_ScopeType_ref(value: ScopeType, os: *mut ostream) { UniversalPrint_ScopeType(value, os); }

    #[inline]
    pub unsafe fn Print_Tagged_HeapObject_ref(value: Tagged_HeapObject, os: *mut ostream) {
        UniversalPrint_Tagged_HeapObject(value, os);
    }

    #[inline]
    pub unsafe fn Print_Tagged_Object_ref(value: Tagged_Object, os: *mut ostream) {
        UniversalPrint_Tagged_Object(value, os);
    }

    #[inline]
    pub unsafe fn Print_Tagged_Smi_ref(value: Tagged_Smi, os: *mut ostream) { UniversalPrint_Tagged_Smi(value, os); }

    #[inline]
    pub unsafe fn Print_Tagged_Number_ref(value: Tagged_Number, os: *mut ostream) {
        UniversalPrint_Tagged_Number(value, os);
    }

    #[inline]
    pub unsafe fn Print_VariableAllocationInfo_ref(value: VariableAllocationInfo, os: *mut ostream) {
        UniversalPrint_VariableAllocationInfo(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddressingMode_ref(value: *const AddressingMode, os: *mut ostream) {
        UniversalPrint_AddressingMode(value, os);
    }

    #[inline]
    pub unsafe fn Print_ArchOpcode_ref(value: *const ArchOpcode, os: *mut ostream) {
        UniversalPrint_ArchOpcode(value, os);
    }

    #[inline]
    pub unsafe fn Print_DeoptimizeParameters_ref(value: *const DeoptimizeParameters, os: *mut ostream) {
        UniversalPrint_DeoptimizeParameters(value, os);
    }

    #[inline]
    pub unsafe fn Print_ElementAccess_ref(value: *const ElementAccess, os: *mut ostream) {
        UniversalPrint_ElementAccess(value, os);
    }

    #[inline]
    pub unsafe fn Print_FlagsCondition_ref(value: *const FlagsCondition, os: *mut ostream) {
        UniversalPrint_FlagsCondition(value, os);
    }

    #[inline]
    pub unsafe fn Print_FlagsMode_ref(value: *const FlagsMode, os: *mut ostream) {
        UniversalPrint_FlagsMode(value, os);
    }

    #[inline]
    pub unsafe fn Print_FrameStateInfo_ref(value: *const FrameStateInfo, os: *mut ostream) {
        UniversalPrint_FrameStateInfo(value, os);
    }

    #[inline]
    pub unsafe fn Print_IfValueParameters_ref(value: *const IfValueParameters, os: *mut ostream) {
        UniversalPrint_IfValueParameters(value, os);
    }

    #[inline]
    pub unsafe fn Print_Value_ref(value: IrOpcode_Value, os: *mut ostream) { UniversalPrint_Value(value, os); }

    #[inline]
    pub unsafe fn Print_NumberOperationHint_ref(value: NumberOperationHint, os: *mut ostream) {
        UniversalPrint_NumberOperationHint(value, os);
    }

    #[inline]
    pub unsafe fn Print_StoreRepresentation_ref(value: StoreRepresentation, os: *mut ostream) {
        UniversalPrint_StoreRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_WasmTypeCheckConfig_ref(value: *const WasmTypeCheckConfig, os: *mut ostream) {
        UniversalPrint_WasmTypeCheckConfig(value, os);
    }

    #[inline]
    pub unsafe fn Print_WriteBarrierKind_ref(value: WriteBarrierKind, os: *mut ostream) {
        UniversalPrint_WriteBarrierKind(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_SharedOperator_ref_ostream_ptr_3f0d4(value: *const SharedOperator, os: *mut ostream) {
        internal_UniversalPrint_SharedOperator_SharedOperator_ref_ostream_ptr_1190_72b34(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_SharedOperator_ref_ostream_ptr_7faa2(
        value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_SharedOperator_SharedOperator_ref_ostream_ptr_1190_0e928(value, os);
    }

    #[inline]
    pub unsafe fn Print_PureOperator_ref(value: *const PureOperator, os: *mut ostream) {
        UniversalPrint_PureOperator(value, os);
    }

    #[inline]
    pub unsafe fn Print_BinaryOperation_ref(value: BinaryOperation, os: *mut ostream) {
        UniversalPrint_BinaryOperation(value, os);
    }

    #[inline]
    pub unsafe fn Print_LoadWithToInt64Extension_ref(value: LoadWithToInt64Extension, os: *mut ostream) {
        UniversalPrint_LoadWithToInt64Extension(value, os);
    }

    #[inline]
    pub unsafe fn Print_MemoryAccess_ref(value: MemoryAccess, os: *mut ostream) {
        UniversalPrint_MemoryAccess(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddOrSub128_ref(value: *const AddOrSub128, os: *mut ostream) {
        UniversalPrint_AddOrSub128(value, os);
    }

    #[inline]
    pub unsafe fn Print_BlockIndex_ref(value: BlockIndex, os: *mut ostream) { UniversalPrint_BlockIndex(value, os); }

    #[inline]
    pub unsafe fn Print_BoundedLoop_ref(value: *const BoundedLoop, os: *mut ostream) {
        UniversalPrint_BoundedLoop(value, os);
    }

    #[inline]
    pub unsafe fn Print_BoundedPartialLoop_ref(value: *const BoundedPartialLoop, os: *mut ostream) {
        UniversalPrint_BoundedPartialLoop(value, os);
    }

    #[inline]
    pub unsafe fn Print_Kind_ref(value: ComparisonOp_Kind, os: *mut ostream) { UniversalPrint_Kind(value, os); }

    #[inline]
    pub unsafe fn Print_MemoryRepresentation_ref(value: MemoryRepresentation, os: *mut ostream) {
        UniversalPrint_MemoryRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_OpIndex_ref(value: OpIndex, os: *mut ostream) { UniversalPrint_OpIndex(value, os); }

    #[inline]
    pub unsafe fn Print_OverflowBinopOp_ref(value: *const OverflowBinopOp, os: *mut ostream) {
        UniversalPrint_OverflowBinopOp(value, os);
    }

    #[inline]
    pub unsafe fn Print_RegisterRepresentation_ref(value: RegisterRepresentation, os: *mut ostream) {
        UniversalPrint_RegisterRepresentation(value, os);
    }

    #[inline]
    pub unsafe fn Print_Type_ref(value: *const Type, os: *mut ostream) { UniversalPrint_Type(value, os); }

    #[inline]
    pub unsafe fn Print_Bytecode_ref(value: *const Bytecode, os: *mut ostream) { UniversalPrint_Bytecode(value, os); }

    #[inline]
    pub unsafe fn Print_OperandScale_ref(value: *const OperandScale, os: *mut ostream) {
        UniversalPrint_OperandScale(value, os);
    }

    #[inline]
    pub unsafe fn Print_SourcePosition_ref(value: *const SourcePosition, os: *mut ostream) {
        UniversalPrint_SourcePosition(value, os);
    }

    #[inline]
    pub unsafe fn Print_AddressType_ref(value: AddressType, os: *mut ostream) { UniversalPrint_AddressType(value, os); }

    #[inline]
    pub unsafe fn Print_CanonicalTypeIndex_ref(value: CanonicalTypeIndex, os: *mut ostream) {
        UniversalPrint_CanonicalTypeIndex(value, os);
    }

    #[inline]
    pub unsafe fn Print_IndependentHeapType_ref(value: IndependentHeapType, os: *mut ostream) {
        UniversalPrint_IndependentHeapType(value, os);
    }

    #[inline]
    pub unsafe fn Print_IndependentValueType_ref(value: IndependentValueType, os: *mut ostream) {
        UniversalPrint_IndependentValueType(value, os);
    }

    #[inline]
    pub unsafe fn Print_LiftoffRegList_ref(value: LiftoffRegList, os: *mut ostream) {
        UniversalPrint_LiftoffRegList(value, os);
    }

    #[inline]
    pub unsafe fn Print_ValueType_ref(value: ValueType, os: *mut ostream) { UniversalPrint_ValueType(value, os); }

    #[inline]
    pub unsafe fn internal_Print_fn_ref_ostream_ptr_06900(value: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) {
        UniversalPrint_fn(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_u32_ref_ostream_ptr_e81f7(value: *const u32, os: *mut ostream) {
        UniversalPrint_u32(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_usize_ref_ostream_ptr_47b50(value: *const usize, os: *mut ostream) {
        UniversalPrint_usize(value, os);
    }
}

pub unsafe fn UniversalTersePrint_const_i8_ptr(value: *const i8, os: *mut ostream) {
    UniversalTersePrinter_const_i8_ptr::Print(value, os);
}

pub unsafe fn UniversalTersePrint_f64(value: f64, os: *mut ostream) { UniversalTersePrinter::Print_f64_ref(value, os); }

pub unsafe fn UniversalTersePrint_f32(value: f32, os: *mut ostream) { UniversalTersePrinter::Print_f32_ref(value, os); }

pub unsafe fn UniversalTersePrint_i32(value: i32, os: *mut ostream) {
    UniversalTersePrinter::internal_Print_T_ostream_ptr_7e1bb(value, os);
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
//   void ::testing::internal::UniversalPrint(const T& value, ostream*);
//
//   // Prints the fields of a tuple tersely to a string vector, one
//   // element for each field. Tuple support must be enabled in
//   // gtest-port.h.
//   std::vector<string> UniversalTersePrintTupleFieldsToStrings(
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
pub unsafe fn UniversalPrint_i8_ptr(value: *mut i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_i8_ptr_ref_ostream_ptr_3ce65(value, os);
}

pub unsafe fn UniversalPrint_const_i8_ptr(value: *const i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_i8_ptr_ref_ostream_ptr_4e2dd(value, os);
}

pub unsafe fn UniversalPrint_const_u8_ptr(value: *const u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_u8_ptr_ref_ostream_ptr_3e4b1(value, os);
}

pub unsafe fn UniversalPrint_const_void_ptr(value: *const rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_void_ptr_ref_ostream_ptr_10612(value, os);
}

pub unsafe fn UniversalPrint_Foo_ptr(value: *const *mut Foo, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Foo_ptr_ref(value, os);
}

pub unsafe fn UniversalPrint_a56b(value: *const BasicMember_CompactableGCed_9dbc, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BasicMember_CompactableGCed_9dbc_ref(value, os);
}

pub unsafe fn UniversalPrint_639f(
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BasicPersistent_d534_ref(value, os);
}

pub unsafe fn UniversalPrint_b46b(value: *const BasicPersistent<SubClass, StrongPersistentPolicy>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BasicPersistent_SubClass_StrongPersistentPolicy_ref(value, os);
}

pub unsafe fn UniversalPrint_8905(value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BasicPersistent_SuperClass_5a92_ref(value, os);
}

pub unsafe fn UniversalPrint_GCInfo_array(value: *const [GCInfo; 0], os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_GCInfo_array_ref(value, os);
}

pub unsafe fn UniversalPrint_i64(value: i64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_i64_ref(value, os);
}

pub unsafe fn UniversalPrint_i16(value: i16, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_i16_ref(value, os);
}

pub unsafe fn UniversalPrint_i8(value: i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_i8_ref_ostream_ptr_e75bd(value, os);
}

pub unsafe fn UniversalPrint_array_i8_4(value: *const __Cr_array_b7f31<i8, 4>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_array_i8_4_ref(value, os);
}

pub unsafe fn UniversalPrint_atomic_usize(value: *const atomic_usize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_atomic_usize_ref(value, os);
}

pub unsafe fn UniversalPrint_path(value: *const path, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_path_ref(value, os);
}

pub unsafe fn UniversalPrint_map_i32_i32(value: *const map_i32_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_map_i32_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_map_UseCounterFeature_i32(value: *const map_u32_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_map_UseCounterFeature_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_optional_i32(value: *const __Cr_optional_15d95<i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_b752d::<__Cr_optional_15d95<i32>>::Print_optional_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_optional_string(value: *const optional_string, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_b752d::<optional_string>::Print_optional_string_ref(value, os);
}

pub unsafe fn UniversalPrint_optional_usize(value: *const __Cr_optional_15d95<usize>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_b752d::<__Cr_optional_15d95<usize>>::Print_optional_usize_ref(value, os);
}

pub unsafe fn UniversalPrint_pair_const_UseCounterFeature_i32(value: *const pair<u32, i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_pair_const_UseCounterFeature_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_pair_u32_u8(value: *const pair<u32, u8>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_pair_u32_u8_ref(value, os);
}

pub unsafe fn UniversalPrint_pair_VariableAllocationInfo_i32(value: *const pair<i32, i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_pair_VariableAllocationInfo_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_set_i32(value: *const set_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_set_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_set_usize(value: *const set_usize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_set_usize_ref(value, os);
}

pub unsafe fn UniversalPrint_set_void_ptr(value: *const set_void_ptr, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_set_void_ptr_ref(value, os);
}

pub unsafe fn UniversalPrint_shared_ptr_const_WasmModule(
    value: *const shared_ptr<WasmModule, *const WasmModule>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_shared_ptr_const_WasmModule_ref(value, os);
}

pub unsafe fn UniversalPrint_span_const_i32(value: *const __Cr_span_af3c9<i32, *const i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_span_const_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_span_i32(value: *const __Cr_span_af3c9<i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_span_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_string_view(value: basic_string_view<i8, char_traits_i8>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_string_view_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple(value: *const __Cr_tuple_ae173, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_bool_bool(value: *const tuple_bool_bool, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_bool_bool_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_f64(value: *const __Cr_tuple_39ed7<f64>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_f64_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_i32_TestCaseData(value: *const tuple_i32_TestCaseData, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_i32_TestCaseData_ref(value, os);
}

pub unsafe fn UniversalPrint_82ca(value: *const tuple_122e, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_122e_ref(value, os);
}

pub unsafe fn UniversalPrint_4dd3(value: *const tuple_unique_ptr_Task_e724, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_unique_ptr_Task_e724_ref(value, os);
}

pub unsafe fn UniversalPrint_c872(value: *const tuple_unique_ptr_Task_cb6d, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_unique_ptr_Task_cb6d_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_usize(value: *const __Cr_tuple_39ed7<usize>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_usize_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_Isolate_ptr_u32(value: *const tuple_Isolate_ptr_u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_Isolate_ptr_u32_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_Isolate_ptr_Local_Object(
    value: *const tuple_Isolate_ptr_Local_Object,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_Isolate_ptr_Local_Object_ref(value, os);
}

pub unsafe fn UniversalPrint_ad59(value: *const tuple_Isolate_ptr_8b82, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_Isolate_ptr_8b82_ref(value, os);
}

pub unsafe fn UniversalPrint_70c0(value: *const tuple_d5eb, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_d5eb_ref(value, os);
}

pub unsafe fn UniversalPrint_02ec(value: *const tuple_ce01, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_ce01_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_ParameterType_i32(value: *const tuple_ParameterType_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_ParameterType_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_Node_ptr_Node_ptr_u32(value: *const tuple_Node_ptr_Node_ptr_u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_Node_ptr_Node_ptr_u32_ref(value, os);
}

pub unsafe fn UniversalPrint_61c5(value: *const tuple_Node_ptr_458a, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_Node_ptr_458a_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_Node_ptr_Node_ptr(value: *const tuple_Node_ptr_Node_ptr, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_Node_ptr_Node_ptr_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_ValueType_bool_SharedFlag(
    value: *const tuple_ValueType_bool_SharedFlag,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_ValueType_bool_SharedFlag_ref(value, os);
}

pub unsafe fn UniversalPrint_tuple_ValueType_SharedFlag(value: *const tuple_ValueType_SharedFlag, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_tuple_ValueType_SharedFlag_ref(value, os);
}

pub unsafe fn UniversalPrint_unique_ptr_i32(value: *const unique_ptr_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_unique_ptr_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_unordered_set_string(value: *const unordered_set_string, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_unordered_set_string_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_i32(value: *const vector_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_pair_i32_i32(value: *const vector_pair_i32_i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_pair_i32_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_string(value: *const vector_string, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_string_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_u8(value: *const vector_JsType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_u8_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_u32(value: *const vector_BigO, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_u32_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_u16(value: *const vector_u16, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_u16_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_SnapshotScopeId(value: *const vector_SnapshotScopeId, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_SnapshotScopeId_ref(value, os);
}

pub unsafe fn UniversalPrint_vector_Tagged_Object(value: *const vector_Tagged_Object, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_vector_Tagged_Object_ref(value, os);
}

pub unsafe fn UniversalPrint_u8_ptr(value: *mut u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_u8_ptr_ref_ostream_ptr_71875(value, os);
}

pub unsafe fn UniversalPrint_u8(value: u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_u8_ref(value, os);
}

pub unsafe fn UniversalPrint_u32_array(value: *const [u32; 4], os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_u32_array::Print(value, os);
}

pub unsafe fn UniversalPrint_u64(value: u64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_u64_ref(value, os);
}

pub unsafe fn UniversalPrint_u16(value: u16, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_u16_ref(value, os);
}

pub unsafe fn UniversalPrint_SourceLocation(value: SourceLocation, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_SourceLocation_ref(value, os);
}

pub unsafe fn UniversalPrint_AddressRegion(value: AddressRegion, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_AddressRegion_ref(value, os);
}

pub unsafe fn UniversalPrint_Flags_Property_u8(value: Flags<u8>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Flags_Property_u8_ref(value, os);
}

pub unsafe fn UniversalPrint_MagicNumbersForDivision_u32(value: *const MagicNumbersForDivision<u32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_MagicNumbersForDivision_u32_ref(value, os);
}

pub unsafe fn UniversalPrint_MagicNumbersForDivision_usize(
    value: *const MagicNumbersForDivision<usize>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_MagicNumbersForDivision_usize_ref(value, os);
}

pub unsafe fn UniversalPrint_StackSlot(value: Stack_StackSlot, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_StackSlot_ref(value, os);
}

pub unsafe fn UniversalPrint_Time(value: *const Time, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Time_ref(value, os);
}

pub unsafe fn UniversalPrint_Vector_const_i8(value: *const base_Vector_d161b<i8>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Vector_const_i8_ref(value, os);
}

pub unsafe fn UniversalPrint_Vector_const_i32(value: *const base_Vector_d161b<i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Vector_const_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_Vector_const_u8(value: *const base_Vector_d161b<u8>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Vector_const_u8_ref(value, os);
}

pub unsafe fn UniversalPrint_Vector_i32(value: *const base_Vector_02473<i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Vector_i32_ref(value, os);
}

pub unsafe fn UniversalPrint_AllocationSpace(value: AllocationSpace, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_AllocationSpace_ref(value, os);
}

pub unsafe fn UniversalPrint_AtomicMemoryOrder(value: AtomicMemoryOrder, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_AtomicMemoryOrder_ref(value, os);
}

pub unsafe fn UniversalPrint_BranchHint(value: BranchHint, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BranchHint_ref(value, os);
}

pub unsafe fn UniversalPrint_ElementsKind(value: ElementsKind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ElementsKind_ref(value, os);
}

pub unsafe fn UniversalPrint_ExtendedMapKind(value: ExtendedMapKind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ExtendedMapKind_ref(value, os);
}

pub unsafe fn UniversalPrint_ExternalReference(value: ExternalReference, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ExternalReference_ref(value, os);
}

pub unsafe fn UniversalPrint_FlagValue_u32(value: FlagValue<u32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FlagValue_u32_ref(value, os);
}

pub unsafe fn UniversalPrint_FunctionSyntaxKind(value: FunctionSyntaxKind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FunctionSyntaxKind_ref(value, os);
}

pub unsafe fn UniversalPrint_Handle_HeapObject(value: Handle<HeapObject>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Handle_HeapObject_ref(value, os);
}

pub unsafe fn UniversalPrint_InstanceType(value: InstanceType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_InstanceType_ref(value, os);
}

pub unsafe fn UniversalPrint_LanguageMode(value: LanguageMode, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_LanguageMode_ref(value, os);
}

pub unsafe fn UniversalPrint_MachineRepresentation(value: MachineRepresentation, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_MachineRepresentation_ref(value, os);
}

pub unsafe fn UniversalPrint_MachineType(value: MachineType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_MachineType_ref(value, os);
}

pub unsafe fn UniversalPrint_ParseRestriction(value: ParseRestriction, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ParseRestriction_ref(value, os);
}

pub unsafe fn UniversalPrint_FunctionId(value: Runtime_FunctionId, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FunctionId_ref(value, os);
}

pub unsafe fn UniversalPrint_Flags(value: ScopeInfo_Flags, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Flags_ref(value, os);
}

pub unsafe fn UniversalPrint_ScopeType(value: ScopeType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ScopeType_ref(value, os);
}

pub unsafe fn UniversalPrint_Tagged_HeapObject(value: Tagged_HeapObject, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Tagged_HeapObject_ref(value, os);
}

pub unsafe fn UniversalPrint_Tagged_Object(value: Tagged_Object, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Tagged_Object_ref(value, os);
}

pub unsafe fn UniversalPrint_Tagged_Smi(value: Tagged_Smi, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Tagged_Smi_ref(value, os);
}

pub unsafe fn UniversalPrint_Tagged_Number(value: Tagged_Number, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Tagged_Number_ref(value, os);
}

pub unsafe fn UniversalPrint_VariableAllocationInfo(value: VariableAllocationInfo, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_VariableAllocationInfo_ref(value, os);
}

pub unsafe fn UniversalPrint_AddressingMode(value: *const AddressingMode, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_AddressingMode_ref(value, os);
}

pub unsafe fn UniversalPrint_ArchOpcode(value: *const ArchOpcode, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ArchOpcode_ref(value, os);
}

pub unsafe fn UniversalPrint_BasicBlock(value: *const BasicBlock, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BasicBlock_ref(value, os);
}

pub unsafe fn UniversalPrint_DeoptimizeParameters(value: *const DeoptimizeParameters, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_DeoptimizeParameters_ref(value, os);
}

pub unsafe fn UniversalPrint_ElementAccess(value: *const ElementAccess, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ElementAccess_ref(value, os);
}

pub unsafe fn UniversalPrint_FieldAccess(value: *const FieldAccess, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FieldAccess_ref(value, os);
}

pub unsafe fn UniversalPrint_FlagsCondition(value: *const FlagsCondition, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FlagsCondition_ref(value, os);
}

pub unsafe fn UniversalPrint_FlagsMode(value: *const FlagsMode, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FlagsMode_ref(value, os);
}

pub unsafe fn UniversalPrint_FrameStateInfo(value: *const FrameStateInfo, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_FrameStateInfo_ref(value, os);
}

pub unsafe fn UniversalPrint_IfValueParameters(value: *const IfValueParameters, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_IfValueParameters_ref(value, os);
}

pub unsafe fn UniversalPrint_Value(value: IrOpcode_Value, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Value_ref(value, os);
}

pub unsafe fn UniversalPrint_Inputs(value: *const Node_Inputs, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Inputs_ref(value, os);
}

pub unsafe fn UniversalPrint_Uses(value: *const Node_Uses, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Uses_ref(value, os);
}

pub unsafe fn UniversalPrint_NumberOperationHint(value: NumberOperationHint, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_NumberOperationHint_ref(value, os);
}

pub unsafe fn UniversalPrint_StoreRepresentation(value: StoreRepresentation, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_StoreRepresentation_ref(value, os);
}

pub unsafe fn UniversalPrint_WasmTypeCheckConfig(value: *const WasmTypeCheckConfig, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_WasmTypeCheckConfig_ref(value, os);
}

pub unsafe fn UniversalPrint_WriteBarrierKind(value: WriteBarrierKind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_WriteBarrierKind_ref(value, os);
}

pub unsafe fn internal_UniversalPrint_SharedOperator_SharedOperator_ref_ostream_ptr_1190_72b34(
    value: *const SharedOperator,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_SharedOperator_ref_ostream_ptr_0c328(value, os);
}

pub unsafe fn internal_UniversalPrint_SharedOperator_SharedOperator_ref_ostream_ptr_1190_0e928(
    value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_SharedOperator_ref_ostream_ptr_c3a7a(value, os);
}

pub unsafe fn UniversalPrint_PureOperator(value: *const PureOperator, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_PureOperator_ref(value, os);
}

pub unsafe fn UniversalPrint_BinaryOperation(value: BinaryOperation, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BinaryOperation_ref(value, os);
}

pub unsafe fn UniversalPrint_LoadWithToInt64Extension(value: LoadWithToInt64Extension, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_LoadWithToInt64Extension_ref(value, os);
}

pub unsafe fn UniversalPrint_MemoryAccess(value: MemoryAccess, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_MemoryAccess_ref(value, os);
}

pub unsafe fn UniversalPrint_AddOrSub128(value: *const AddOrSub128, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_AddOrSub128_ref(value, os);
}

pub unsafe fn UniversalPrint_BlockIndex(value: BlockIndex, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BlockIndex_ref(value, os);
}

pub unsafe fn UniversalPrint_BoundedLoop(value: *const BoundedLoop, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BoundedLoop_ref(value, os);
}

pub unsafe fn UniversalPrint_BoundedPartialLoop(value: *const BoundedPartialLoop, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BoundedPartialLoop_ref(value, os);
}

pub unsafe fn UniversalPrint_Kind(value: ComparisonOp_Kind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Kind_ref(value, os);
}

pub unsafe fn UniversalPrint_MemoryRepresentation(value: MemoryRepresentation, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_MemoryRepresentation_ref(value, os);
}

pub unsafe fn UniversalPrint_OpIndex(value: OpIndex, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_OpIndex_ref(value, os);
}

pub unsafe fn UniversalPrint_OverflowBinopOp(value: *const OverflowBinopOp, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_OverflowBinopOp_ref(value, os);
}

pub unsafe fn UniversalPrint_RegisterRepresentation(value: RegisterRepresentation, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_RegisterRepresentation_ref(value, os);
}

pub unsafe fn UniversalPrint_Type(value: *const Type, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Type_ref(value, os);
}

pub unsafe fn UniversalPrint_Bytecode(value: *const Bytecode, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Bytecode_ref(value, os);
}

pub unsafe fn UniversalPrint_OperandScale(value: *const OperandScale, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_OperandScale_ref(value, os);
}

pub unsafe fn UniversalPrint_BitMask_u32_16(value: *const BitMask<u32, 16>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BitMask_u32_16_ref(value, os);
}

pub unsafe fn UniversalPrint_BitMask_usize_8_3(value: *const BitMask_usize_8_3, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_BitMask_usize_8_3_ref(value, os);
}

pub unsafe fn UniversalPrint_SourcePosition(value: *const SourcePosition, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_SourcePosition_ref(value, os);
}

pub unsafe fn UniversalPrint_AddressType(value: AddressType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_AddressType_ref(value, os);
}

pub unsafe fn UniversalPrint_CanonicalTypeIndex(value: CanonicalTypeIndex, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_CanonicalTypeIndex_ref(value, os);
}

pub unsafe fn UniversalPrint_IndependentHeapType(value: IndependentHeapType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_IndependentHeapType_ref(value, os);
}

pub unsafe fn UniversalPrint_IndependentValueType(value: IndependentValueType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_IndependentValueType_ref(value, os);
}

pub unsafe fn UniversalPrint_LiftoffRegList(value: LiftoffRegList, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_LiftoffRegList_ref(value, os);
}

pub unsafe fn UniversalPrint_ValueType(value: ValueType, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_ValueType_ref(value, os);
}

pub unsafe fn UniversalPrint_Status(value: *const Status, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_Status_ref(value, os);
}

pub unsafe fn UniversalPrint_fn(value: Option<unsafe fn(*mut rt::c_void)>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_fn_ref_ostream_ptr_9d4c3(value, os);
}

pub unsafe fn UniversalPrint_u32(value: *const u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_u32_ref_ostream_ptr_bda41(value, os);
}

pub unsafe fn UniversalPrint_usize(value: *const usize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_usize_ref_ostream_ptr_80f0d(value, os);
}

pub unsafe fn TersePrintPrefixToStrings_tuple_const_i8_ptr_1(
    t: *const __Cr_tuple_39ed7<*const i8>,
    p2: integral_constant<usize>,
    strings: *mut vector_string,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrint_const_i8_ptr(
        *__Cr_get_T_1094_2d401::<*const i8>(t),
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    {
        rt::temp!(t_1, basic_string<i8>);
        stringstream::str__const(t_1.p(), ss);
        vector_string::__Cr_push_back_string_ref_206d1(strings, t_1.live());
    }
}

pub unsafe fn TersePrintPrefixToStrings_tuple_f64_1(
    t: *const __Cr_tuple_39ed7<f64>,
    p2: integral_constant<usize>,
    strings: *mut vector_string,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrint_f64(
        *__Cr_get_T_1094_2d401::<f64>(t),
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    {
        rt::temp!(t_1, basic_string<i8>);
        stringstream::str__const(t_1.p(), ss);
        vector_string::__Cr_push_back_string_ref_206d1(strings, t_1.live());
    }
}

pub unsafe fn TersePrintPrefixToStrings_tuple_f32_1(
    t: *const __Cr_tuple_39ed7<f32>,
    p2: integral_constant<usize>,
    strings: *mut vector_string,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrint_f32(
        *__Cr_get_T_1094_2d401::<f32>(t),
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    {
        rt::temp!(t_1, basic_string<i8>);
        stringstream::str__const(t_1.p(), ss);
        vector_string::__Cr_push_back_string_ref_206d1(strings, t_1.live());
    }
}

pub unsafe fn TersePrintPrefixToStrings_tuple_i32_1(
    t: *const __Cr_tuple_39ed7<i32>,
    p2: integral_constant<usize>,
    strings: *mut vector_string,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrint_i32(
        *__Cr_get_T_1094_2d401::<i32>(t),
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    {
        rt::temp!(t_1, basic_string<i8>);
        stringstream::str__const(t_1.p(), ss);
        vector_string::__Cr_push_back_string_ref_206d1(strings, t_1.live());
    }
}

/// Prints the fields of a tuple tersely to a string vector, one
/// element for each field.  See the comment before
/// UniversalTersePrint() for how we define "tersely".
pub unsafe fn UniversalTersePrintTupleFieldsToStrings_tuple_const_i8_ptr(
    ret: *mut vector_string,
    value: *const __Cr_tuple_39ed7<*const i8>,
) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    TersePrintPrefixToStrings_tuple_const_i8_ptr_1(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub unsafe fn UniversalTersePrintTupleFieldsToStrings_tuple_f64(
    ret: *mut vector_string,
    value: *const __Cr_tuple_39ed7<f64>,
) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    TersePrintPrefixToStrings_tuple_f64_1(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub unsafe fn UniversalTersePrintTupleFieldsToStrings_tuple_f32(
    ret: *mut vector_string,
    value: *const __Cr_tuple_39ed7<f32>,
) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    TersePrintPrefixToStrings_tuple_f32_1(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub unsafe fn UniversalTersePrintTupleFieldsToStrings_tuple_i32(
    ret: *mut vector_string,
    value: *const __Cr_tuple_39ed7<i32>,
) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    TersePrintPrefixToStrings_tuple_i32_1(value, rt::zeroed!(integral_constant<usize>), ret);
    core::mem::forget(_result);
}

pub unsafe fn PrintToString_i8_ptr(ret: *mut basic_string<i8>, value: *const *mut i8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_const_i8_ptr::Print(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_const_u8_ptr(ret: *mut basic_string<i8>, value: *const *const u8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_u8_ptr_ref_ostream_ptr_8933d(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_const_void_ptr(ret: *mut basic_string<i8>, value: *const *const rt::c_void) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_void_ptr_ref_ostream_ptr_a7e10(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Foo_ptr(ret: *mut basic_string<i8>, value: *const *mut Foo) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Foo_ptr_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_9214(ret: *mut basic_string<i8>, value: *const BasicMember_CompactableGCed_9dbc) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BasicMember_CompactableGCed_9dbc_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_fdcf(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BasicPersistent_d534_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_bf57(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BasicPersistent_SubClass_StrongPersistentPolicy_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_f819(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BasicPersistent_SuperClass_5a92_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_GCInfo_array(ret: *mut basic_string<i8>, value: *const [GCInfo; 0]) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_GCInfo_array_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_i64(ret: *mut basic_string<i8>, value: *const i64) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_i64_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_i16(ret: *mut basic_string<i8>, value: *const i16) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_i16_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_i8(ret: *mut basic_string<i8>, value: *const i8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_i8_ref_ostream_ptr_4f838(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_array_i8_4(ret: *mut basic_string<i8>, value: *const __Cr_array_b7f31<i8, 4>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_array_i8_4_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_atomic_usize(ret: *mut basic_string<i8>, value: *const atomic_usize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_atomic_usize_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_path(ret: *mut basic_string<i8>, value: *const path) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_path_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_map_i32_i32(ret: *mut basic_string<i8>, value: *const map_i32_i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_map_i32_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_optional_i32(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<i32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_optional_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_optional_string(ret: *mut basic_string<i8>, value: *const optional_string) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_optional_string_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_optional_usize(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<usize>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_optional_usize_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_pair_const_UseCounterFeature_i32(ret: *mut basic_string<i8>, value: *const pair<u32, i32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_pair_const_UseCounterFeature_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_pair_u32_u8(ret: *mut basic_string<i8>, value: *const pair<u32, u8>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_pair_u32_u8_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_pair_VariableAllocationInfo_i32(ret: *mut basic_string<i8>, value: *const pair<i32, i32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_pair_VariableAllocationInfo_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_set_i32(ret: *mut basic_string<i8>, value: *const set_i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_set_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_set_usize(ret: *mut basic_string<i8>, value: *const set_usize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_set_usize_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_set_void_ptr(ret: *mut basic_string<i8>, value: *const set_void_ptr) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_set_void_ptr_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_shared_ptr_const_WasmModule(
    ret: *mut basic_string<i8>,
    value: *const shared_ptr<WasmModule, *const WasmModule>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_shared_ptr_const_WasmModule_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_string(ret: *mut basic_string<i8>, value: *const basic_string<i8>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_string_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_string_view(
    ret: *mut basic_string<i8>,
    value: *const basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_string_view_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_tuple_bool_bool(ret: *mut basic_string<i8>, value: *const tuple_bool_bool) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_bool_bool_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_tuple_i32_TestCaseData(ret: *mut basic_string<i8>, value: *const tuple_i32_TestCaseData) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_i32_TestCaseData_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_2f96(ret: *mut basic_string<i8>, value: *const tuple_d5eb) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_d5eb_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_f6af(ret: *mut basic_string<i8>, value: *const tuple_ce01) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_ce01_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_tuple_ParameterType_i32(ret: *mut basic_string<i8>, value: *const tuple_ParameterType_i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_ParameterType_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_tuple_ValueType_bool_SharedFlag(
    ret: *mut basic_string<i8>,
    value: *const tuple_ValueType_bool_SharedFlag,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_ValueType_bool_SharedFlag_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_tuple_ValueType_SharedFlag(
    ret: *mut basic_string<i8>,
    value: *const tuple_ValueType_SharedFlag,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_tuple_ValueType_SharedFlag_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_unique_ptr_i32(ret: *mut basic_string<i8>, value: *const unique_ptr_i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_unique_ptr_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_pair_i32_i32(ret: *mut basic_string<i8>, value: *const vector_pair_i32_i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_pair_i32_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_string(ret: *mut basic_string<i8>, value: *const vector_string) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_string_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_u8(ret: *mut basic_string<i8>, value: *const vector_JsType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_u8_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_u32(ret: *mut basic_string<i8>, value: *const vector_BigO) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_u32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_u16(ret: *mut basic_string<i8>, value: *const vector_u16) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_u16_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_SnapshotScopeId(ret: *mut basic_string<i8>, value: *const vector_SnapshotScopeId) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_SnapshotScopeId_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_vector_Tagged_Object(ret: *mut basic_string<i8>, value: *const vector_Tagged_Object) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_vector_Tagged_Object_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u8_ptr(ret: *mut basic_string<i8>, value: *const *mut u8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_u8_ptr_ref_ostream_ptr_acf04(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u8(ret: *mut basic_string<i8>, value: *const u8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_u8_ref(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u64(ret: *mut basic_string<i8>, value: *const u64) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_u64_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u16(ret: *mut basic_string<i8>, value: *const u16) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_u16_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_SourceLocation(ret: *mut basic_string<i8>, value: *const SourceLocation) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_SourceLocation_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_AddressRegion(ret: *mut basic_string<i8>, value: *const AddressRegion) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_AddressRegion_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Flags_Property_u8(ret: *mut basic_string<i8>, value: *const Flags<u8>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Flags_Property_u8_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_MagicNumbersForDivision_u32(
    ret: *mut basic_string<i8>,
    value: *const MagicNumbersForDivision<u32>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_MagicNumbersForDivision_u32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_MagicNumbersForDivision_usize(
    ret: *mut basic_string<i8>,
    value: *const MagicNumbersForDivision<usize>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_MagicNumbersForDivision_usize_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_StackSlot(ret: *mut basic_string<i8>, value: *const Stack_StackSlot) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_StackSlot_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Time(ret: *mut basic_string<i8>, value: *const Time) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Time_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Vector_const_i8(ret: *mut basic_string<i8>, value: *const base_Vector_d161b<i8>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Vector_const_i8_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Vector_const_i32(ret: *mut basic_string<i8>, value: *const base_Vector_d161b<i32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Vector_const_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Vector_const_u8(ret: *mut basic_string<i8>, value: *const base_Vector_d161b<u8>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Vector_const_u8_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Vector_i32(ret: *mut basic_string<i8>, value: *const base_Vector_02473<i32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Vector_i32_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_AllocationSpace(ret: *mut basic_string<i8>, value: *const AllocationSpace) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_AllocationSpace_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_AtomicMemoryOrder(ret: *mut basic_string<i8>, value: *const AtomicMemoryOrder) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_AtomicMemoryOrder_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_BranchHint(ret: *mut basic_string<i8>, value: *const BranchHint) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BranchHint_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ElementsKind(ret: *mut basic_string<i8>, value: *const ElementsKind) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ElementsKind_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ExtendedMapKind(ret: *mut basic_string<i8>, value: *const ExtendedMapKind) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ExtendedMapKind_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_FlagValue_u32(ret: *mut basic_string<i8>, value: *const FlagValue<u32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_FlagValue_u32_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_FunctionSyntaxKind(ret: *mut basic_string<i8>, value: *const FunctionSyntaxKind) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_FunctionSyntaxKind_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_InstanceType(ret: *mut basic_string<i8>, value: *const InstanceType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_InstanceType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_LanguageMode(ret: *mut basic_string<i8>, value: *const LanguageMode) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_LanguageMode_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_MachineRepresentation(ret: *mut basic_string<i8>, value: *const MachineRepresentation) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_MachineRepresentation_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_MachineType(ret: *mut basic_string<i8>, value: *const MachineType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_MachineType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ParseRestriction(ret: *mut basic_string<i8>, value: *const ParseRestriction) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ParseRestriction_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_FunctionId(ret: *mut basic_string<i8>, value: *const Runtime_FunctionId) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_FunctionId_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Flags(ret: *mut basic_string<i8>, value: *const ScopeInfo_Flags) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Flags_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ScopeType(ret: *mut basic_string<i8>, value: *const ScopeType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ScopeType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Tagged_HeapObject(ret: *mut basic_string<i8>, value: *const Tagged_HeapObject) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Tagged_HeapObject_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Tagged_Object(ret: *mut basic_string<i8>, value: *const Tagged_Object) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Tagged_Object_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Tagged_Smi(ret: *mut basic_string<i8>, value: *const Tagged_Smi) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Tagged_Smi_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Tagged_Number(ret: *mut basic_string<i8>, value: *const Tagged_Number) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Tagged_Number_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_VariableAllocationInfo(ret: *mut basic_string<i8>, value: *const VariableAllocationInfo) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_VariableAllocationInfo_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_AddressingMode(ret: *mut basic_string<i8>, value: *const AddressingMode) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_AddressingMode_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ArchOpcode(ret: *mut basic_string<i8>, value: *const ArchOpcode) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ArchOpcode_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_DeoptimizeParameters(ret: *mut basic_string<i8>, value: *const DeoptimizeParameters) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_DeoptimizeParameters_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ElementAccess(ret: *mut basic_string<i8>, value: *const ElementAccess) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ElementAccess_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_FlagsCondition(ret: *mut basic_string<i8>, value: *const FlagsCondition) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_FlagsCondition_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_FlagsMode(ret: *mut basic_string<i8>, value: *const FlagsMode) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_FlagsMode_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_FrameStateInfo(ret: *mut basic_string<i8>, value: *const FrameStateInfo) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_FrameStateInfo_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_IfValueParameters(ret: *mut basic_string<i8>, value: *const IfValueParameters) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_IfValueParameters_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Value(ret: *mut basic_string<i8>, value: *const IrOpcode_Value) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Value_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_NumberOperationHint(ret: *mut basic_string<i8>, value: *const NumberOperationHint) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_NumberOperationHint_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_StoreRepresentation(ret: *mut basic_string<i8>, value: *const StoreRepresentation) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_StoreRepresentation_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_WasmTypeCheckConfig(ret: *mut basic_string<i8>, value: *const WasmTypeCheckConfig) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_WasmTypeCheckConfig_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_WriteBarrierKind(ret: *mut basic_string<i8>, value: *const WriteBarrierKind) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_WriteBarrierKind_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_SharedOperator_SharedOperator_ref_1230_97d27(
    ret: *mut basic_string<i8>,
    value: *const SharedOperator,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_SharedOperator_ref_ostream_ptr_3f0d4(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_SharedOperator_SharedOperator_ref_1230_5b2bb(
    ret: *mut basic_string<i8>,
    value: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_SharedOperator_ref_ostream_ptr_7faa2(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_PureOperator(ret: *mut basic_string<i8>, value: *const PureOperator) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_PureOperator_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_BinaryOperation(ret: *mut basic_string<i8>, value: *const BinaryOperation) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BinaryOperation_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_LoadWithToInt64Extension(
    ret: *mut basic_string<i8>,
    value: *const LoadWithToInt64Extension,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_LoadWithToInt64Extension_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_MemoryAccess(ret: *mut basic_string<i8>, value: *const MemoryAccess) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_MemoryAccess_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_AddOrSub128(ret: *mut basic_string<i8>, value: *const AddOrSub128) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_AddOrSub128_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_BlockIndex(ret: *mut basic_string<i8>, value: *const BlockIndex) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BlockIndex_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_BoundedLoop(ret: *mut basic_string<i8>, value: *const BoundedLoop) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BoundedLoop_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_BoundedPartialLoop(ret: *mut basic_string<i8>, value: *const BoundedPartialLoop) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_BoundedPartialLoop_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Kind(ret: *mut basic_string<i8>, value: *const ComparisonOp_Kind) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Kind_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_MemoryRepresentation(ret: *mut basic_string<i8>, value: *const MemoryRepresentation) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_MemoryRepresentation_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_OpIndex(ret: *mut basic_string<i8>, value: *const OpIndex) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_OpIndex_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_OverflowBinopOp(ret: *mut basic_string<i8>, value: *const OverflowBinopOp) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_OverflowBinopOp_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_RegisterRepresentation(ret: *mut basic_string<i8>, value: *const RegisterRepresentation) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_RegisterRepresentation_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Type(ret: *mut basic_string<i8>, value: *const Type) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Type_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Bytecode(ret: *mut basic_string<i8>, value: *const Bytecode) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_Bytecode_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_OperandScale(ret: *mut basic_string<i8>, value: *const OperandScale) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_OperandScale_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_SourcePosition(ret: *mut basic_string<i8>, value: *const SourcePosition) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_SourcePosition_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_AddressType(ret: *mut basic_string<i8>, value: *const AddressType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_AddressType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_CanonicalTypeIndex(ret: *mut basic_string<i8>, value: *const CanonicalTypeIndex) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_CanonicalTypeIndex_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_IndependentHeapType(ret: *mut basic_string<i8>, value: *const IndependentHeapType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_IndependentHeapType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_IndependentValueType(ret: *mut basic_string<i8>, value: *const IndependentValueType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_IndependentValueType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_LiftoffRegList(ret: *mut basic_string<i8>, value: *const LiftoffRegList) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_LiftoffRegList_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ValueType(ret: *mut basic_string<i8>, value: *const ValueType) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_ValueType_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_fn_fn_ref_1230_32067(
    ret: *mut basic_string<i8>,
    value: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_fn_ref_ostream_ptr_e69f3(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_fn_fn_ref_1230_9fb1f(
    ret: *mut basic_string<i8>,
    value: *const Option<unsafe fn(*mut rt::c_void)>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_fn_ref_ostream_ptr_06900(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_fn_fn_ref_1230_3025e(
    ret: *mut basic_string<i8>,
    value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_fn_ref_ostream_ptr_e69f3(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u32(ret: *mut basic_string<i8>, value: *const u32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_u32_ref_ostream_ptr_e81f7(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_usize(ret: *mut basic_string<i8>, value: *const usize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_usize_ref_ostream_ptr_47b50(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}
