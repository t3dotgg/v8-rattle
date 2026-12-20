// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::builtin_definitions::builtin;
use crate::lib::string_view::string_view;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};
use crate::src::codegen::signature::{FunctionSig, LocationSignature};
use crate::src::common::globals::{kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash, repl_mode};
use crate::src::compiler::backend::instruction::{
    InstructionBlock, InstructionOperand, InstructionSequence, ParallelMove, PhiInstruction, RpoNumber,
};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, TopLevelLiveRange, UsePosition, UsePositionHintType,
};
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptor_Flag, CallDescriptor_Kind};
use crate::src::compiler::operator::Operator_Property;
use crate::src::compiler::raw_machine_assembler::RawMachineLabel;
use crate::src::copies::base::flags::{Flags, Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_BytecodeArray, Handle_SharedFunctionInfo};
use crate::src::handles::maybe_handles::MaybeHandle_BytecodeArray;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizer_BytecodeWriter,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::regexp::regexp_nodes::{EndNode, EndNode_Action};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy, ZoneObject};
use crate::src::zone::zone_containers::{ZoneMap_i32_i32, ZoneVector_InstructionBlock_ptr};
use crate::src::zone::zone_list::ZoneList_CharacterRange;
use crate::test_::common::c_signature::CSignature;
use crate::test_::common::copies::lib::__tree::__tree_node___value_type_i32_u32_void_ptr;
use crate::test_::common::node_observer_tester::{CreationObserver, ModificationObserver};
use crate::test_::shared::copies::lib::__functional::function::{__Cr_function_fn_83bf0, __Cr_function_fn_addf3};
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    TestSloppyEqualityFactory_JSEqual_Lambda, TestSloppyEqualityFactory_OperatorChange_Lambda_46,
    TestSloppyEqualityFactory_OperatorChange_Lambda_49, TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
};
use crate::test_::unittests::compiler::value_numbering_reducer_unittest::TestOperator;
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::{
    __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_3a592,
    __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_41a2d,
    __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_d6d03,
};
use crate::test_::unittests::copies::lib::list::__list_node_i32_void_ptr;
use crate::test_::unittests::copies::src::base::vector::{
    Vector_i32_ptr, base_Vector_Entry_0c17b, base_Vector_Entry_8ef97, base_Vector_Entry_95733,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::{
    GraphVisitor_cea6_BlockToClone, GraphVisitor_e067_BlockToClone,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData,
    SnapshotTable_i32_LogEntry, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194_Entry;
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Leaf;
use crate::test_::unittests::copies::src::zone::zone_containers::{ZoneMap_i32_u32, ZoneVector_Case};
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};

impl Zone {
    // Allocate 'size' bytes of uninitialized memory in the Zone; expands the Zone
    // by allocating new segments of memory on demand using AccountingAllocator
    // (see AccountingAllocator::AllocateSegment()).
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the provided TypeTag type.
    #[inline]
    pub unsafe fn Allocate_i32(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate___list_node_i32_void_ptr_array(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_a833(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_Vector_i32_ptr(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_CopyAssignable_array(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Buffer_usize_55_bf5c1(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Buffer_usize_55_04779(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_MoveAssignable_array(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_NotAssignable_array(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_OptimizedCompilationInfo(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_FunctionSig(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_Trivial_array(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_ZoneMap_i32_i32(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_ZoneMap_i32_u32(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_ZoneTestTag(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_ZoneVector_Case(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_CSignature(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_CreationObserver(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_ModificationObserver(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_FocusedTree_usize_55_29740(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_FocusedTree_usize_55_140f6(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_BlockToClone_array_usize_55_ec186(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_BlockToClone_array_usize_55_2863a(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Entry_ptr_array_usize_55_2f3b4(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Entry_array_usize_55_9f6d1(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Entry_ptr_array_usize_55_38e6a(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Entry_array_usize_55_2319b(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LogEntry_array_usize_55_89a51(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_SnapshotData_ptr_array_usize_55_3a70d(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_SnapshotData_array_usize_55_db34a(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_SnapshotData_ptr_array_usize_55_63750(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_SnapshotData_array_usize_55_fc4f5(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LogEntry_array_usize_55_da14c(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_SnapshotData_ptr_array_usize_55_1c36e(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_SnapshotData_array_usize_55_95884(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_7244(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_1f1a(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_b9d2(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_66ef(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_4840(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_449e(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Entry_ptr_array_usize_55_be847(
        this: *mut Self,
        mut size: usize,
    ) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Entry_array_usize_55_fdd01(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_TestOperator(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_Leaf_usize_55_71eb8(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_InternalNode_usize_55_61352(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LeafNode_usize_55_be527(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_InternalNode_usize_55_f7282(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LeafNode_usize_55_11119(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_InternalNode_usize_55_90ad5(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LeafNode_usize_55_2474e(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_InternalNode_usize_55_656ac(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LeafNode_usize_55_6a0f5(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_InternalNode_usize_55_50907(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn internal_Allocate_LeafNode_usize_55_5aa8a(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_ZoneBuffer(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    #[inline]
    pub unsafe fn Allocate_void(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    // Allocates memory for T instance and constructs object by calling respective
    // Args... constructor.
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the T type.
    #[inline]
    pub unsafe fn New_i32_i32_ref(this: *mut Self, args: *mut i32) -> *mut i32 {
        let memory = Self::Allocate_i32(this, size_of::<i32>());
        rt::new_at(memory as *mut i32, *args)
    }

    #[inline]
    pub unsafe fn New_Vector_i32_ptr_026d(
        this: *mut Self,
        args: *mut *mut *mut i32,
        args_2: *mut usize,
    ) -> *mut Vector_i32_ptr {
        let memory = Self::Allocate_Vector_i32_ptr(this, size_of::<Vector_i32_ptr>());
        rt::new_at(memory as *mut Vector_i32_ptr, Vector_i32_ptr::new(*args, *args_2))
    }

    #[inline]
    pub unsafe fn New_DeclarationScope_e7a0(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut *mut AstValueFactory,
    ) -> *mut DeclarationScope {
        let memory = Self::Allocate_DeclarationScope(this, size_of::<DeclarationScope>());
        let p_1 = ZoneObject::op_new(size_of::<DeclarationScope>(), memory) as *mut DeclarationScope;
        DeclarationScope::ctor(p_1, *args, *args_2, repl_mode::kNo);
        p_1
    }

    #[inline]
    pub unsafe fn New_30e0(
        this: *mut Self,
        args: *const [i8; 8],
        args_2: *mut *mut Self,
        args_3: *mut CodeKind,
    ) -> *mut OptimizedCompilationInfo {
        let memory = Self::Allocate_OptimizedCompilationInfo(this, size_of::<OptimizedCompilationInfo>());
        let p_1 = memory as *mut OptimizedCompilationInfo;
        OptimizedCompilationInfo::ctor(
            p_1,
            string_view::__Cr_new_i8_ptr_1bb49(args as *const i8),
            *args_2,
            *args_3,
            builtin::NoBuiltinId,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_FunctionSig_814d(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut usize,
        args_3: *mut *mut ValueType,
    ) -> *mut FunctionSig {
        let memory = Self::Allocate_FunctionSig(this, size_of::<FunctionSig>());
        rt::new_at(
            ZoneObject::op_new(size_of::<FunctionSig>(), memory) as *mut FunctionSig,
            FunctionSig::new(*args, *args_2, *args_3),
        )
    }

    #[inline]
    pub unsafe fn New_d2c2(this: *mut Self, args: *mut i32, args_2: *mut *mut Self) -> *mut ZoneList_CharacterRange {
        let memory = Self::Allocate_ZoneList_CharacterRange(this, size_of::<ZoneList_CharacterRange>());
        rt::new_at(
            ZoneObject::op_new(size_of::<ZoneList_CharacterRange>(), memory) as *mut ZoneList_CharacterRange,
            ZoneList_CharacterRange::new(*args, *args_2),
        )
    }

    #[inline]
    pub unsafe fn New_ZoneMap_i32_i32_Zone_ptr_ref(this: *mut Self, args: *mut *mut Self) -> *mut ZoneMap_i32_i32 {
        let memory = Self::Allocate_ZoneMap_i32_i32(this, size_of::<ZoneMap_i32_i32>());
        let p_1 = memory as *mut ZoneMap_i32_i32;
        ZoneMap_i32_i32::ctor(p_1, *args);
        p_1
    }

    #[inline]
    pub unsafe fn New_ZoneMap_i32_u32_Zone_ptr_ref(this: *mut Self, args: *mut *mut Self) -> *mut ZoneMap_i32_u32 {
        let memory = Self::Allocate_ZoneMap_i32_u32(this, size_of::<ZoneMap_i32_u32>());
        let p_1 = memory as *mut ZoneMap_i32_u32;
        ZoneMap_i32_u32::ctor(p_1, *args);
        p_1
    }

    #[inline]
    pub unsafe fn New_ZoneVector_Case_Zone_ptr(this: *mut Self, args: *mut *mut Self) -> *mut ZoneVector_Case {
        let memory = Self::Allocate_ZoneVector_Case(this, size_of::<ZoneVector_Case>());
        rt::new_at(memory as *mut ZoneVector_Case, ZoneVector_Case::new(*args))
    }

    #[inline]
    pub unsafe fn New_CSignature_48af(
        this: *mut Self,
        args: *mut usize,
        args_2: *const usize,
        args_3: *mut *mut MachineType,
    ) -> *mut CSignature {
        let memory = Self::Allocate_CSignature(this, size_of::<CSignature>());
        rt::new_at(
            ZoneObject::op_new(size_of::<CSignature>(), memory) as *mut CSignature,
            CSignature::new(*args, *args_2, *args_3),
        )
    }

    #[inline]
    pub unsafe fn New_CallDescriptor_dfc9(
        this: *mut Self,
        args: *mut CallDescriptor_Kind,
        args_2: *mut CodeEntrypointTag,
        args_3: *mut MachineType,
        args_4: *mut LinkageLocation,
        args_5: *mut *mut LocationSignature,
        args_6: *mut i32,
        args_7: *mut Operator_Property,
        args_8: *const RegListBase_Register,
        args_9: *const RegListBase_XMMRegister,
        args_10: *mut CallDescriptor_Flag,
        args_11: *const [i8; 7],
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate_CallDescriptor(this, size_of::<CallDescriptor>());
        let p_1 = ZoneObject::op_new(size_of::<CallDescriptor>(), memory) as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6 as usize,
            Flags_Property_u8::new_Property(*args_7),
            *args_8,
            *args_9,
            base_Flags_Flag_u32_e813d::new_Flag(*args_10),
            args_11 as *const i8,
            RegListBase_Register::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_CallDescriptor_2087(
        this: *mut Self,
        args: *mut CallDescriptor_Kind,
        args_2: *mut CodeEntrypointTag,
        args_3: *mut MachineType,
        args_4: *mut LinkageLocation,
        args_5: *mut *mut LocationSignature,
        args_6: *mut i32,
        args_7: *mut Operator_Property,
        args_8: *const RegListBase_Register,
        args_9: *const RegListBase_XMMRegister,
        args_10: *mut CallDescriptor_Flag,
        args_11: *const [i8; 18],
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate_CallDescriptor(this, size_of::<CallDescriptor>());
        let p_1 = ZoneObject::op_new(size_of::<CallDescriptor>(), memory) as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6 as usize,
            Flags_Property_u8::new_Property(*args_7),
            *args_8,
            *args_9,
            base_Flags_Flag_u32_e813d::new_Flag(*args_10),
            args_11 as *const i8,
            RegListBase_Register::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_CallDescriptor_bcb4(
        this: *mut Self,
        args: *mut CallDescriptor_Kind,
        args_2: *mut CodeEntrypointTag,
        args_3: *mut MachineType,
        args_4: *mut LinkageLocation,
        args_5: *mut *mut LocationSignature,
        args_6: *const i32,
        args_7: *mut Operator_Property,
        args_8: *const RegListBase_Register,
        args_9: *const RegListBase_XMMRegister,
        args_10: *mut CallDescriptor_Flag,
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate_CallDescriptor(this, size_of::<CallDescriptor>());
        let p_1 = ZoneObject::op_new(size_of::<CallDescriptor>(), memory) as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6 as usize,
            Flags_Property_u8::new_Property(*args_7),
            *args_8,
            *args_9,
            base_Flags_Flag_u32_e813d::new_Flag(*args_10),
            rt::EMPTY.as_ptr(),
            RegListBase_Register::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_CallDescriptor_1b0f(
        this: *mut Self,
        args: *mut CallDescriptor_Kind,
        args_2: *mut CodeEntrypointTag,
        args_3: *mut MachineType,
        args_4: *mut LinkageLocation,
        args_5: *mut *mut LocationSignature,
        args_6: *mut usize,
        args_7: *mut Operator_Property,
        args_8: *const RegListBase_Register,
        args_9: *const RegListBase_XMMRegister,
        args_10: *mut CallDescriptor_Flag,
        args_11: *const [i8; 15],
        args_12: *mut RegListBase_Register,
        args_13: *mut usize,
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate_CallDescriptor(this, size_of::<CallDescriptor>());
        let p_1 = ZoneObject::op_new(size_of::<CallDescriptor>(), memory) as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6,
            Flags_Property_u8::new_Property(*args_7),
            *args_8,
            *args_9,
            base_Flags_Flag_u32_e813d::new_Flag(*args_10),
            args_11 as *const i8,
            *args_12,
            *args_13,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_CallDescriptor_ad5d(
        this: *mut Self,
        args: *mut CallDescriptor_Kind,
        args_2: *mut CodeEntrypointTag,
        args_3: *mut MachineType,
        args_4: *mut LinkageLocation,
        args_5: *mut *mut LocationSignature,
        args_6: *mut i32,
        args_7: *mut Operator_Property,
        args_8: *const RegListBase_Register,
        args_9: *const RegListBase_XMMRegister,
        args_10: *mut CallDescriptor_Flag,
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate_CallDescriptor(this, size_of::<CallDescriptor>());
        let p_1 = ZoneObject::op_new(size_of::<CallDescriptor>(), memory) as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6 as usize,
            Flags_Property_u8::new_Property(*args_7),
            *args_8,
            *args_9,
            base_Flags_Flag_u32_e813d::new_Flag(*args_10),
            rt::EMPTY.as_ptr(),
            RegListBase_Register::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_CallDescriptor_bc7f(
        this: *mut Self,
        args: *mut CallDescriptor_Kind,
        args_2: *mut CodeEntrypointTag,
        args_3: *mut MachineType,
        args_4: *mut LinkageLocation,
        args_5: *mut *mut LocationSignature,
        args_6: *mut i32,
        args_7: *mut Operator_Property,
        args_8: *mut RegListBase_Register,
        args_9: *mut RegListBase_XMMRegister,
        args_10: *mut CallDescriptor_Flag,
        args_11: *const [i8; 15],
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate_CallDescriptor(this, size_of::<CallDescriptor>());
        let p_1 = ZoneObject::op_new(size_of::<CallDescriptor>(), memory) as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6 as usize,
            Flags_Property_u8::new_Property(*args_7),
            *args_8,
            *args_9,
            base_Flags_Flag_u32_e813d::new_Flag(*args_10),
            args_11 as *const i8,
            RegListBase_Register::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        );
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_CreationObserver_Lambda_Lambda_ref_102_8c86f(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
    ) -> *mut CreationObserver {
        let memory = Self::Allocate_CreationObserver(this, size_of::<CreationObserver>());
        {
            rt::large_temp!(t_2, __Cr_function_fn_addf3);
            rt::new_at(
                ZoneObject::op_new(size_of::<CreationObserver>(), memory) as *mut CreationObserver,
                CreationObserver::new({
                    __Cr_function_fn_addf3::__Cr_ctor_Lambda_void_Lambda_647_4dc1f(t_2.p(), *args);
                    t_2.live()
                }),
            )
        }
    }

    #[inline]
    pub unsafe fn internal_New_CreationObserver_Lambda_Lambda_ref_102_acc3e(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactory_JSEqual_Lambda,
    ) -> *mut CreationObserver {
        let memory = Self::Allocate_CreationObserver(this, size_of::<CreationObserver>());
        {
            rt::large_temp!(t_2, __Cr_function_fn_addf3);
            rt::new_at(
                ZoneObject::op_new(size_of::<CreationObserver>(), memory) as *mut CreationObserver,
                CreationObserver::new({
                    __Cr_function_fn_addf3::__Cr_ctor_Lambda_void_Lambda_647_479c6(t_2.p(), *args);
                    t_2.live()
                }),
            )
        }
    }

    #[inline]
    pub unsafe fn New_3f69(
        this: *mut Self,
        args: *mut FrameStateType,
        args_2: *mut i32,
        args_3: *mut i32,
        args_4: *mut i32,
        args_5: *mut Handle_SharedFunctionInfo,
        args_6: *mut Handle_BytecodeArray,
    ) -> *mut FrameStateFunctionInfo {
        let memory = Self::Allocate_FrameStateFunctionInfo(this, size_of::<FrameStateFunctionInfo>());
        rt::new_at(
            memory as *mut FrameStateFunctionInfo,
            FrameStateFunctionInfo::new(
                *args,
                *args_2 as u16,
                *args_3 as u16,
                *args_4,
                *args_5,
                MaybeHandle_BytecodeArray::new_BytecodeArray(*args_6),
                0,
                u32::MAX,
            ),
        )
    }

    #[inline]
    pub unsafe fn New_c5c8(
        this: *mut Self,
        args: *mut FrameStateType,
        args_2: *mut u16,
        args_3: *const u16,
        args_4: *mut i32,
        args_5: *mut Handle_SharedFunctionInfo,
        args_6: *mut Handle_BytecodeArray,
    ) -> *mut FrameStateFunctionInfo {
        let memory = Self::Allocate_FrameStateFunctionInfo(this, size_of::<FrameStateFunctionInfo>());
        rt::new_at(
            memory as *mut FrameStateFunctionInfo,
            FrameStateFunctionInfo::new(
                *args,
                *args_2,
                *args_3,
                *args_4,
                *args_5,
                MaybeHandle_BytecodeArray::new_BytecodeArray(*args_6),
                0,
                u32::MAX,
            ),
        )
    }

    #[inline]
    pub unsafe fn New_InstructionBlock_884d(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut RpoNumber,
        args_3: *mut RpoNumber,
        args_4: *mut RpoNumber,
        args_5: *mut RpoNumber,
        args_6: *mut bool,
        args_7: *mut bool,
    ) -> *mut InstructionBlock {
        let memory = Self::Allocate_InstructionBlock(this, size_of::<InstructionBlock>());
        let p_1 = ZoneObject::op_new(size_of::<InstructionBlock>(), memory) as *mut InstructionBlock;
        InstructionBlock::ctor(p_1, *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstructionBlock_e8b8(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut RpoNumber,
        args_3: *mut RpoNumber,
        args_4: *mut RpoNumber,
        args_5: *mut RpoNumber,
        args_6: *mut bool,
        args_7: *mut bool,
    ) -> *mut InstructionBlock {
        let memory = Self::Allocate_InstructionBlock(this, size_of::<InstructionBlock>());
        let p_1 = ZoneObject::op_new(size_of::<InstructionBlock>(), memory) as *mut InstructionBlock;
        InstructionBlock::ctor(p_1, *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstructionBlock_6c95(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut RpoNumber,
        args_3: *mut RpoNumber,
        args_4: *mut RpoNumber,
        args_5: *mut RpoNumber,
        args_6: *mut bool,
        args_7: *mut bool,
    ) -> *mut InstructionBlock {
        let memory = Self::Allocate_InstructionBlock(this, size_of::<InstructionBlock>());
        let p_1 = ZoneObject::op_new(size_of::<InstructionBlock>(), memory) as *mut InstructionBlock;
        InstructionBlock::ctor(p_1, *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstructionBlock_d2ba(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut RpoNumber,
        args_3: *mut RpoNumber,
        args_4: *mut RpoNumber,
        args_5: *mut RpoNumber,
        args_6: *mut bool,
        args_7: *mut bool,
    ) -> *mut InstructionBlock {
        let memory = Self::Allocate_InstructionBlock(this, size_of::<InstructionBlock>());
        let p_1 = ZoneObject::op_new(size_of::<InstructionBlock>(), memory) as *mut InstructionBlock;
        InstructionBlock::ctor(p_1, *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7);
        p_1
    }

    #[inline]
    pub unsafe fn New_4007(
        this: *mut Self,
        args: *mut *mut Isolate,
        args_2: *mut *mut Self,
        args_3: *mut *mut ZoneVector_InstructionBlock_ptr,
    ) -> *mut InstructionSequence {
        let memory = Self::Allocate_InstructionSequence(this, size_of::<InstructionSequence>());
        let p_1 = ZoneObject::op_new(size_of::<InstructionSequence>(), memory) as *mut InstructionSequence;
        InstructionSequence::ctor(p_1, *args, *args_2, *args_3);
        p_1
    }

    #[inline]
    pub unsafe fn New_4928(
        this: *mut Self,
        args: *mut *mut Isolate,
        args_2: *mut *mut Self,
        args_3: *mut *mut ZoneVector_InstructionBlock_ptr,
    ) -> *mut InstructionSequence {
        let memory = Self::Allocate_InstructionSequence(this, size_of::<InstructionSequence>());
        let p_1 = ZoneObject::op_new(size_of::<InstructionSequence>(), memory) as *mut InstructionSequence;
        InstructionSequence::ctor(p_1, *args, *args_2, *args_3);
        p_1
    }

    #[inline]
    pub unsafe fn New_fc2a(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_46,
        args_2: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_49,
    ) -> *mut ModificationObserver {
        let memory = Self::Allocate_ModificationObserver(this, size_of::<ModificationObserver>());
        {
            rt::large_temp!(t_2, __Cr_function_fn_addf3);
            rt::large_temp!(t_3, __Cr_function_fn_83bf0);
            let p_1 = ZoneObject::op_new(size_of::<ModificationObserver>(), memory) as *mut ModificationObserver;
            __Cr_function_fn_addf3::__Cr_ctor_Lambda_void_Lambda_647_764c0(t_2.p(), *args);
            ModificationObserver::ctor(p_1, t_2.live(), {
                __Cr_function_fn_83bf0::__Cr_ctor_Lambda_void_Lambda_647_a374d(t_3.p(), *args_2);
                t_3.live()
            });
            p_1
        }
    }

    #[inline]
    pub unsafe fn New_ParallelMove_Zone_ptr(this: *mut Self, args: *mut *mut Self) -> *mut ParallelMove {
        let memory = Self::Allocate_ParallelMove(this, size_of::<ParallelMove>());
        rt::new_at(ZoneObject::op_new(size_of::<ParallelMove>(), memory) as *mut ParallelMove, ParallelMove::new(*args))
    }

    #[inline]
    pub unsafe fn internal_New_ParallelMove_Zone_ptr_ref_Zone_ptr_ref_102_03cf2(
        this: *mut Self,
        args: *const *mut Self,
    ) -> *mut ParallelMove {
        let memory = Self::Allocate_ParallelMove(this, size_of::<ParallelMove>());
        rt::new_at(ZoneObject::op_new(size_of::<ParallelMove>(), memory) as *mut ParallelMove, ParallelMove::new(*args))
    }

    #[inline]
    pub unsafe fn New_PhiInstruction_8539(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut i32,
        args_3: *mut usize,
    ) -> *mut PhiInstruction {
        let memory = Self::Allocate_PhiInstruction(this, size_of::<PhiInstruction>());
        let p_1 = ZoneObject::op_new(size_of::<PhiInstruction>(), memory) as *mut PhiInstruction;
        PhiInstruction::ctor(p_1, *args, *args_2, *args_3);
        p_1
    }

    #[inline]
    pub unsafe fn New_RawMachineLabel(this: *mut Self) -> *mut RawMachineLabel {
        let memory = Self::Allocate_RawMachineLabel(this, size_of::<RawMachineLabel>());
        rt::new_at(memory as *mut RawMachineLabel, RawMachineLabel::new(RawMachineLabel::kNonDeferred))
    }

    #[inline]
    pub unsafe fn New_c4d4(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut MachineRepresentation,
        args_3: *mut *mut Self,
    ) -> *mut TopLevelLiveRange {
        let memory = Self::Allocate_TopLevelLiveRange(this, size_of::<TopLevelLiveRange>());
        let p_1 = ZoneObject::op_new(size_of::<TopLevelLiveRange>(), memory) as *mut TopLevelLiveRange;
        TopLevelLiveRange::ctor(p_1, *args, *args_2, *args_3);
        p_1
    }

    #[inline]
    pub unsafe fn New_22b6(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut MachineRepresentation,
        args_3: *mut *mut Self,
    ) -> *mut TopLevelLiveRange {
        let memory = Self::Allocate_TopLevelLiveRange(this, size_of::<TopLevelLiveRange>());
        let p_1 = ZoneObject::op_new(size_of::<TopLevelLiveRange>(), memory) as *mut TopLevelLiveRange;
        TopLevelLiveRange::ctor(p_1, *args, *args_2, *args_3);
        p_1
    }

    #[inline]
    pub unsafe fn New_UsePosition_759b(
        this: *mut Self,
        args: *mut LifetimePosition,
        args_2: *mut *mut rt::c_void,
        args_3: *mut *mut rt::c_void,
        args_4: *mut UsePositionHintType,
    ) -> *mut UsePosition {
        let memory = Self::Allocate_UsePosition(this, size_of::<UsePosition>());
        let p_1 = ZoneObject::op_new(size_of::<UsePosition>(), memory) as *mut UsePosition;
        UsePosition::ctor(
            p_1,
            *args,
            std::ptr::null_mut::<InstructionOperand>(),
            std::ptr::null_mut::<rt::c_void>(),
            *args_4,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_TestOperator_7e57(
        this: *mut Self,
        args: *mut u16,
        args_2: *mut Operator_Property,
        args_3: *mut i32,
        args_4: *mut i32,
    ) -> *mut TestOperator {
        let memory = Self::Allocate_TestOperator(this, size_of::<TestOperator>());
        let p_1 = ZoneObject::op_new(size_of::<TestOperator>(), memory) as *mut TestOperator;
        TestOperator::ctor(p_1, *args, Flags_Property_u8::new_Property(*args_2), *args_3 as usize, *args_4 as usize);
        p_1
    }

    #[inline]
    pub unsafe fn New_6b92(
        this: *mut Self,
        args: *mut *mut Self,
        args_2: *mut *mut BytecodeRegisterAllocator,
        args_3: *mut i32,
        args_4: *mut i32,
        args_5: *mut *mut BytecodeRegisterOptimizerTest,
    ) -> *mut BytecodeRegisterOptimizer {
        let memory = Self::Allocate_BytecodeRegisterOptimizer(this, size_of::<BytecodeRegisterOptimizer>());
        let p_1 = ZoneObject::op_new(size_of::<BytecodeRegisterOptimizer>(), memory) as *mut BytecodeRegisterOptimizer;
        BytecodeRegisterOptimizer::ctor(
            p_1,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5 as *mut BytecodeRegisterOptimizer_BytecodeWriter,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_Leaf_i32_ref_7016(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut usize,
        args_4: *mut *mut HAMT_i32_i32_Leaf,
    ) -> *mut HAMT_i32_i32_Leaf {
        let memory = Self::internal_Allocate_Leaf_usize_55_71eb8(this, size_of::<HAMT_i32_i32_Leaf>());
        rt::new_at(memory as *mut HAMT_i32_i32_Leaf, HAMT_i32_i32_Leaf::new(*args, *args_2, *args_3, *args_4))
    }

    #[inline]
    pub unsafe fn New_EndNode_Action_Flags_Zone_ptr(
        this: *mut Self,
        args: *mut EndNode_Action,
        args_2: *mut Flags,
        args_3: *mut *mut Self,
    ) -> *mut EndNode {
        let memory = Self::Allocate_EndNode(this, size_of::<EndNode>());
        let p_1 = ZoneObject::op_new(size_of::<EndNode>(), memory) as *mut EndNode;
        EndNode::ctor(p_1, *args, *args_2, *args_3);
        p_1
    }

    #[inline]
    pub unsafe fn New_ArrayType_3f9c(
        this: *mut Self,
        args: *mut ValueType,
        args_2: *const bool,
        args_3: *mut SharedFlag,
    ) -> *mut ArrayType {
        let memory = Self::Allocate_ArrayType(this, size_of::<ArrayType>());
        rt::new_at(
            ZoneObject::op_new(size_of::<ArrayType>(), memory) as *mut ArrayType,
            ArrayType::new(*args, *args_2, *args_3),
        )
    }

    #[inline]
    pub unsafe fn New_StructType_1858(
        this: *mut Self,
        args: *mut u32,
        args_2: *const *mut u32,
        args_3: *mut *mut ValueType,
        args_4: *mut *mut bool,
        args_5: *mut bool,
        args_6: *mut SharedFlag,
    ) -> *mut StructType {
        let memory = Self::Allocate_StructType(this, size_of::<StructType>());
        rt::new_at(
            ZoneObject::op_new(size_of::<StructType>(), memory) as *mut StructType,
            StructType::new(*args, *args_2, *args_3, *args_4, *args_5, *args_6),
        )
    }

    #[inline]
    pub unsafe fn New_WasmModuleBuilder_Zone_ptr_ref(this: *mut Self, args: *mut *mut Self) -> *mut WasmModuleBuilder {
        let memory = Self::Allocate_WasmModuleBuilder(this, size_of::<WasmModuleBuilder>());
        let p_1 = ZoneObject::op_new(size_of::<WasmModuleBuilder>(), memory) as *mut WasmModuleBuilder;
        WasmModuleBuilder::ctor(p_1, *args);
        p_1
    }

    #[inline]
    pub unsafe fn New_ZoneBuffer_Zone_ptr_ref(this: *mut Self, args: *mut *mut Self) -> *mut ZoneBuffer {
        let memory = Self::Allocate_ZoneBuffer(this, size_of::<ZoneBuffer>());
        rt::new_at(
            ZoneObject::op_new(size_of::<ZoneBuffer>(), memory) as *mut ZoneBuffer,
            ZoneBuffer::new(*args, ZoneBuffer::kInitialSize),
        )
    }

    // Allocates uninitialized memory for 'length' number of T instances.
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the provided TypeTag type. It might be useful to tag
    // buffer allocations with meaningful names to make buffer allocation sites
    // distinguishable between each other.
    #[inline]
    pub unsafe fn internal_AllocateArray_eca7_usize_115_beca7(
        this: *mut Self,
        length: usize,
    ) -> *mut __list_node_i32_void_ptr {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<__list_node_i32_void_ptr>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate___list_node_i32_void_ptr_array(this, length.wrapping_mul(size_of::<__list_node_i32_void_ptr>()))
            as *mut __list_node_i32_void_ptr
    }

    #[inline]
    pub unsafe fn AllocateArray_7456(this: *mut Self, length: usize) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<__tree_node___value_type_i32_u32_void_ptr>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_a833(this, length.wrapping_mul(size_of::<__tree_node___value_type_i32_u32_void_ptr>()))
            as *mut __tree_node___value_type_i32_u32_void_ptr
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_usize_Buffer_usize_115_fda7f(this: *mut Self, length: usize) -> *mut usize {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<usize>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Buffer_usize_55_bf5c1(this, length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_usize_Buffer_usize_115_a4191(this: *mut Self, length: usize) -> *mut usize {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<usize>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Buffer_usize_55_04779(this, length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline]
    pub unsafe fn AllocateArray_CopyAssignable_9e1c(this: *mut Self, length: usize) -> *mut CopyAssignable {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<CopyAssignable>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_CopyAssignable_array(this, length.wrapping_mul(size_of::<CopyAssignable>()))
            as *mut CopyAssignable
    }

    #[inline]
    pub unsafe fn AllocateArray_MoveAssignable_a22f(this: *mut Self, length: usize) -> *mut MoveAssignable {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<MoveAssignable>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_MoveAssignable_array(this, length.wrapping_mul(size_of::<MoveAssignable>()))
            as *mut MoveAssignable
    }

    #[inline]
    pub unsafe fn AllocateArray_NotAssignable_ac57(this: *mut Self, length: usize) -> *mut NotAssignable {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<NotAssignable>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_NotAssignable_array(this, length.wrapping_mul(size_of::<NotAssignable>())) as *mut NotAssignable
    }

    #[inline]
    pub unsafe fn AllocateArray_Trivial_Trivial_array(this: *mut Self, length: usize) -> *mut Trivial {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<Trivial>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_Trivial_array(this, length.wrapping_mul(size_of::<Trivial>())) as *mut Trivial
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_BlockToClone_BlockToClone_array_usize_115_4ae55(
        this: *mut Self,
        length: usize,
    ) -> *mut GraphVisitor_cea6_BlockToClone {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<GraphVisitor_cea6_BlockToClone>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_BlockToClone_array_usize_55_ec186(
            this,
            length.wrapping_mul(size_of::<GraphVisitor_cea6_BlockToClone>()),
        ) as *mut GraphVisitor_cea6_BlockToClone
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_BlockToClone_BlockToClone_array_usize_115_ba91e(
        this: *mut Self,
        length: usize,
    ) -> *mut GraphVisitor_e067_BlockToClone {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<GraphVisitor_e067_BlockToClone>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_BlockToClone_array_usize_55_2863a(
            this,
            length.wrapping_mul(size_of::<GraphVisitor_e067_BlockToClone>()),
        ) as *mut GraphVisitor_e067_BlockToClone
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_Entry_ptr_Entry_ptr_array_usize_115_afbda(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        let _cmp = CmpLTImpl_usize_usize(
            length,
            usize::MAX / size_of::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>(),
        );
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Entry_ptr_array_usize_55_2f3b4(
            this,
            length.wrapping_mul(size_of::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>()),
        ) as *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_Entry_Entry_array_usize_115_c665b(
        this: *mut Self,
        length: usize,
    ) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        let _cmp = CmpLTImpl_usize_usize(
            length,
            usize::MAX / size_of::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>(),
        );
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Entry_array_usize_55_9f6d1(
            this,
            length.wrapping_mul(size_of::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>()),
        ) as *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_Entry_ptr_Entry_ptr_array_usize_115_79dc6(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        let _cmp = CmpLTImpl_usize_usize(
            length,
            usize::MAX / size_of::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>(),
        );
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Entry_ptr_array_usize_55_38e6a(
            this,
            length.wrapping_mul(size_of::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>()),
        ) as *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_Entry_Entry_array_usize_115_c78b4(
        this: *mut Self,
        length: usize,
    ) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        let _cmp = CmpLTImpl_usize_usize(
            length,
            usize::MAX / size_of::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>(),
        );
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Entry_array_usize_55_2319b(
            this,
            length.wrapping_mul(size_of::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>()),
        ) as *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_LogEntry_LogEntry_array_usize_115_ee86a(
        this: *mut Self,
        length: usize,
    ) -> *mut SnapshotTable_bool_KeyData_LogEntry {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTable_bool_KeyData_LogEntry>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_LogEntry_array_usize_55_89a51(
            this,
            length.wrapping_mul(size_of::<SnapshotTable_bool_KeyData_LogEntry>()),
        ) as *mut SnapshotTable_bool_KeyData_LogEntry
    }

    #[inline]
    pub unsafe fn AllocateArray_SnapshotData_ptr_8361(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        let _cmp =
            CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut SnapshotTable_bool_KeyData_SnapshotData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_SnapshotData_ptr_array_usize_55_3a70d(
            this,
            length.wrapping_mul(size_of::<*mut SnapshotTable_bool_KeyData_SnapshotData>()),
        ) as *mut *mut SnapshotTable_bool_KeyData_SnapshotData
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_9e660(
        this: *mut Self,
        length: usize,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTable_bool_KeyData_SnapshotData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_SnapshotData_array_usize_55_db34a(
            this,
            length.wrapping_mul(size_of::<SnapshotTable_bool_KeyData_SnapshotData>()),
        ) as *mut SnapshotTable_bool_KeyData_SnapshotData
    }

    #[inline]
    pub unsafe fn AllocateArray_SnapshotData_ptr_a10e(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut SnapshotTable_i32_Data_SnapshotData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_SnapshotData_ptr_array_usize_55_63750(
            this,
            length.wrapping_mul(size_of::<*mut SnapshotTable_i32_Data_SnapshotData>()),
        ) as *mut *mut SnapshotTable_i32_Data_SnapshotData
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_d8ba5(
        this: *mut Self,
        length: usize,
    ) -> *mut SnapshotTable_i32_Data_SnapshotData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTable_i32_Data_SnapshotData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_SnapshotData_array_usize_55_fc4f5(
            this,
            length.wrapping_mul(size_of::<SnapshotTable_i32_Data_SnapshotData>()),
        ) as *mut SnapshotTable_i32_Data_SnapshotData
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_LogEntry_LogEntry_array_usize_115_328bf(
        this: *mut Self,
        length: usize,
    ) -> *mut SnapshotTable_i32_LogEntry {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTable_i32_LogEntry>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_LogEntry_array_usize_55_da14c(
            this,
            length.wrapping_mul(size_of::<SnapshotTable_i32_LogEntry>()),
        ) as *mut SnapshotTable_i32_LogEntry
    }

    #[inline]
    pub unsafe fn AllocateArray_SnapshotData_ptr_b1f6(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut SnapshotTable_i32_SnapshotData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut SnapshotTable_i32_SnapshotData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_SnapshotData_ptr_array_usize_55_1c36e(
            this,
            length.wrapping_mul(size_of::<*mut SnapshotTable_i32_SnapshotData>()),
        ) as *mut *mut SnapshotTable_i32_SnapshotData
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_cd42f(
        this: *mut Self,
        length: usize,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTable_i32_SnapshotData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_SnapshotData_array_usize_55_95884(
            this,
            length.wrapping_mul(size_of::<SnapshotTable_i32_SnapshotData>()),
        ) as *mut SnapshotTable_i32_SnapshotData
    }

    #[inline]
    pub unsafe fn AllocateArray_a11f(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut SnapshotTableEntry_bool_KeyData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_7244(this, length.wrapping_mul(size_of::<*mut SnapshotTableEntry_bool_KeyData>()))
            as *mut *mut SnapshotTableEntry_bool_KeyData
    }

    #[inline]
    pub unsafe fn AllocateArray_1f05(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_bool_KeyData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTableEntry_bool_KeyData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_1f1a(this, length.wrapping_mul(size_of::<SnapshotTableEntry_bool_KeyData>()))
            as *mut SnapshotTableEntry_bool_KeyData
    }

    #[inline]
    pub unsafe fn AllocateArray_1fe4(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_i32_Data {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut SnapshotTableEntry_i32_Data>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_b9d2(this, length.wrapping_mul(size_of::<*mut SnapshotTableEntry_i32_Data>()))
            as *mut *mut SnapshotTableEntry_i32_Data
    }

    #[inline]
    pub unsafe fn AllocateArray_38db(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_i32_Data {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTableEntry_i32_Data>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_66ef(this, length.wrapping_mul(size_of::<SnapshotTableEntry_i32_Data>()))
            as *mut SnapshotTableEntry_i32_Data
    }

    #[inline]
    pub unsafe fn AllocateArray_7d2b(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut SnapshotTableEntry_i32_NoKeyData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_4840(this, length.wrapping_mul(size_of::<*mut SnapshotTableEntry_i32_NoKeyData>()))
            as *mut *mut SnapshotTableEntry_i32_NoKeyData
    }

    #[inline]
    pub unsafe fn AllocateArray_c56c(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_i32_NoKeyData {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<SnapshotTableEntry_i32_NoKeyData>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate_449e(this, length.wrapping_mul(size_of::<SnapshotTableEntry_i32_NoKeyData>()))
            as *mut SnapshotTableEntry_i32_NoKeyData
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_Entry_ptr_Entry_ptr_array_usize_115_1b76e(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut ValueNumberingReducer_c194_Entry {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<*mut ValueNumberingReducer_c194_Entry>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Entry_ptr_array_usize_55_be847(
            this,
            length.wrapping_mul(size_of::<*mut ValueNumberingReducer_c194_Entry>()),
        ) as *mut *mut ValueNumberingReducer_c194_Entry
    }

    #[inline]
    pub unsafe fn internal_AllocateArray_Entry_Entry_array_usize_115_05059(
        this: *mut Self,
        length: usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<ValueNumberingReducer_c194_Entry>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::internal_Allocate_Entry_array_usize_55_fdd01(
            this,
            length.wrapping_mul(size_of::<ValueNumberingReducer_c194_Entry>()),
        ) as *mut ValueNumberingReducer_c194_Entry
    }

    // Allocates a Vector with 'length' elements and value-constructs them.
    #[inline]
    pub unsafe fn internal_NewVector_Entry_Entry_array_usize_133_80dcf(
        this: *mut Self,
        length: usize,
    ) -> base_Vector_Entry_0c17b {
        let new_array = Self::internal_AllocateArray_Entry_Entry_array_usize_115_c665b(this, length);
        __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_41a2d(new_array, length);
        base_Vector_Entry_0c17b::new_Entry_ptr(new_array, length)
    }

    #[inline]
    pub unsafe fn internal_NewVector_Entry_Entry_array_usize_133_83826(
        this: *mut Self,
        length: usize,
    ) -> base_Vector_Entry_8ef97 {
        let new_array = Self::internal_AllocateArray_Entry_Entry_array_usize_115_c78b4(this, length);
        __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_3a592(new_array, length);
        base_Vector_Entry_8ef97::new_Entry_ptr(new_array, length)
    }

    #[inline]
    pub unsafe fn internal_NewVector_Entry_Entry_array_usize_133_60df6(
        this: *mut Self,
        length: usize,
    ) -> base_Vector_Entry_95733 {
        let new_array = Self::internal_AllocateArray_Entry_Entry_array_usize_115_05059(this, length);
        __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_d6d03(new_array, length);
        base_Vector_Entry_95733::new(new_array, length)
    }
}

impl ZoneAllocationPolicy {
    #[inline(always)]
    pub unsafe fn internal_AllocateArray_usize_Buffer_usize_359_c6db8(this: *mut Self, length: usize) -> *mut usize {
        Zone::internal_AllocateArray_usize_Buffer_usize_115_fda7f((*this).zone(), length)
    }

    #[inline(always)]
    pub unsafe fn internal_AllocateArray_usize_Buffer_usize_359_b1748(this: *mut Self, length: usize) -> *mut usize {
        Zone::internal_AllocateArray_usize_Buffer_usize_115_a4191((*this).zone(), length)
    }
}
