//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, StmtSpec, SyntheticModuleKind,
    ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__utility::element_count::__element_count;
use crate::lib::array::array_i32_4;
use crate::lib::string_view::string_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::handles::handles::{Handle_FixedArray, Handle_JSArray};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::earley_parser::Symbol;
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

// Because of __is_trivially_equality_comparable_v we know that comparing the object representations is equivalent
// to a std::memcmp(...) == 0. Since we have multiple objects contiguously in memory, we can call memcmp once instead
// of invoking it on every object individually.
#[inline]
pub unsafe fn __constexpr_memcmp_equal_ScopeType_ScopeType(
    __lhs: *const ScopeIterator_ScopeType,
    __rhs: *const ScopeIterator_ScopeType,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(
        __lhs as *const rt::c_void,
        __rhs as *const rt::c_void,
        count.wrapping_mul(size_of::<ScopeIterator_ScopeType>()),
    ) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_SnapshotScopeId_SnapshotScopeId(
    __lhs: *const SnapshotScopeId,
    __rhs: *const SnapshotScopeId,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<SnapshotScopeId>()))
        == 0
}

#[inline]
pub unsafe fn __constexpr_memchr_8826(
    __str: *const DefaultExportKind,
    mut __value: DefaultExportKind,
    __count: usize,
) -> *const DefaultExportKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const DefaultExportKind
}

#[inline]
pub unsafe fn __constexpr_memchr_f1e3(
    __str: *const DriverActionKind,
    mut __value: DriverActionKind,
    __count: usize,
) -> *const DriverActionKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const DriverActionKind
}

#[inline]
pub unsafe fn __constexpr_memchr_const_EdgeKind_EdgeKind(
    __str: *const EdgeKind,
    mut __value: EdgeKind,
    __count: usize,
) -> *const EdgeKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const EdgeKind
}

#[inline]
pub unsafe fn __constexpr_memchr_const_OpKind_OpKind(
    __str: *const OpKind,
    mut __value: OpKind,
    __count: usize,
) -> *const OpKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const OpKind
}

#[inline]
pub unsafe fn __constexpr_memchr_ba51(
    __str: *const SyntheticModuleKind,
    mut __value: SyntheticModuleKind,
    __count: usize,
) -> *const SyntheticModuleKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const SyntheticModuleKind
}

#[inline]
pub unsafe fn __constexpr_memchr_8270(
    __str: *const ThenSettleKind,
    mut __value: ThenSettleKind,
    __count: usize,
) -> *const ThenSettleKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const ThenSettleKind
}

#[inline]
pub unsafe fn __constexpr_memchr_const_WrapperKind_WrapperKind(
    __str: *const WrapperKind,
    mut __value: WrapperKind,
    __count: usize,
) -> *const WrapperKind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const WrapperKind
}

#[inline]
pub unsafe fn __constexpr_memchr_const_Nullability_Nullability(
    __str: *const Nullability,
    mut __value: Nullability,
    __count: usize,
) -> *const Nullability {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const Nullability
}

#[inline]
pub unsafe fn __constexpr_memmove_GenerationLimit_46ec(
    __dest: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __src: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __n: __element_count,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_39d0(
    __dest: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __src: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __n: __element_count,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_OldLimit_const_OldLimit(
    __dest: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __src: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __n: __element_count,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_YoungLimit_const_YoungLimit(
    __dest: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __src: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __n: __element_count,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CustomSpaceIndex_df1d(
    __dest: *mut CustomSpaceIndex,
    __src: *const CustomSpaceIndex,
    __n: __element_count,
) -> *mut CustomSpaceIndex {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<CustomSpaceIndex>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_5586(
    __dest: *mut ElementOfImplCorpusType,
    __src: *const ElementOfImplCorpusType,
    __n: __element_count,
) -> *mut ElementOfImplCorpusType {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ElementOfImplCorpusType>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_FuzzTest_ptr_FuzzTest_ptr(
    __dest: *mut *mut FuzzTest,
    __src: *mut *mut FuzzTest,
    __n: __element_count,
) -> *mut *mut FuzzTest {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut FuzzTest>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Input_ptr_Input_ptr(
    __dest: *mut *mut FuzzTestFuzzerImpl_Input,
    __src: *mut *mut FuzzTestFuzzerImpl_Input,
    __n: __element_count,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut FuzzTestFuzzerImpl_Input>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Edge_const_Edge(
    __dest: *mut RegexpDFA_Edge,
    __src: *const RegexpDFA_Edge,
    __n: __element_count,
) -> *mut RegexpDFA_Edge {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<RegexpDFA_Edge>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Edge_Edge(
    __dest: *mut RegexpDFA_Edge,
    __src: *mut RegexpDFA_Edge,
    __n: __element_count,
) -> *mut RegexpDFA_Edge {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<RegexpDFA_Edge>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_State_ptr_ptr_State_ptr_ptr(
    __dest: *mut *mut *mut DFA_State,
    __src: *mut *mut *mut DFA_State,
    __n: __element_count,
) -> *mut *mut *mut DFA_State {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut DFA_State>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Thread_ptr_Thread_ptr(
    __dest: *mut *mut NFA_Thread,
    __src: *mut *mut NFA_Thread,
    __n: __element_count,
) -> *mut *mut NFA_Thread {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut NFA_Thread>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr___element_count_2_282cb(
    __dest: *mut SparseArray_i32_IndexValue,
    __src: *mut SparseArray_i32_IndexValue,
    __n: __element_count,
) -> *mut SparseArray_i32_IndexValue {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SparseArray_i32_IndexValue>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr___element_count_2_0412c(
    __dest: *mut SparseArray_Thread_ptr_IndexValue,
    __src: *mut SparseArray_Thread_ptr_IndexValue,
    __n: __element_count,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SparseArray_Thread_ptr_IndexValue>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a549(
    __dest: *mut *mut WalkState_bool,
    __src: *mut *mut WalkState_bool,
    __n: __element_count,
) -> *mut *mut WalkState_bool {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut WalkState_bool>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_661e(
    __dest: *mut *mut WalkState_i32,
    __src: *mut *mut WalkState_i32,
    __n: __element_count,
) -> *mut *mut WalkState_i32 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut WalkState_i32>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_634e(
    __dest: *mut *mut WalkState_Frag,
    __src: *mut *mut WalkState_Frag,
    __n: __element_count,
) -> *mut *mut WalkState_Frag {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut WalkState_Frag>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6735(
    __dest: *mut *mut WalkState_Info_ptr,
    __src: *mut *mut WalkState_Info_ptr,
    __n: __element_count,
) -> *mut *mut WalkState_Info_ptr {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut WalkState_Info_ptr>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_bdfc(
    __dest: *mut *mut WalkState_Regexp_ptr,
    __src: *mut *mut WalkState_Regexp_ptr,
    __n: __element_count,
) -> *mut *mut WalkState_Regexp_ptr {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut WalkState_Regexp_ptr>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i16_const_i16(__dest: *mut i16, __src: *const i16, __n: __element_count) -> *mut i16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i16_i16(__dest: *mut i16, __src: *mut i16, __n: __element_count) -> *mut i16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i8_const_i8(__dest: *mut i8, __src: *const i8, __n: __element_count) -> *mut i8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_f64_8_const_array_f64_8(
    __dest: *mut array_f64_8,
    __src: *const array_f64_8,
    __n: __element_count,
) -> *mut array_f64_8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_f64_8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_f32_16_const_array_f32_16(
    __dest: *mut array_f32_16,
    __src: *const array_f32_16,
    __n: __element_count,
) -> *mut array_f32_16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_f32_16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_f32_8_const_array_f32_8(
    __dest: *mut array_f32_8,
    __src: *const array_f32_8,
    __n: __element_count,
) -> *mut array_f32_8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_f32_8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_i32_4_const_array_i32_4(
    __dest: *mut array_i32_4,
    __src: *const array_i32_4,
    __n: __element_count,
) -> *mut array_i32_4 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_i32_4>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_i16_16_const_array_i16_16(
    __dest: *mut array_i16_16,
    __src: *const array_i16_16,
    __n: __element_count,
) -> *mut array_i16_16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_i16_16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_i8_32_const_array_i8_32(
    __dest: *mut array_i8_32,
    __src: *const array_i8_32,
    __n: __element_count,
) -> *mut array_i8_32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_i8_32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_u8_16_const_array_u8_16(
    __dest: *mut array_u8_16,
    __src: *const array_u8_16,
    __n: __element_count,
) -> *mut array_u8_16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_u8_16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_u8_32_const_array_u8_32(
    __dest: *mut array_u8_32,
    __src: *const array_u8_32,
    __n: __element_count,
) -> *mut array_u8_32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_u8_32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_usize_12_3cd3(
    __dest: *mut array_usize_12,
    __src: *const array_usize_12,
    __n: __element_count,
) -> *mut array_usize_12 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_usize_12>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_usize_4_12d6(
    __dest: *mut array_usize_4,
    __src: *const array_usize_4,
    __n: __element_count,
) -> *mut array_usize_4 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_usize_4>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_usize_8_5bde(
    __dest: *mut array_usize_8,
    __src: *const array_usize_8,
    __n: __element_count,
) -> *mut array_usize_8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_usize_8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_array_u16_16_const_array_u16_16(
    __dest: *mut array_u16_16,
    __src: *const array_u16_16,
    __n: __element_count,
) -> *mut array_u16_16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<array_u16_16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_string_view_string_view(
    __dest: *mut string_view,
    __src: *mut string_view,
    __n: __element_count,
) -> *mut string_view {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<string_view>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_1bf3(
    __dest: *mut variant_i8_ElementOfImplCorpusType,
    __src: *const variant_i8_ElementOfImplCorpusType,
    __n: __element_count,
) -> *mut variant_i8_ElementOfImplCorpusType {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<variant_i8_ElementOfImplCorpusType>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_af27(
    __dest: *mut variant_ElementOfImplCorpusType_i32,
    __src: *const variant_ElementOfImplCorpusType_i32,
    __n: __element_count,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<variant_ElementOfImplCorpusType_i32>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_81f1(
    __dest: *mut variant_ElementOfImplCorpusType_u32,
    __src: *const variant_ElementOfImplCorpusType_u32,
    __n: __element_count,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<variant_ElementOfImplCorpusType_u32>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_3daf(
    __dest: *mut variant_Flag_Flag,
    __src: *const variant_Flag_Flag,
    __n: __element_count,
) -> *mut variant_Flag_Flag {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<variant_Flag_Flag>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_u16_u16(__dest: *mut u16, __src: *mut u16, __n: __element_count) -> *mut u16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_2311(
    __dest: *mut DefaultExportKind,
    __src: *const DefaultExportKind,
    __n: __element_count,
) -> *mut DefaultExportKind {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DefaultExportKind>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_DriverActionKind_d78f(
    __dest: *mut DriverActionKind,
    __src: *const DriverActionKind,
    __n: __element_count,
) -> *mut DriverActionKind {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DriverActionKind>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_DriverActionSpec_0c1e(
    __dest: *mut DriverActionSpec,
    __src: *mut DriverActionSpec,
    __n: __element_count,
) -> *mut DriverActionSpec {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DriverActionSpec>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_EdgeKind_const_EdgeKind(
    __dest: *mut EdgeKind,
    __src: *const EdgeKind,
    __n: __element_count,
) -> *mut EdgeKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<EdgeKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_EdgeSpec_EdgeSpec(
    __dest: *mut EdgeSpec,
    __src: *mut EdgeSpec,
    __n: __element_count,
) -> *mut EdgeSpec {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<EdgeSpec>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_OpKind_const_OpKind(
    __dest: *mut OpKind,
    __src: *const OpKind,
    __n: __element_count,
) -> *mut OpKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<OpKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_StmtSpec_StmtSpec(
    __dest: *mut StmtSpec,
    __src: *mut StmtSpec,
    __n: __element_count,
) -> *mut StmtSpec {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<StmtSpec>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6a41(
    __dest: *mut SyntheticModuleKind,
    __src: *const SyntheticModuleKind,
    __n: __element_count,
) -> *mut SyntheticModuleKind {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SyntheticModuleKind>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_8ab1(
    __dest: *mut SyntheticModuleKind,
    __src: *mut SyntheticModuleKind,
    __n: __element_count,
) -> *mut SyntheticModuleKind {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SyntheticModuleKind>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ThenSettleKind_b207(
    __dest: *mut ThenSettleKind,
    __src: *const ThenSettleKind,
    __n: __element_count,
) -> *mut ThenSettleKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ThenSettleKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WrapperKind_const_WrapperKind(
    __dest: *mut WrapperKind,
    __src: *const WrapperKind,
    __n: __element_count,
) -> *mut WrapperKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WrapperKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Local_String__c483(
    __dest: *mut Local_String_,
    __src: *const Local_String_,
    __n: __element_count,
) -> *mut Local_String_ {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Local_String_>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MemoryRange_MemoryRange(
    __dest: *mut MemoryRange,
    __src: *mut MemoryRange,
    __n: __element_count,
) -> *mut MemoryRange {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<MemoryRange>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Chunk_const_Chunk(
    __dest: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __src: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __n: __element_count,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count
                .wrapping_sub(1)
                .wrapping_mul(size_of::<ScriptCompiler_FlexibleExternalSourceStream_Chunk>())
                .wrapping_add(28),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SharedFlag_const_SharedFlag(
    __dest: *mut SharedFlag,
    __src: *const SharedFlag,
    __n: __element_count,
) -> *mut SharedFlag {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<SharedFlag>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ScopeType_const_ScopeType(
    __dest: *mut ScopeIterator_ScopeType,
    __src: *const ScopeIterator_ScopeType,
    __n: __element_count,
) -> *mut ScopeIterator_ScopeType {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ScopeIterator_ScopeType>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ObjectRequest_4418(
    __dest: *mut InnerPointerResolutionTest_ObjectRequest,
    __src: *const InnerPointerResolutionTest_ObjectRequest,
    __n: __element_count,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<InnerPointerResolutionTest_ObjectRequest>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotScopeId_a3e3(
    __dest: *mut SnapshotScopeId,
    __src: *const SnapshotScopeId,
    __n: __element_count,
) -> *mut SnapshotScopeId {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SnapshotScopeId>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_FlagAndName_const_FlagAndName(
    __dest: *mut FlagAndName,
    __src: *const FlagAndName,
    __n: __element_count,
) -> *mut FlagAndName {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<FlagAndName>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_80b1(
    __dest: *mut Handle_FixedArray,
    __src: *mut Handle_FixedArray,
    __n: __element_count,
) -> *mut Handle_FixedArray {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Handle_FixedArray>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Handle_JSArray_910b(
    __dest: *mut Handle_JSArray,
    __src: *const Handle_JSArray,
    __n: __element_count,
) -> *mut Handle_JSArray {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Handle_JSArray>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_HeapEntry_ptr_3ed3(
    __dest: *mut *mut HeapEntry,
    __src: *const *mut HeapEntry,
    __n: __element_count,
) -> *mut *mut HeapEntry {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut HeapEntry>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a826(
    __dest: *mut MicrotaskQueueTestConfig,
    __src: *const MicrotaskQueueTestConfig,
    __n: __element_count,
) -> *mut MicrotaskQueueTestConfig {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<MicrotaskQueueTestConfig>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_NumberFormatSpan_6dd6(
    __dest: *mut NumberFormatSpan,
    __src: *const NumberFormatSpan,
    __n: __element_count,
) -> *mut NumberFormatSpan {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<NumberFormatSpan>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_FunctionId_const_FunctionId(
    __dest: *mut Runtime_FunctionId,
    __src: *const Runtime_FunctionId,
    __n: __element_count,
) -> *mut Runtime_FunctionId {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Runtime_FunctionId>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Tagged_Object_c4d7(
    __dest: *mut Tagged_Object,
    __src: *const Tagged_Object,
    __n: __element_count,
) -> *mut Tagged_Object {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Tagged_Object>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ParameterType_c1a5(
    __dest: *mut ParameterType,
    __src: *const ParameterType,
    __n: __element_count,
) -> *mut ParameterType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ParameterType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_AllocatedOperand_201e(
    __dest: *mut AllocatedOperand,
    __src: *const AllocatedOperand,
    __n: __element_count,
) -> *mut AllocatedOperand {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<AllocatedOperand>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ConstantOperand_8e7b(
    __dest: *mut ConstantOperand,
    __src: *const ConstantOperand,
    __n: __element_count,
) -> *mut ConstantOperand {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ConstantOperand>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ElementAccess_0a81(
    __dest: *mut ElementAccess,
    __src: *const ElementAccess,
    __n: __element_count,
) -> *mut ElementAccess {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<ElementAccess>()).wrapping_add(19),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_38a4(
    __dest: *mut *mut *mut FrameStateDescriptor,
    __src: *mut *mut *mut FrameStateDescriptor,
    __n: __element_count,
) -> *mut *mut *mut FrameStateDescriptor {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut FrameStateDescriptor>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_b339(
    __dest: *mut *mut *mut Instruction,
    __src: *mut *mut *mut Instruction,
    __n: __element_count,
) -> *mut *mut *mut Instruction {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut Instruction>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_345c(
    __dest: *mut InstructionOperand,
    __src: *const InstructionOperand,
    __n: __element_count,
) -> *mut InstructionOperand {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<InstructionOperand>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WriteBarrierKind_771e(
    __dest: *mut WriteBarrierKind,
    __src: *const WriteBarrierKind,
    __n: __element_count,
) -> *mut WriteBarrierKind {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<WriteBarrierKind>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SharedOperator_edb7(
    __dest: *mut SharedOperator,
    __src: *const SharedOperator,
    __n: __element_count,
) -> *mut SharedOperator {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<SharedOperator>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SharedOperator_0ea4(
    __dest: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __src: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __n: __element_count,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count
                .wrapping_sub(1)
                .wrapping_mul(size_of::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>())
                .wrapping_add(52),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_PureOperator_const_PureOperator(
    __dest: *mut PureOperator,
    __src: *const PureOperator,
    __n: __element_count,
) -> *mut PureOperator {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<PureOperator>()).wrapping_add(28),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BinaryOperation_cd71(
    __dest: *mut BinaryOperation,
    __src: *const BinaryOperation,
    __n: __element_count,
) -> *mut BinaryOperation {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<BinaryOperation>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_b1be(
    __dest: *mut LoadWithToInt64Extension,
    __src: *const LoadWithToInt64Extension,
    __n: __element_count,
) -> *mut LoadWithToInt64Extension {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<LoadWithToInt64Extension>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MachInst2_const_MachInst2(
    __dest: *mut MachInst2,
    __src: *const MachInst2,
    __n: __element_count,
) -> *mut MachInst2 {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<MachInst2>()).wrapping_add(22),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MemoryAccess_const_MemoryAccess(
    __dest: *mut MemoryAccess,
    __src: *const MemoryAccess,
    __n: __element_count,
) -> *mut MemoryAccess {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<MemoryAccess>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_AddOrSub128_const_AddOrSub128(
    __dest: *mut AddOrSub128,
    __src: *const AddOrSub128,
    __n: __element_count,
) -> *mut AddOrSub128 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<AddOrSub128>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ArchShuffle_const_ArchShuffle(
    __dest: *mut ArchShuffle,
    __src: *const ArchShuffle,
    __n: __element_count,
) -> *mut ArchShuffle {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ArchShuffle>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BoundedLoop_const_BoundedLoop(
    __dest: *mut BoundedLoop,
    __src: *const BoundedLoop,
    __n: __element_count,
) -> *mut BoundedLoop {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<BoundedLoop>()).wrapping_add(36),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6c90(
    __dest: *mut BoundedPartialLoop,
    __src: *const BoundedPartialLoop,
    __n: __element_count,
) -> *mut BoundedPartialLoop {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<BoundedPartialLoop>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Float32Type_const_Float32Type(
    __dest: *mut Float32Type,
    __src: *const Float32Type,
    __n: __element_count,
) -> *mut Float32Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Float32Type>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Float64Type_const_Float64Type(
    __dest: *mut Float64Type,
    __src: *const Float64Type,
    __n: __element_count,
) -> *mut Float64Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Float64Type>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_OverflowBinopOp_6b00(
    __dest: *mut OverflowBinopOp,
    __src: *const OverflowBinopOp,
    __n: __element_count,
) -> *mut OverflowBinopOp {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<OverflowBinopOp>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ed52(
    __dest: *mut ShuffleWithZeroInput,
    __src: *const ShuffleWithZeroInput,
    __n: __element_count,
) -> *mut ShuffleWithZeroInput {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ShuffleWithZeroInput>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_7eec(
    __dest: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __src: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_bool_KeyData_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_46c0(
    __dest: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __src: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_i32_Data_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_338f(
    __dest: *mut *mut SnapshotTable_i32_SnapshotData,
    __src: *mut *mut SnapshotTable_i32_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_i32_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_2408(
    __dest: *mut *mut SnapshotTableEntry_bool_KeyData,
    __src: *mut *mut SnapshotTableEntry_bool_KeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_bool_KeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_8d17(
    __dest: *mut *mut SnapshotTableEntry_i32_Data,
    __src: *mut *mut SnapshotTableEntry_i32_Data,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_i32_Data>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_4ba1(
    __dest: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_i32_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SwizzleConstants_e7eb(
    __dest: *mut SwizzleConstants,
    __src: *const SwizzleConstants,
    __n: __element_count,
) -> *mut SwizzleConstants {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SwizzleConstants>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Word32Type_const_Word32Type(
    __dest: *mut Word32Type,
    __src: *const Word32Type,
    __n: __element_count,
) -> *mut Word32Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Word32Type>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Word64Type_const_Word64Type(
    __dest: *mut Word64Type,
    __src: *const Word64Type,
    __n: __element_count,
) -> *mut Word64Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Word64Type>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Flag_const_Flag(
    __dest: *mut Flag,
    __src: *const Flag,
    __n: __element_count,
) -> *mut Flag {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Flag>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Node_ptr_const_Node_ptr(
    __dest: *mut *mut Node,
    __src: *const *mut Node,
    __n: __element_count,
) -> *mut *mut Node {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Node>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Symbol_ptr_const_Symbol_ptr(
    __dest: *mut *mut Symbol,
    __src: *const *mut Symbol,
    __n: __element_count,
) -> *mut *mut Symbol {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Symbol>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_AddressType_const_AddressType(
    __dest: *mut AddressType,
    __src: *const AddressType,
    __n: __element_count,
) -> *mut AddressType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<AddressType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CompileType_const_CompileType(
    __dest: *mut CompileType,
    __src: *const CompileType,
    __n: __element_count,
) -> *mut CompileType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<CompileType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Value_const_Value(
    __dest: *mut DebugSideTable_Entry_Value,
    __src: *const DebugSideTable_Entry_Value,
    __n: __element_count,
) -> *mut DebugSideTable_Entry_Value {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DebugSideTable_Entry_Value>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_FuzzBinopOp_FuzzBinopOp(
    __dest: *mut FuzzBinopOp,
    __src: *mut FuzzBinopOp,
    __n: __element_count,
) -> *mut FuzzBinopOp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<FuzzBinopOp>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ce58(
    __dest: *mut FuzzExtMulPairwiseTree,
    __src: *const FuzzExtMulPairwiseTree,
    __n: __element_count,
) -> *mut FuzzExtMulPairwiseTree {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<FuzzExtMulPairwiseTree>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_GenericKind_const_GenericKind(
    __dest: *mut GenericKind,
    __src: *const GenericKind,
    __n: __element_count,
) -> *mut GenericKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<GenericKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_GenericKind_GenericKind(
    __dest: *mut GenericKind,
    __src: *mut GenericKind,
    __n: __element_count,
) -> *mut GenericKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<GenericKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Nullability_const_Nullability(
    __dest: *mut Nullability,
    __src: *const Nullability,
    __n: __element_count,
) -> *mut Nullability {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Nullability>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_TrapHandlerStyle_4fea(
    __dest: *mut TrapHandlerStyle,
    __src: *const TrapHandlerStyle,
    __n: __element_count,
) -> *mut TrapHandlerStyle {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<TrapHandlerStyle>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmCodeRange_6401(
    __dest: *mut WasmCodeRange,
    __src: *const WasmCodeRange,
    __n: __element_count,
) -> *mut WasmCodeRange {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmCodeRange>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmOpcode_const_WasmOpcode(
    __dest: *mut WasmOpcode,
    __src: *const WasmOpcode,
    __n: __element_count,
) -> *mut WasmOpcode {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmOpcode>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmOpcode_WasmOpcode(
    __dest: *mut WasmOpcode,
    __src: *mut WasmOpcode,
    __n: __element_count,
) -> *mut WasmOpcode {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmOpcode>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmValue_const_WasmValue(
    __dest: *mut WasmValue,
    __src: *const WasmValue,
    __n: __element_count,
) -> *mut WasmValue {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmValue>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmValue_WasmValue(
    __dest: *mut WasmValue,
    __src: *mut WasmValue,
    __n: __element_count,
) -> *mut WasmValue {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmValue>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_FieldType_const_FieldType(
    __dest: *mut FieldType,
    __src: *const FieldType,
    __n: __element_count,
) -> *mut FieldType {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<FieldType>()).wrapping_add(29),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_FieldType_FieldType(
    __dest: *mut FieldType,
    __src: *mut FieldType,
    __n: __element_count,
) -> *mut FieldType {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<FieldType>()).wrapping_add(29),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ValType_const_ValType(
    __dest: *mut ValType,
    __src: *const ValType,
    __n: __element_count,
) -> *mut ValType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ValType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ValType_ValType(
    __dest: *mut ValType,
    __src: *mut ValType,
    __n: __element_count,
) -> *mut ValType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ValType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_void_ptr_void_ptr(
    __dest: *mut *mut rt::c_void,
    __src: *mut *mut rt::c_void,
    __n: __element_count,
) -> *mut *mut rt::c_void {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut rt::c_void>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_void_ptr_const_void_ptr(
    __dest: *mut *mut rt::c_void,
    __src: *const *mut rt::c_void,
    __n: __element_count,
) -> *mut *mut rt::c_void {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut rt::c_void>()),
    );
    __dest
}
