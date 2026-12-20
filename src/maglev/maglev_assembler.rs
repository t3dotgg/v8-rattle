// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-assembler-inl.h, src/maglev/maglev-assembler.cc, src/maglev/maglev-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::PointerCompressionIsEnabled;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ranges::transform_view::{ranges_transform_view_iota_view_i32_i32_Lambda_7d220, transform_view};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::vector_EagerDeoptInfo_ptr;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_059e9, __Cr_source_location___impl_value_0df48,
    __Cr_source_location___impl_value_15980, __Cr_source_location___impl_value_164ae,
    __Cr_source_location___impl_value_23f1c, __Cr_source_location___impl_value_27ad8,
    __Cr_source_location___impl_value_2c691, __Cr_source_location___impl_value_30320,
    __Cr_source_location___impl_value_35b9c, __Cr_source_location___impl_value_3a41c,
    __Cr_source_location___impl_value_3aa59, __Cr_source_location___impl_value_3d123,
    __Cr_source_location___impl_value_3d2c5, __Cr_source_location___impl_value_3e732,
    __Cr_source_location___impl_value_3f48c, __Cr_source_location___impl_value_401b0,
    __Cr_source_location___impl_value_41a21, __Cr_source_location___impl_value_4442a,
    __Cr_source_location___impl_value_4a412, __Cr_source_location___impl_value_4bdd1,
    __Cr_source_location___impl_value_4f6e3, __Cr_source_location___impl_value_52dc8,
    __Cr_source_location___impl_value_5b87c, __Cr_source_location___impl_value_6eac5,
    __Cr_source_location___impl_value_6ff90, __Cr_source_location___impl_value_80cc6,
    __Cr_source_location___impl_value_8784c, __Cr_source_location___impl_value_89ca9,
    __Cr_source_location___impl_value_8dc0a, __Cr_source_location___impl_value_92299,
    __Cr_source_location___impl_value_976a7, __Cr_source_location___impl_value_9890d,
    __Cr_source_location___impl_value_99f61, __Cr_source_location___impl_value_9ab7d,
    __Cr_source_location___impl_value_9bb6f, __Cr_source_location___impl_value_9be98,
    __Cr_source_location___impl_value_a4afe, __Cr_source_location___impl_value_a5d84,
    __Cr_source_location___impl_value_acdac, __Cr_source_location___impl_value_bca9d,
    __Cr_source_location___impl_value_bd2a9, __Cr_source_location___impl_value_c2039,
    __Cr_source_location___impl_value_d1687, __Cr_source_location___impl_value_d46f6,
    __Cr_source_location___impl_value_d696f, __Cr_source_location___impl_value_d873a,
    __Cr_source_location___impl_value_db72f, __Cr_source_location___impl_value_dbd00,
    __Cr_source_location___impl_value_dc416, __Cr_source_location___impl_value_e52dd,
    __Cr_source_location___impl_value_e6fbd, __Cr_source_location___impl_value_e907a,
    __Cr_source_location___impl_value_eb833, __Cr_source_location___impl_value_f08aa,
    __Cr_source_location___impl_value_f1c29, __Cr_source_location___impl_value_f9546,
    __Cr_source_location___impl_value_fd1e6, source_location,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_make_tuple_T_1148_7d1d1, __Cr_tuple_39ed7, apply_Lambda_ref_tuple_Handle_FeedbackVector_ref_1370, tuple_09b5,
    tuple_1af2, tuple_3902, tuple_51a2, tuple_56a8, tuple_7b02, tuple_7eb5, tuple_9581, tuple_9834, tuple_9cab,
    tuple_Conversion_3164, tuple_Input_ref_12b2, tuple_Input_ref_182f, tuple_Input_ref_2a0c, tuple_Input_ref_2fd3,
    tuple_Input_ref_333e, tuple_Input_ref_3407, tuple_Input_ref_3b20, tuple_Input_ref_439f, tuple_Input_ref_57b9,
    tuple_Input_ref_6539, tuple_Input_ref_684a, tuple_Input_ref_7f6f, tuple_Input_ref_907e, tuple_Input_ref_Input_ref,
    tuple_Input_ref_Input_ref_Input_ref, tuple_Input_ref_Input_ref_Register_ref, tuple_Input_ref_Input_ref_u32_ref,
    tuple_Input_ref_Tagged_Smi_ref, tuple_Input_ref_a288, tuple_Input_ref_a3c0, tuple_Input_ref_a606,
    tuple_Input_ref_a7cc, tuple_Input_ref_b43e, tuple_Input_ref_ba12, tuple_Input_ref_c22c, tuple_Input_ref_cb8b,
    tuple_Input_ref_f246, tuple_Input_ref_fc71, tuple_Mode_3a5f, tuple_RegisterSnapshot_043c,
    tuple_RegisterSnapshot_0973, tuple_RegisterSnapshot_2c8f, tuple_RegisterSnapshot_4c92, tuple_RegisterSnapshot_52f3,
    tuple_RegisterSnapshot_5d7d, tuple_RegisterSnapshot_a153, tuple_Register_1cd8, tuple_Register_2717,
    tuple_Register_311b, tuple_Register_3245, tuple_Register_40e2, tuple_Register_6a49, tuple_Register_73a2,
    tuple_Register_ZoneLabelRef, tuple_Register_b27f, tuple_Register_c151, tuple_Register_cf59,
    tuple_Register_ref_551a, tuple_Register_ref_Register_ref, tuple_Register_ref_a90c, tuple_Register_ref_ba4c,
    tuple_XMMRegister_c68c, tuple_XMMRegister_e29d, tuple_ZoneLabelRef_2566, tuple_ZoneLabelRef_5582,
    tuple_ZoneLabelRef_5dcb, tuple_ZoneLabelRef_6440, tuple_ZoneLabelRef_67f5, tuple_ZoneLabelRef_6cb9,
    tuple_ZoneLabelRef_9e23, tuple_ZoneLabelRef_9e85, tuple_ZoneLabelRef_Node_ptr, tuple_ZoneLabelRef_d467,
    tuple_ZoneLabelRef_e230, tuple_ZoneLabelRef_f195, tuple_ZoneLabelRef_f8d4, tuple_ZoneLabelRef_fbed,
    tuple_ZoneLabelRef_fd46, tuple_a753, tuple_f901,
};
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u16, BitField_bool_1_1_u8, base_kMask_65ab0};
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::template_utils::{
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_bcf35,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_da8bb,
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_34fa9,
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_c16ac,
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_e0d80, tuple_drop,
    tuple_drop_0_192b, tuple_drop_0_203f, tuple_drop_0_330a, tuple_drop_0_476f, tuple_drop_0_8445, tuple_drop_0_87fd,
    tuple_drop_0_91d6, tuple_drop_0_a8d1, tuple_drop_0_dd60, tuple_drop_1_0147, tuple_drop_1_0288, tuple_drop_1_07bb,
    tuple_drop_1_12c6, tuple_drop_1_1512, tuple_drop_1_2124, tuple_drop_1_22f9, tuple_drop_1_2308, tuple_drop_1_2fcf,
    tuple_drop_1_3644, tuple_drop_1_36ee, tuple_drop_1_3770, tuple_drop_1_40f4, tuple_drop_1_4889, tuple_drop_1_48c5,
    tuple_drop_1_4d7e, tuple_drop_1_4e58, tuple_drop_1_5ebb, tuple_drop_1_621c, tuple_drop_1_67c3, tuple_drop_1_67dd,
    tuple_drop_1_7425, tuple_drop_1_76ad, tuple_drop_1_77d1, tuple_drop_1_7a8a, tuple_drop_1_875a, tuple_drop_1_8d05,
    tuple_drop_1_981e, tuple_drop_1_9b39, tuple_drop_1_a7a4, tuple_drop_1_bb58, tuple_drop_1_c030, tuple_drop_1_c48e,
    tuple_drop_1_c8a5, tuple_drop_1_cbc6, tuple_drop_1_ce3b, tuple_drop_1_de50,
    tuple_drop_1_tuple_Input_ref_Input_ref_ref, tuple_drop_3_16dc, tuple_drop_4_cad2, tuple_drop_5_4ef2,
    tuple_drop_5_5436, tuple_drop_5_e7fd, tuple_for_each_with_index, tuple_for_each_with_index_0989,
    tuple_for_each_with_index_16fd, tuple_for_each_with_index_1ad9, tuple_for_each_with_index_2417,
    tuple_for_each_with_index_2b94, tuple_for_each_with_index_34b0, tuple_for_each_with_index_38c5,
    tuple_for_each_with_index_4fed, tuple_for_each_with_index_5236, tuple_for_each_with_index_54e6,
    tuple_for_each_with_index_5f95, tuple_for_each_with_index_7396, tuple_for_each_with_index_758d,
    tuple_for_each_with_index_7beb, tuple_for_each_with_index_8288, tuple_for_each_with_index_8e88,
    tuple_for_each_with_index_9fb2, tuple_for_each_with_index_a677, tuple_for_each_with_index_aa12,
    tuple_for_each_with_index_c00c, tuple_for_each_with_index_e92a, tuple_for_each_with_index_eefe,
    tuple_for_each_with_index_fd02, tuple_for_each_with_index_ff7b,
    tuple_for_each_with_index_tuple_Handle_Name_a4c2_ref, tuple_for_each_with_index_tuple_Handle_ScopeInfo_u32_ref,
    tuple_for_each_with_index_tuple_Input_Input_3c3b_ref, tuple_for_each_with_index_tuple_Input_Input_i32_9b4b_ref,
    tuple_for_each_with_index_tuple_Input_Input_i32_i32_ref, tuple_for_each_with_index_tuple_Input_Input_ref,
    tuple_for_each_with_index_tuple_Input_Input_ref_Lambda, tuple_for_each_with_index_tuple_Input_f56c_ref,
    tuple_for_each_with_index_tuple_Input_i32_Handle_BytecodeArray_ref,
    tuple_for_each_with_index_tuple_Input_i32_Input_ref_Lambda, tuple_for_each_with_index_tuple_Input_i32_i32_ref,
    tuple_for_each_with_index_tuple_Input_u32_ref, tuple_for_each_with_index_tuple_Register_Register_ref,
    tuple_for_each_with_index_tuple_Register_i32_Register_ref, tuple_for_each_with_index_tuple_XMMRegister_ref_Lambda,
    tuple_for_each_with_index_tuple_bbe0_ref, tuple_for_each_with_index_tuple_f97c_ref, tuple_head, tuple_head_1_c8f0,
    tuple_head_1_ed48, tuple_head_2_1b5d, tuple_head_2_tuple_Handle_ScopeInfo_u32_ref,
    tuple_head_2_tuple_Input_Input_ref, tuple_head_2_tuple_Input_Tagged_Smi_ref, tuple_head_2_tuple_Input_u32_ref,
    tuple_head_2_tuple_Register_Register_ref, tuple_head_3_0d2d, tuple_head_3_6425, tuple_head_3_6947,
    tuple_head_3_806d, tuple_head_3_d109, tuple_head_3_e841, tuple_head_3_ef99, tuple_head_3_f4e7, tuple_head_3_fdc1,
    tuple_head_3_fdc5, tuple_head_3_tuple_Input_Input_Input_ref, tuple_head_3_tuple_Input_Input_Register_ref,
    tuple_head_3_tuple_Input_i32_i32_ref, tuple_head_4_0ce0, tuple_head_4_11ef, tuple_head_4_1385, tuple_head_4_232b,
    tuple_head_4_4aef, tuple_head_4_5008, tuple_head_4_5b50, tuple_head_4_6236, tuple_head_4_6b71, tuple_head_4_798b,
    tuple_head_4_8161, tuple_head_4_a3aa, tuple_head_4_aa53, tuple_head_4_tuple_Input_Input_i32_i32_ref,
    tuple_head_5_04ae, tuple_head_5_5894, tuple_head_5_5d35, tuple_head_5_5e09, tuple_head_5_b22c, tuple_head_5_b8db,
    tuple_head_5_f1c9,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, CallApiCallbackOptimizedDescriptor, CallForwardVarargsDescriptor, CallInterfaceDescriptor,
    CallTrampolineDescriptor, CallWithArrayLikeDescriptor, CallWithSpreadDescriptor, CheckMaglevTypeDescriptor,
    ConstructForwardVarargsDescriptor, ConstructWithSpread_WithFeedbackDescriptor, Construct_WithFeedbackDescriptor,
    CopyFastSmiOrObjectElementsDescriptor, DefineKeyedOwnWithVectorDescriptor, DeletePropertyDescriptor,
    ForInPrepareDescriptor, GrowArrayElementsDescriptor, KeyedLoadWithVectorDescriptor, LoadGlobalWithVectorDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithVectorDescriptor, NewHeapNumberDescriptor,
    StaticCallInterfaceDescriptor, StoreGlobalWithVectorDescriptor, StoreWithVectorDescriptor,
    TrustedPointerWriteBarrierDescriptor, TypeConversionDescriptor, UnaryOp_WithEmbeddedFeedbackDescriptor,
    WriteBarrierDescriptor, kStackArgumentOrder, stack_argument_order,
};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::macro_assembler::comparison_mode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointTableBuilder, MaglevSafepointTableBuilder_Safepoint};
use crate::src::codegen::register::AreAliased_Register_Register_Register;
use crate::src::codegen::reglist::{kAllocatableDoubleRegisters, kAllocatableGeneralRegisters};
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_Iterator_};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, NegateCondition, Operand, kEqual, kGreaterThan, kGreaterThanEqual, kLessThan, kLessThanEqual,
    kNotEqual, kUnsignedGreaterThan, kUnsignedGreaterThanEqual, kUnsignedLessThan, kUnsignedLessThanEqual,
};
use crate::src::codegen::x64::macro_assembler_x64::{
    FieldMemOperand, MacroAssembler, MacroAssembler_DecodeField_BitField_u32_0_3_u8_mask,
    MacroAssembler_DecodeField_BitField_u32_0_3_u8_shift, MacroAssembler_DecodeField_da9e_mask,
    MacroAssembler_DecodeField_da9e_shift,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, kContextRegister, kReturnRegister0};
use crate::src::common::globals::{
    AllocationType, SaveFPRegsMode, allocation_type, kDoubleSize, kObjectAlignment, kSystemPointerSize, kTaggedAligned,
    save_fp_regs_mode, stub_call_mode,
};
use crate::src::common::operation::{Operation, operation};
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{FeedbackVectorRef, JSObjectRef, MapRef, NativeContextRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::tuple::{
    apply_Lambda_016f, apply_Lambda_234f, apply_Lambda_e73c, apply_fn_ref_0669, apply_fn_ref_08a3, apply_fn_ref_0cb2,
    apply_fn_ref_0e0a, apply_fn_ref_0e7c, apply_fn_ref_17f9, apply_fn_ref_181d, apply_fn_ref_2673, apply_fn_ref_2e09,
    apply_fn_ref_320b, apply_fn_ref_3379, apply_fn_ref_3768, apply_fn_ref_3798, apply_fn_ref_3b12, apply_fn_ref_3cab,
    apply_fn_ref_3cd4, apply_fn_ref_46ec, apply_fn_ref_49ca, apply_fn_ref_4f01, apply_fn_ref_5b89, apply_fn_ref_6888,
    apply_fn_ref_6be5, apply_fn_ref_6db6, apply_fn_ref_769f, apply_fn_ref_791c, apply_fn_ref_7b0f, apply_fn_ref_7c50,
    apply_fn_ref_81c7, apply_fn_ref_8b20, apply_fn_ref_9bc7, apply_fn_ref_9f15, apply_fn_ref_a0b6, apply_fn_ref_a1e5,
    apply_fn_ref_aca8, apply_fn_ref_aeb6, apply_fn_ref_b0ed, apply_fn_ref_b933, apply_fn_ref_d761, apply_fn_ref_dd1c,
    apply_fn_ref_e15e, apply_fn_ref_e4f3, apply_fn_ref_f029, apply_fn_ref_f75b, apply_fn_ref_fde0, get_0_2310,
    get_0_241f, get_0_3a95, get_0_4084, get_0_4f56, get_0_5b29, get_0_6f04, get_0_b891, get_0_c6c8, get_0_ce39,
    get_0_dfb6, tuple_cat_018e, tuple_cat_0345, tuple_cat_041e, tuple_cat_0509, tuple_cat_1cb2, tuple_cat_1d31,
    tuple_cat_206b, tuple_cat_2178, tuple_cat_3590, tuple_cat_3974, tuple_cat_3c01, tuple_cat_3e7a, tuple_cat_3f6f,
    tuple_cat_4532, tuple_cat_46bd, tuple_cat_4b72, tuple_cat_52e4, tuple_cat_56c7, tuple_cat_5ce1, tuple_cat_5e25,
    tuple_cat_5e72, tuple_cat_5ed1, tuple_cat_61d2, tuple_cat_6770, tuple_cat_6c96, tuple_cat_7115, tuple_cat_73d3,
    tuple_cat_7a46, tuple_cat_7d3c, tuple_cat_8003, tuple_cat_88e2, tuple_cat_8d37, tuple_cat_92a6, tuple_cat_9f5a,
    tuple_cat_9fca, tuple_cat_a789, tuple_cat_a92e, tuple_cat_ab67, tuple_cat_d1a2, tuple_cat_e434, tuple_cat_e458,
    tuple_cat_ecc6, tuple_cat_fbcf, tuple_cat_fe2d,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::{ForInNextDescriptor, ToNumericDescriptor};
use crate::src::handles::handles::Handle;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::interpreter::bytecode_flags_and_tokens::{TestTypeOfFlags_LiteralFlag, test_type_of_flags_literal_flag};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{DeferredCodeInfo, MaglevCodeGenState, ToRegister_InstructionOperand_ref};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CallWithSpread_args_no_spread_Lambda,
    CheckDerivedConstructResult, CheckDerivedConstructResult_GenerateCode_Lambda, CheckHeapObject, CheckInstanceType,
    CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaps, CheckMapsWithMigration,
    CheckMapsWithMigrationAndDeopt, CheckMapsWithMigrationAndDeopt_GenerateCode_Lambda,
    CheckMapsWithMigration_GenerateCode_Lambda, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi, CheckString,
    CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckTypedArrayValid, CheckUint32IsSmi,
    CheckValueEqualsString, CheckValueEqualsString_GenerateCode_Lambda, CheckedIntPtrToInt32,
    CheckedInternalizedString, CheckedInternalizedString_GenerateCode_Lambda, CheckedObjectToIndex,
    CheckedObjectToIndex_GenerateCode_Lambda, CheckedSmiUntag, ConstInput, Construct,
    ConstructWithSpread_args_no_spread_Lambda, Deopt, DeoptInfo, EagerDeoptInfo, ExceptionHandlerInfo, Float64Constant,
    FunctionEntryStackCheck, FunctionEntryStackCheck_GenerateCode_Lambda, GenerateTransitionElementsKind_Lambda,
    HandleNoHeapWritesInterrupt, HandleNoHeapWritesInterrupt_GenerateCode_Lambda, HasInPrototypeChain,
    HasInPrototypeChain_GenerateCode_Lambda, HoleyFloat64Constant, HoleyFloat64ToTagged_GenerateCode_Lambda, Input,
    Int32AbsWithOverflow, Int32AddWithOverflow, Int32Constant, Int32DecrementWithOverflow, Int32DivideWithOverflow,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32MultiplyWithOverflow, Int32NegateWithOverflow,
    Int32SubtractWithOverflow, Int32ToNumber, Int32ToNumber_GenerateCode_Lambda, IntPtrConstant, IntPtrToNumber,
    IntPtrToNumber_GenerateCode_Lambda, LazyDeoptInfo, LoadContextSlot, LoadContextSlot_GenerateCode_Lambda,
    LoadDictionaryField, LoadTaggedFieldByFieldIndex_GenerateCode_Lambda, MaybeGrowFastElements,
    MaybeGrowFastElements_GenerateCode_Lambda, MigrateMapIfNeeded, MigrateMapIfNeeded_GenerateCode_Lambda, Node,
    NodeBase, PolymorphicAccessInfo, ReduceInterruptBudgetForLoop, RegisterSnapshot, RootConstant,
    StoreContextSlotWithWriteBarrier, StoreContextSlotWithWriteBarrier_GenerateCode_Lambda, ThrowIfNotCallable,
    ThrowIfNotCallable_GenerateCode_Lambda, ThrowIfNotSuperConstructor, ThrowIfNotSuperConstructor_GenerateCode_Lambda,
    ThrowReferenceErrorIfTdzHole, ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda,
    ThrowSuperNotCalledIfTdzHole, ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda, ToNumberOrNumeric,
    ToNumberOrNumeric_GenerateCode_Lambda, TransitionElementsKind, TransitionElementsKindOrCheckMap, Uint32Constant,
    Uint32ToNumber, Uint32ToNumber_GenerateCode_Lambda, ValueNode, assert_condition, check_type,
    maglev_kFixedInputCount_a3f83, opcode, value_representation,
};
use crate::src::maglev::maglev_regalloc_node_info::RegallocValueNodeInfo;
use crate::src::maglev::x64::maglev_assembler_x64::{
    MaglevAssembler_JumpIfHoleNan_Lambda, MaglevAssembler_JumpIfUndefinedNan_Lambda,
    MaglevAssembler_StringCharCodeOrCodePointAt_Lambda, MaglevAssembler_StringFromCharCode_Lambda,
    MaglevAssembler_TemporaryRegisterScope, MaglevAssembler_TemporaryRegisterScope_SavedData,
    MaglevAssembler_TruncateDoubleToInt32_Lambda,
};
use crate::src::maglev::x64::maglev_ir_x64::{
    Int32DivideWithOverflow_GenerateCode_Lambda, Int32Divide_GenerateCode_Lambda,
    Int32ModulusWithOverflow_GenerateCode_Lambda_495, Int32ModulusWithOverflow_GenerateCode_Lambda_507,
    LoadDictionaryField_GenerateCode_Lambda, ReduceInterruptBudgetType,
};
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::{ContextCell, ContextCell_State, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{InstanceType, LAST_STRING_TYPE};
use crate::src::objects::instance_type_checker::kStringMapUpperBound;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::oddball::{False, Oddball, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String_};
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{RootIndex, RootsTable, root_index};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use rt::offset_of;

/// Helper for copies by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> CopyForDeferredByValue<T> {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: T) -> T { node }
}

pub unsafe fn CopyForDeferred<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_134<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_MapCompare(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut MapCompare,
) -> MapCompare {
    CopyForDeferredByValue::<MapCompare>::Copy_(compilation_info, *value)
}

pub unsafe fn CopyForDeferred_139<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::Copy_(compilation_info, value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImpl_vtable<Function, T, U> {
    pub Generate: unsafe fn(*mut DeferredCodeInfoImpl<Function, T, U>, *mut MaglevAssembler),
    pub _of: std::marker::PhantomData<Function>,
}

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_9b42a = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_EnsureWritableFastElements_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot),
    tuple_ZoneLabelRef_d467,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImpl<Function, T, U> {
    pub base: DeferredCodeInfo,
    pub function: Option<T>,
    pub args: U,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
    pub _of: std::marker::PhantomData<Function>,
}

pub type detail_DeferredCodeInfoImpl_Lambda_d2518 = DeferredCodeInfoImpl<
    MaglevAssembler_EnsureWritableFastElements_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot),
    tuple_ZoneLabelRef_d467,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_32a1b: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_9b42a>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_9b42a {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d2518::detail_Generate_MaglevAssembler_ptr_1faa7,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_b861d = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_ToBoolean_Lambda_178,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    tuple_Register_6a49,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_b95f9 = DeferredCodeInfoImpl<
    MaglevAssembler_ToBoolean_Lambda_178,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    tuple_Register_6a49,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_577a1: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_b861d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_b861d {
        Generate: detail_DeferredCodeInfoImpl_Lambda_b95f9::detail_Generate_MaglevAssembler_ptr_3dbd8,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_bc91c = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_ToBoolean_Lambda_256,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    tuple_Register_6a49,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_baf0c = DeferredCodeInfoImpl<
    MaglevAssembler_ToBoolean_Lambda_256,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    tuple_Register_6a49,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_e54bf: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_bc91c>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_bc91c {
        Generate: detail_DeferredCodeInfoImpl_Lambda_baf0c::detail_Generate_MaglevAssembler_ptr_66e41,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_3b645 = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_ToBoolean_Lambda_270,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_Register_40e2,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_6cb66 = DeferredCodeInfoImpl<
    MaglevAssembler_ToBoolean_Lambda_270,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_Register_40e2,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_80e1a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_3b645>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_3b645 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_6cb66::detail_Generate_MaglevAssembler_ptr_f21e7,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_12e5e = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<0>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    tuple_ZoneLabelRef_5dcb,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_c4346 = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<1>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    tuple_ZoneLabelRef_9e85,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_a9bde = DeferredCodeInfoImpl<
    MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<0>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    tuple_ZoneLabelRef_5dcb,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_3ef32 = DeferredCodeInfoImpl<
    MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<1>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    tuple_ZoneLabelRef_9e85,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_ce552: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_12e5e>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_12e5e {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a9bde::detail_Generate_MaglevAssembler_ptr_e24dd,
        _of: std::marker::PhantomData,
    },
},));

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_ba639: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c4346>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c4346 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_3ef32::detail_Generate_MaglevAssembler_ptr_57853,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_a3b96 = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag),
    tuple_ZoneLabelRef_2566,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_21f23 = DeferredCodeInfoImpl<
    MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag),
    tuple_ZoneLabelRef_2566,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_02f43: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_a3b96>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_a3b96 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_21f23::detail_Generate_MaglevAssembler_ptr_92cf5,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_6084a = DeferredCodeInfoImpl_vtable<
    FunctionEntryStackCheck_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32),
    tuple_ZoneLabelRef_fbed,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_82fe9 = DeferredCodeInfoImpl<
    FunctionEntryStackCheck_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32),
    tuple_ZoneLabelRef_fbed,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_b6afe: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_6084a>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_6084a {
        Generate: detail_DeferredCodeInfoImpl_Lambda_82fe9::detail_Generate_MaglevAssembler_ptr_c3eab,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_d9846 = DeferredCodeInfoImpl_vtable<
    CheckedObjectToIndex_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex),
    tuple_Register_c151,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_351d2 = DeferredCodeInfoImpl<
    CheckedObjectToIndex_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex),
    tuple_Register_c151,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_e329b: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_d9846>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_d9846 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_351d2::detail_Generate_MaglevAssembler_ptr_404be,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_84299 = DeferredCodeInfoImpl_vtable<
    CheckMapsWithMigrationAndDeopt_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
    tuple_RegisterSnapshot_043c,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_3496c = DeferredCodeInfoImpl<
    CheckMapsWithMigrationAndDeopt_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
    tuple_RegisterSnapshot_043c,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_4587a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_84299>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_84299 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_3496c::detail_Generate_MaglevAssembler_ptr_a0247,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_c6dd8 = DeferredCodeInfoImpl_vtable<
    CheckMapsWithMigration_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
    tuple_RegisterSnapshot_a153,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_19b27 = DeferredCodeInfoImpl<
    CheckMapsWithMigration_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
    tuple_RegisterSnapshot_a153,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_d5192: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c6dd8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c6dd8 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_19b27::detail_Generate_MaglevAssembler_ptr_43f6e,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_1b9d9 = DeferredCodeInfoImpl_vtable<
    MigrateMapIfNeeded_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded),
    tuple_RegisterSnapshot_5d7d,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_69740 = DeferredCodeInfoImpl<
    MigrateMapIfNeeded_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded),
    tuple_RegisterSnapshot_5d7d,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_1eab0: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_1b9d9>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_1b9d9 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_69740::detail_Generate_MaglevAssembler_ptr_85466,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_4ba28 = DeferredCodeInfoImpl_vtable<
    LoadContextSlot_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize),
    tuple_Register_cf59,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_f50a8 = DeferredCodeInfoImpl<
    LoadContextSlot_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize),
    tuple_Register_cf59,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_7fb15: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_4ba28>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_4ba28 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_f50a8::detail_Generate_MaglevAssembler_ptr_33c54,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_82e76 = DeferredCodeInfoImpl_vtable<
    LoadTaggedFieldByFieldIndex_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize),
    tuple_Register_b27f,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_1e757 = DeferredCodeInfoImpl<
    LoadTaggedFieldByFieldIndex_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize),
    tuple_Register_b27f,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_f7871: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_82e76>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_82e76 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_1e757::detail_Generate_MaglevAssembler_ptr_c6673,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_9a352 = DeferredCodeInfoImpl_vtable<
    CheckValueEqualsString_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, DeoptimizeReason),
    tuple_7b02,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_8eb36 = DeferredCodeInfoImpl<
    CheckValueEqualsString_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, DeoptimizeReason),
    tuple_7b02,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_236a3: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_9a352>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_9a352 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_8eb36::detail_Generate_MaglevAssembler_ptr_d0769,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_ed646 = DeferredCodeInfoImpl_vtable<
    StoreContextSlotWithWriteBarrier_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    tuple_Register_2717,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_feee7 = DeferredCodeInfoImpl<
    StoreContextSlotWithWriteBarrier_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    tuple_Register_2717,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_6972a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_ed646>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_ed646 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_feee7::detail_Generate_MaglevAssembler_ptr_f7637,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_e0808 = DeferredCodeInfoImpl_vtable<
    CheckDerivedConstructResult_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult),
    __Cr_tuple_39ed7<*mut CheckDerivedConstructResult>,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_d3db8 = DeferredCodeInfoImpl<
    CheckDerivedConstructResult_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult),
    __Cr_tuple_39ed7<*mut CheckDerivedConstructResult>,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_a0f89: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e0808>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e0808 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d3db8::detail_Generate_MaglevAssembler_ptr_b46ce,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_1ce6c = DeferredCodeInfoImpl_vtable<
    HasInPrototypeChain_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    tuple_RegisterSnapshot_0973,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_896d3 = DeferredCodeInfoImpl<
    HasInPrototypeChain_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    tuple_RegisterSnapshot_0973,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_09109: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_1ce6c>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_1ce6c {
        Generate: detail_DeferredCodeInfoImpl_Lambda_896d3::detail_Generate_MaglevAssembler_ptr_92aba,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_435f2 = DeferredCodeInfoImpl_vtable<
    MaybeGrowFastElements_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements),
    tuple_ZoneLabelRef_f195,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_14c67 = DeferredCodeInfoImpl<
    MaybeGrowFastElements_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements),
    tuple_ZoneLabelRef_f195,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_f0277: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_435f2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_435f2 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_14c67::detail_Generate_MaglevAssembler_ptr_e9c0c,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_e58e0 = DeferredCodeInfoImpl_vtable<
    Int32ToNumber_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber),
    tuple_Register_73a2,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_a5e8c = DeferredCodeInfoImpl<
    Int32ToNumber_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber),
    tuple_Register_73a2,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_53da8: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e58e0>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e58e0 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a5e8c::detail_Generate_MaglevAssembler_ptr_72e17,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_f2fe6 = DeferredCodeInfoImpl_vtable<
    Uint32ToNumber_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber),
    tuple_Register_1cd8,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_04300 = DeferredCodeInfoImpl<
    Uint32ToNumber_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber),
    tuple_Register_1cd8,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_ea275: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f2fe6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f2fe6 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_04300::detail_Generate_MaglevAssembler_ptr_92f73,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_f77f1 = DeferredCodeInfoImpl_vtable<
    IntPtrToNumber_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber),
    tuple_Register_3245,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_7fbc9 = DeferredCodeInfoImpl<
    IntPtrToNumber_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber),
    tuple_Register_3245,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_d03c0: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f77f1>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f77f1 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_7fbc9::detail_Generate_MaglevAssembler_ptr_f7eb8,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_48008 = DeferredCodeInfoImpl_vtable<
    HoleyFloat64ToTagged_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, usize),
    tuple_Register_ZoneLabelRef,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_e36f5 = DeferredCodeInfoImpl<
    HoleyFloat64ToTagged_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, usize),
    tuple_Register_ZoneLabelRef,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_1d826: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_48008>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_48008 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_e36f5::detail_Generate_MaglevAssembler_ptr_76dd6,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_f4159 = DeferredCodeInfoImpl_vtable<
    ToNumberOrNumeric_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, Object_Conversion, u8, u8, *mut ToNumberOrNumeric, usize),
    tuple_Conversion_3164,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_b916e = DeferredCodeInfoImpl<
    ToNumberOrNumeric_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, Object_Conversion, u8, u8, *mut ToNumberOrNumeric, usize),
    tuple_Conversion_3164,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_0c023: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f4159>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f4159 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_b916e::detail_Generate_MaglevAssembler_ptr_8e451,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_d66b4 = DeferredCodeInfoImpl_vtable<
    ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole),
    __Cr_tuple_39ed7<*mut ThrowReferenceErrorIfTdzHole>,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_2eff9 = DeferredCodeInfoImpl<
    ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole),
    __Cr_tuple_39ed7<*mut ThrowReferenceErrorIfTdzHole>,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_aeb52: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_d66b4>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_d66b4 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_2eff9::detail_Generate_MaglevAssembler_ptr_879aa,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_747fe = DeferredCodeInfoImpl_vtable<
    ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole),
    __Cr_tuple_39ed7<*mut ThrowSuperNotCalledIfTdzHole>,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_0b099 = DeferredCodeInfoImpl<
    ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole),
    __Cr_tuple_39ed7<*mut ThrowSuperNotCalledIfTdzHole>,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_9c779: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_747fe>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_747fe {
        Generate: detail_DeferredCodeInfoImpl_Lambda_0b099::detail_Generate_MaglevAssembler_ptr_64f3e,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_71b8b = DeferredCodeInfoImpl_vtable<
    ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole),
    __Cr_tuple_39ed7<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_a3ffe = DeferredCodeInfoImpl<
    ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole),
    __Cr_tuple_39ed7<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_02230: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_71b8b>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_71b8b {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a3ffe::detail_Generate_MaglevAssembler_ptr_34f9f,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_e4d87 = DeferredCodeInfoImpl_vtable<
    ThrowIfNotCallable_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable),
    __Cr_tuple_39ed7<*mut ThrowIfNotCallable>,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_97260 = DeferredCodeInfoImpl<
    ThrowIfNotCallable_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable),
    __Cr_tuple_39ed7<*mut ThrowIfNotCallable>,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_9d980: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e4d87>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e4d87 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_97260::detail_Generate_MaglevAssembler_ptr_1694b,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_e067f = DeferredCodeInfoImpl_vtable<
    ThrowIfNotSuperConstructor_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor),
    __Cr_tuple_39ed7<*mut ThrowIfNotSuperConstructor>,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_fcd64 = DeferredCodeInfoImpl<
    ThrowIfNotSuperConstructor_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor),
    __Cr_tuple_39ed7<*mut ThrowIfNotSuperConstructor>,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_5cab3: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e067f>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e067f {
        Generate: detail_DeferredCodeInfoImpl_Lambda_fcd64::detail_Generate_MaglevAssembler_ptr_b691c,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_05fc3 = DeferredCodeInfoImpl_vtable<
    CheckedInternalizedString_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8),
    tuple_ZoneLabelRef_fd46,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_a0a88 = DeferredCodeInfoImpl<
    CheckedInternalizedString_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8),
    tuple_ZoneLabelRef_fd46,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_de08b: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_05fc3>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_05fc3 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a0a88::detail_Generate_MaglevAssembler_ptr_0c9b2,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_0491d = DeferredCodeInfoImpl_vtable<
    GenerateTransitionElementsKind_Lambda<TransitionElementsKindOrCheckMap>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    tuple_Register_311b,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_17e8b = DeferredCodeInfoImpl_vtable<
    GenerateTransitionElementsKind_Lambda<TransitionElementsKind>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    tuple_Register_311b,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_3535b = DeferredCodeInfoImpl<
    GenerateTransitionElementsKind_Lambda<TransitionElementsKindOrCheckMap>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    tuple_Register_311b,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_b787d = DeferredCodeInfoImpl<
    GenerateTransitionElementsKind_Lambda<TransitionElementsKind>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    tuple_Register_311b,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_880f6: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_0491d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_0491d {
        Generate: detail_DeferredCodeInfoImpl_Lambda_3535b::detail_Generate_MaglevAssembler_ptr_22036,
        _of: std::marker::PhantomData,
    },
},));

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_d6d04: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_17e8b>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_17e8b {
        Generate: detail_DeferredCodeInfoImpl_Lambda_b787d::detail_Generate_MaglevAssembler_ptr_3e8c9,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_c74f6 = DeferredCodeInfoImpl_vtable<
    HandleNoHeapWritesInterrupt_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node),
    tuple_ZoneLabelRef_Node_ptr,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_4f35e = DeferredCodeInfoImpl<
    HandleNoHeapWritesInterrupt_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node),
    tuple_ZoneLabelRef_Node_ptr,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_a3e78: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c74f6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c74f6 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_4f35e::detail_Generate_MaglevAssembler_ptr_be596,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_97e38 = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_JumpIfUndefinedNan_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_XMMRegister_c68c,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_0bf56 = DeferredCodeInfoImpl<
    MaglevAssembler_JumpIfUndefinedNan_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_XMMRegister_c68c,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_3809a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_97e38>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_97e38 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_0bf56::detail_Generate_MaglevAssembler_ptr_2ed02,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_e0b76 = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_JumpIfHoleNan_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_XMMRegister_c68c,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_e9484 = DeferredCodeInfoImpl<
    MaglevAssembler_JumpIfHoleNan_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_XMMRegister_c68c,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_5ab6f: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e0b76>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e0b76 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_e9484::detail_Generate_MaglevAssembler_ptr_b31ff,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_275ff = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_StringFromCharCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8),
    tuple_RegisterSnapshot_4c92,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_ab1a9 = DeferredCodeInfoImpl<
    MaglevAssembler_StringFromCharCode_Lambda,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8),
    tuple_RegisterSnapshot_4c92,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_385a5: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_275ff>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_275ff {
        Generate: detail_DeferredCodeInfoImpl_Lambda_ab1a9::detail_Generate_MaglevAssembler_ptr_1f05e,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_268d8 = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_StringCharCodeOrCodePointAt_Lambda,
    unsafe fn(
        *mut MaglevAssembler,
        BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        RegisterSnapshot,
        usize,
        u8,
        u8,
        u8,
    ),
    tuple_Mode_3a5f,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_dabb1 = DeferredCodeInfoImpl<
    MaglevAssembler_StringCharCodeOrCodePointAt_Lambda,
    unsafe fn(
        *mut MaglevAssembler,
        BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        RegisterSnapshot,
        usize,
        u8,
        u8,
        u8,
    ),
    tuple_Mode_3a5f,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_c1b12: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_268d8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_268d8 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_dabb1::detail_Generate_MaglevAssembler_ptr_8821e,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_4e1fa = DeferredCodeInfoImpl_vtable<
    MaglevAssembler_TruncateDoubleToInt32_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize),
    tuple_XMMRegister_e29d,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_63de3 = DeferredCodeInfoImpl<
    MaglevAssembler_TruncateDoubleToInt32_Lambda,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize),
    tuple_XMMRegister_e29d,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_a8827: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_4e1fa>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_4e1fa {
        Generate: detail_DeferredCodeInfoImpl_Lambda_63de3::detail_Generate_MaglevAssembler_ptr_d5c01,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_5d618 = DeferredCodeInfoImpl_vtable<
    LoadDictionaryField_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8),
    tuple_ZoneLabelRef_6cb9,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_cb3aa = DeferredCodeInfoImpl<
    LoadDictionaryField_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8),
    tuple_ZoneLabelRef_6cb9,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_7cb7d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_5d618>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_5d618 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_cb3aa::detail_Generate_MaglevAssembler_ptr_2df05,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_c4da1 = DeferredCodeInfoImpl_vtable<
    Int32Divide_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, usize, u8),
    tuple_ZoneLabelRef_5582,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_d6650 = DeferredCodeInfoImpl<
    Int32Divide_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, usize, u8),
    tuple_ZoneLabelRef_5582,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_7a92d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c4da1>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c4da1 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d6650::detail_Generate_MaglevAssembler_ptr_73d3f,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_1badc = DeferredCodeInfoImpl_vtable<
    Int32ModulusWithOverflow_GenerateCode_Lambda_495,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow),
    tuple_ZoneLabelRef_e230,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_d8f4b = DeferredCodeInfoImpl<
    Int32ModulusWithOverflow_GenerateCode_Lambda_495,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow),
    tuple_ZoneLabelRef_e230,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_2f684: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_1badc>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_1badc {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d8f4b::detail_Generate_MaglevAssembler_ptr_67a52,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_50800 = DeferredCodeInfoImpl_vtable<
    Int32ModulusWithOverflow_GenerateCode_Lambda_507,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow),
    tuple_ZoneLabelRef_9e23,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_38333 = DeferredCodeInfoImpl<
    Int32ModulusWithOverflow_GenerateCode_Lambda_507,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow),
    tuple_ZoneLabelRef_9e23,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_0f09d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_50800>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_50800 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_38333::detail_Generate_MaglevAssembler_ptr_dc0c4,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_Lambda_vtable_f40fd = DeferredCodeInfoImpl_vtable<
    Int32DivideWithOverflow_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow),
    tuple_ZoneLabelRef_67f5,
>;

pub type detail_DeferredCodeInfoImpl_Lambda_89e1b = DeferredCodeInfoImpl<
    Int32DivideWithOverflow_GenerateCode_Lambda,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow),
    tuple_ZoneLabelRef_67f5,
>;

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_40b83: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f40fd>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f40fd {
        Generate: detail_DeferredCodeInfoImpl_Lambda_89e1b::detail_Generate_MaglevAssembler_ptr_7d6c7,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_fn_ref_vtable_12794 = DeferredCodeInfoImpl_vtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize),
    tuple_RegisterSnapshot_52f3,
>;

pub type detail_DeferredCodeInfoImpl_fn_ref_ee403 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize),
    tuple_RegisterSnapshot_52f3,
>;

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_1b914: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_12794>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_12794 {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_ee403::detail_Generate_MaglevAssembler_ptr_748b2,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_fn_ref_vtable_7d680 = DeferredCodeInfoImpl_vtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize),
    tuple_RegisterSnapshot_2c8f,
>;

pub type detail_DeferredCodeInfoImpl_fn_ref_f5983 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize),
    tuple_RegisterSnapshot_2c8f,
>;

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_ed1ce: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_7d680>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_7d680 {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_f5983::detail_Generate_MaglevAssembler_ptr_dd314,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_fn_ref_vtable_479ca = DeferredCodeInfoImpl_vtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, ReduceInterruptBudgetType)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node, ReduceInterruptBudgetType),
    tuple_ZoneLabelRef_f8d4,
>;

pub type detail_DeferredCodeInfoImpl_fn_ref_1674b = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, ReduceInterruptBudgetType)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node, ReduceInterruptBudgetType),
    tuple_ZoneLabelRef_f8d4,
>;

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_e176d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_479ca>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_479ca {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_1674b::detail_Generate_MaglevAssembler_ptr_bf468,
        _of: std::marker::PhantomData,
    },
},));

pub type detail_DeferredCodeInfoImpl_fn_ref_vtable_fde73 = DeferredCodeInfoImpl_vtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32),
    tuple_ZoneLabelRef_6440,
>;

pub type detail_DeferredCodeInfoImpl_fn_ref_8622a = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32),
    tuple_ZoneLabelRef_6440,
>;

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_cfa90: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_fde73>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_fde73 {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_8622a::detail_Generate_MaglevAssembler_ptr_524bc,
        _of: std::marker::PhantomData,
    },
},));

impl detail_DeferredCodeInfoImpl_Lambda_d2518 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_a824(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: RegisterSnapshot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_d467::new_ZoneLabelRef_285a(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_32a1b.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_1faa7(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_17f9(
            (*this).function,
            &mut tuple_cat_a92e(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_b95f9 {
    #[inline]
    pub unsafe fn new_Register_ref_e392(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
        args_6: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_6a49::new_Register_4f1e(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_577a1.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_3dbd8(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_49ca(
            (*this).function,
            &mut tuple_cat_7115(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_baf0c {
    #[inline]
    pub unsafe fn new_Register_ref_5176(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
        args_6: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_6a49::new_Register_4f1e(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_e54bf.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_66e41(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_49ca(
            (*this).function,
            &mut tuple_cat_7115(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_6cb66 {
    #[inline]
    pub unsafe fn new_Register_ref_9336(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_40e2::new_Register_72e6(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_80e1a.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_f21e7(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_9bc7(
            (*this).function,
            &mut tuple_cat_3e7a(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a9bde {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_d25a(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
        >,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: i32,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: MaglevAssembler_ValueIsCompressed,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_5dcb::new_ZoneLabelRef_7eaa(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<i32>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args_8),
                CopyForDeferred_134::<MaglevAssembler_ValueIsCompressed>(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_ce552.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_e24dd(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_f029(
            (*this).function,
            &mut tuple_cat_d1a2(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_3ef32 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_5eed(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
        >,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: MaglevAssembler_ValueIsCompressed,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_9e85::new_ZoneLabelRef_d198(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args_8),
                CopyForDeferred_134::<MaglevAssembler_ValueIsCompressed>(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_ba639.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_57853(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_7b0f(
            (*this).function,
            &mut tuple_cat_8003(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_21f23 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_6029(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: i32,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: TrustedPointerTag,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_2566::new_ZoneLabelRef_b3ce(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<i32>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args_8),
                CopyForDeferred_134::<TrustedPointerTag>(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_02f43.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_92cf5(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_2673(
            (*this).function,
            &mut tuple_cat_8d37(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_82fe9 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_89e7(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
        args: ZoneLabelRef,
        args_5: *mut FunctionEntryStackCheck,
        args_6: Builtin,
        args_7: i32,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_fbed::new_ZoneLabelRef_d705(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred::<*mut FunctionEntryStackCheck>(compilation_info, args_5),
                CopyForDeferred_134::<Builtin>(compilation_info, args_6),
                CopyForDeferred_139::<i32>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_b6afe.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_c3eab(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3b12(
            (*this).function,
            &mut tuple_cat_46bd(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_351d2 {
    #[inline]
    pub unsafe fn new_Register_ref_8833(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut CheckedObjectToIndex,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_c151::new_Register_230a(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred::<*mut CheckedObjectToIndex>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_e329b.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_404be(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_81c7(
            (*this).function,
            &mut tuple_cat_6c96(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_3496c {
    #[inline]
    pub unsafe fn new_3752(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
        >,
        args: RegisterSnapshot,
        args_5: *mut MapCompare,
        args_6: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_043c::new_RegisterSnapshot_ac8d(
                CopyForDeferred_139::<RegisterSnapshot>(compilation_info, args),
                &mut CopyForDeferred_MapCompare(compilation_info, args_5),
                CopyForDeferred::<*mut CheckMapsWithMigrationAndDeopt>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_4587a.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_a0247(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_791c(
            (*this).function,
            &mut tuple_cat_fe2d(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_19b27 {
    #[inline]
    pub unsafe fn new_6ad0(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
        >,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: *mut MapCompare,
        args_7: *mut CheckMapsWithMigration,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_a153::new_RegisterSnapshot_cd2d(
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                &mut CopyForDeferred_MapCompare(compilation_info, args_6),
                CopyForDeferred::<*mut CheckMapsWithMigration>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_d5192.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_43f6e(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_a1e5(
            (*this).function,
            &mut tuple_cat_041e(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_69740 {
    #[inline]
    pub unsafe fn new_215d(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: Register,
        args_7: Register,
        args_8: *mut MigrateMapIfNeeded,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_5d7d::new_RegisterSnapshot_1c92(
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred::<*mut MigrateMapIfNeeded>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_1eab0.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_85466(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_08a3(
            (*this).function,
            &mut tuple_cat_9f5a(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_f50a8 {
    #[inline]
    pub unsafe fn new_Register_ref_f7c2(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
        args: Register,
        args_5: Register,
        args_6: *mut LoadContextSlot,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_cf59::new_Register_f61a(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred::<*mut LoadContextSlot>(compilation_info, args_6),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_7fb15.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_33c54(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_aca8(
            (*this).function,
            &mut tuple_cat_88e2(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_1e757 {
    #[inline]
    pub unsafe fn new_Register_ref_4971(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: RegisterSnapshot,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_b27f::new_Register_2f9b(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_139::<RegisterSnapshot>(compilation_info, args_7),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_f7871.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_c6673(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_0669(
            (*this).function,
            &mut tuple_cat_e458(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_8eb36 {
    #[inline]
    pub unsafe fn new_d097(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, DeoptimizeReason)>,
        args: *mut CheckValueEqualsString,
        args_5: ZoneLabelRef,
        args_6: DeoptimizeReason,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_7b02::new_4039(
                CopyForDeferred::<*mut CheckValueEqualsString>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                CopyForDeferred::<DeoptimizeReason>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_236a3.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_d0769(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_0e0a(
            (*this).function,
            &mut tuple_cat_3974(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_feee7 {
    #[inline]
    pub unsafe fn new_Register_ref_ce1a(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: *mut StoreContextSlotWithWriteBarrier,
        args_9: ZoneLabelRef,
        args_10: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_2717::new_Register_ee48(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred::<*mut StoreContextSlotWithWriteBarrier>(compilation_info, args_8),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_9),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_10),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_6972a.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_f7637(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_fde0(
            (*this).function,
            &mut tuple_cat_206b(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d3db8 {
    #[inline]
    pub unsafe fn new_CheckDerivedConstructResult_ptr(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        args: *mut CheckDerivedConstructResult,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: __Cr_tuple_39ed7::<*mut CheckDerivedConstructResult>::__Cr_new_T_617_7c417(CopyForDeferred::<
                *mut CheckDerivedConstructResult,
            >(
                compilation_info, args
            )),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_a0f89.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_b46ce(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_a0b6(
            (*this).function,
            &mut tuple_cat_fbcf(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_896d3 {
    #[inline]
    pub unsafe fn new_bfb2(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(
                *mut MaglevAssembler,
                RegisterSnapshot,
                u8,
                u8,
                u8,
                u8,
                u8,
                *mut HasInPrototypeChain,
                usize,
                usize,
            ),
        >,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: Register,
        args_9: Register,
        args_10: *mut HasInPrototypeChain,
        args_11: ZoneLabelRef,
        args_12: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_0973::new_RegisterSnapshot_5845(
                CopyForDeferred_139::<RegisterSnapshot>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<Register>(compilation_info, args_8),
                CopyForDeferred_134::<Register>(compilation_info, args_9),
                CopyForDeferred::<*mut HasInPrototypeChain>(compilation_info, args_10),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_11),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_12),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_09109.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_92aba(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_320b(
            (*this).function,
            &mut tuple_cat_3f6f(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_14c67 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_3ff3(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: *mut MaybeGrowFastElements,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_f195::new_ZoneLabelRef_4b3b(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred::<*mut MaybeGrowFastElements>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_f0277.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_e9c0c(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3798(
            (*this).function,
            &mut tuple_cat_56c7(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a5e8c {
    #[inline]
    pub unsafe fn new_Register_ref_ebb3(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: ZoneLabelRef,
        args_8: *mut Int32ToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_73a2::new_Register_61d1(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_7),
                CopyForDeferred::<*mut Int32ToNumber>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_53da8.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_72e17(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_e15e(
            (*this).function,
            &mut tuple_cat_6770(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_04300 {
    #[inline]
    pub unsafe fn new_Register_ref_e3bf(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut Uint32ToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_1cd8::new_Register_ef2e(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred::<*mut Uint32ToNumber>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_ea275.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_92f73(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_2e09(
            (*this).function,
            &mut tuple_cat_1cb2(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_7fbc9 {
    #[inline]
    pub unsafe fn new_Register_ref_ae06(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut IntPtrToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_3245::new_Register_8f0d(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred::<*mut IntPtrToNumber>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_d03c0.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_f7eb8(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_769f(
            (*this).function,
            &mut tuple_cat_018e(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_e36f5 {
    #[inline]
    pub unsafe fn new_Register_ref_ZoneLabelRef_ref(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_ZoneLabelRef::new_Register_ZoneLabelRef_0(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_1d826.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_76dd6(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_6db6(
            (*this).function,
            &mut tuple_cat_5e25(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_b916e {
    #[inline]
    pub unsafe fn new_Conversion_ff55(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, Object_Conversion, u8, u8, *mut ToNumberOrNumeric, usize)>,
        args: Object_Conversion,
        args_5: Register,
        args_6: Register,
        args_7: *mut ToNumberOrNumeric,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Conversion_3164::new_Conversion_57e8(
                CopyForDeferred::<Object_Conversion>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred::<*mut ToNumberOrNumeric>(compilation_info, args_7),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_0c023.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_8e451(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_5b89(
            (*this).function,
            &mut tuple_cat_3590(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_2eff9 {
    #[inline]
    pub unsafe fn new_ThrowReferenceErrorIfTdzHole_ptr(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        args: *mut ThrowReferenceErrorIfTdzHole,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: __Cr_tuple_39ed7::<*mut ThrowReferenceErrorIfTdzHole>::__Cr_new_T_617_7c417(CopyForDeferred::<
                *mut ThrowReferenceErrorIfTdzHole,
            >(
                compilation_info, args
            )),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_aeb52.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_879aa(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_46ec(
            (*this).function,
            &mut tuple_cat_ecc6(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_0b099 {
    #[inline]
    pub unsafe fn new_ThrowSuperNotCalledIfTdzHole_ptr(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        args: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: __Cr_tuple_39ed7::<*mut ThrowSuperNotCalledIfTdzHole>::__Cr_new_T_617_7c417(CopyForDeferred::<
                *mut ThrowSuperNotCalledIfTdzHole,
            >(
                compilation_info, args
            )),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_9c779.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_64f3e(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_aeb6(
            (*this).function,
            &mut tuple_cat_2178(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a3ffe {
    #[inline]
    pub unsafe fn new_9e7a(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        args: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: __Cr_tuple_39ed7::<*mut ThrowSuperAlreadyCalledIfNotTdzHole>::__Cr_new_T_617_7c417(
                CopyForDeferred::<*mut ThrowSuperAlreadyCalledIfNotTdzHole>(compilation_info, args),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_02230.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_34f9f(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_e4f3(
            (*this).function,
            &mut tuple_cat_7a46(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_97260 {
    #[inline]
    pub unsafe fn new_ThrowIfNotCallable_ptr(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        args: *mut ThrowIfNotCallable,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: __Cr_tuple_39ed7::<*mut ThrowIfNotCallable>::__Cr_new_T_617_7c417(CopyForDeferred::<
                *mut ThrowIfNotCallable,
            >(
                compilation_info, args
            )),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_9d980.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_1694b(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3cab(
            (*this).function,
            &mut tuple_cat_3c01(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_fcd64 {
    #[inline]
    pub unsafe fn new_ThrowIfNotSuperConstructor_ptr(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        args: *mut ThrowIfNotSuperConstructor,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: __Cr_tuple_39ed7::<*mut ThrowIfNotSuperConstructor>::__Cr_new_T_617_7c417(CopyForDeferred::<
                *mut ThrowIfNotSuperConstructor,
            >(
                compilation_info, args
            )),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_5cab3.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_b691c(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_4f01(
            (*this).function,
            &mut tuple_cat_7d3c(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a0a88 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_12e5(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
        args: ZoneLabelRef,
        args_5: *mut CheckedInternalizedString,
        args_6: Register,
        args_7: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_fd46::new_ZoneLabelRef_cdcd(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred::<*mut CheckedInternalizedString>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_de08b.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_0c9b2(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_7c50(
            (*this).function,
            &mut tuple_cat_0509(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_3535b {
    #[inline]
    pub unsafe fn new_Register_ref_6fe0(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: __Cr_optional_15d95<Register>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_311b::new_Register_25ea(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_139::<RegisterSnapshot>(compilation_info, args_6),
                CopyForDeferred_139::<MapRef>(compilation_info, args_7),
                CopyForDeferred_134::<bool>(compilation_info, args_8),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_9),
                CopyForDeferred_134::<__Cr_optional_15d95<Register>>(compilation_info, args_10),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_880f6.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_22036(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3768(
            (*this).function,
            &mut tuple_cat_52e4(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_b787d {
    #[inline]
    pub unsafe fn new_Register_ref_b37f(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: __Cr_optional_15d95<Register>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_311b::new_Register_25ea(
                CopyForDeferred_134::<Register>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_139::<RegisterSnapshot>(compilation_info, args_6),
                CopyForDeferred_139::<MapRef>(compilation_info, args_7),
                CopyForDeferred_134::<bool>(compilation_info, args_8),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_9),
                CopyForDeferred_134::<__Cr_optional_15d95<Register>>(compilation_info, args_10),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_d6d04.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_3e8c9(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3768(
            (*this).function,
            &mut tuple_cat_52e4(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_4f35e {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_901e(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
        args: ZoneLabelRef,
        args_5: *mut HandleNoHeapWritesInterrupt,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_Node_ptr::new_ZoneLabelRef_48a7(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred::<*mut HandleNoHeapWritesInterrupt>(compilation_info, args_5),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_a3e78.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_be596(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_f75b(
            (*this).function,
            &mut tuple_cat_5ed1(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_0bf56 {
    #[inline]
    pub unsafe fn new_XMMRegister_ref_a483(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_XMMRegister_c68c::new_XMMRegister_76c1(
                CopyForDeferred_134::<XMMRegister>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_3809a.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_2ed02(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_0e7c(
            (*this).function,
            &mut tuple_cat_73d3(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_e9484 {
    #[inline]
    pub unsafe fn new_XMMRegister_ref_0469(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_XMMRegister_c68c::new_XMMRegister_76c1(
                CopyForDeferred_134::<XMMRegister>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_5ab6f.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_b31ff(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_0e7c(
            (*this).function,
            &mut tuple_cat_73d3(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_ab1a9 {
    #[inline]
    pub unsafe fn new_cfb3(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: Register,
        args_7: Register,
        args_8: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_4c92::new_RegisterSnapshot_93a0(
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<Register>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_385a5.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_1f05e(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_b933(
            (*this).function,
            &mut tuple_cat_9fca(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_dabb1 {
    #[inline]
    pub unsafe fn new_Mode_ref_ca83(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<
            unsafe fn(
                *mut MaglevAssembler,
                BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
                RegisterSnapshot,
                usize,
                u8,
                u8,
                u8,
            ),
        >,
        args: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        args_5: RegisterSnapshot,
        args_6: ZoneLabelRef,
        args_7: Register,
        args_8: Register,
        args_9: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Mode_3a5f::new_Mode_9968(
                CopyForDeferred_134::<BuiltinStringPrototypeCharCodeOrCodePointAt_Mode>(compilation_info, args),
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<Register>(compilation_info, args_8),
                CopyForDeferred_134::<Register>(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_c1b12.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_8821e(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_dd1c(
            (*this).function,
            &mut tuple_cat_1d31(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_63de3 {
    #[inline]
    pub unsafe fn new_XMMRegister_ref_7960(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_XMMRegister_e29d::new_XMMRegister_a208(
                CopyForDeferred_134::<XMMRegister>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_a8827.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_d5c01(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_d761(
            (*this).function,
            &mut tuple_cat_92a6(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_cb3aa {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_2b96(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
        args: ZoneLabelRef,
        args_5: *mut LoadDictionaryField,
        args_6: Register,
        args_7: Register,
        args_8: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_6cb9::new_ZoneLabelRef_37f2(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred::<*mut LoadDictionaryField>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<Register>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_7cb7d.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_2df05(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3379(
            (*this).function,
            &mut tuple_cat_a789(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d6650 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_d7c4(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
        args: ZoneLabelRef,
        args_5: ZoneLabelRef,
        args_6: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_5582::new_ZoneLabelRef_b5a4(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_7a92d.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_73d3f(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_b0ed(
            (*this).function,
            &mut tuple_cat_61d2(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d8f4b {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_0825(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: *mut Int32ModulusWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_e230::new_ZoneLabelRef_dde0(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred::<*mut Int32ModulusWithOverflow>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_2f684.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_67a52(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_6be5(
            (*this).function,
            &mut tuple_cat_5ce1(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_38333 {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_7c63(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: *mut Int32ModulusWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_9e23::new_ZoneLabelRef_78bc(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred::<*mut Int32ModulusWithOverflow>(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_0f09d.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_dc0c4(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_6888(
            (*this).function,
            &mut tuple_cat_ab67(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_89e1b {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_827d(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: *mut Int32DivideWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_67f5::new_ZoneLabelRef_9e45(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred::<*mut Int32DivideWithOverflow>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_40b83.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_7d6c7(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_8b20(
            (*this).function,
            &mut tuple_cat_0345(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_ee403 {
    #[inline]
    pub unsafe fn new_0344(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Builtin,
        args_7: i32,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_52f3::new_RegisterSnapshot_c3e8(
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred::<Builtin>(compilation_info, args_6),
                CopyForDeferred_134::<i32>(compilation_info, args_7),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_1b914.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_748b2(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_181d(
            (*this).function,
            &mut tuple_cat_4b72(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_f5983 {
    #[inline]
    pub unsafe fn new_70bb(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Builtin,
        args_7: Register,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_RegisterSnapshot_2c8f::new_RegisterSnapshot_5a9e(
                CopyForDeferred_134::<RegisterSnapshot>(compilation_info, args),
                CopyForDeferred_134::<Register>(compilation_info, args_5),
                CopyForDeferred::<Builtin>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_ed1ce.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_dd314(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_0cb2(
            (*this).function,
            &mut tuple_cat_e434(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_1674b {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_8388(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, ReduceInterruptBudgetType)>,
        args: ZoneLabelRef,
        args_5: *mut Node,
        args_6: ReduceInterruptBudgetType,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_f8d4::new_ZoneLabelRef_0b76(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<*mut Node>(compilation_info, args_5),
                CopyForDeferred_134::<ReduceInterruptBudgetType>(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_e176d.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_bf468(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_9f15(
            (*this).function,
            &mut tuple_cat_4532(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_8622a {
    #[inline]
    pub unsafe fn new_ZoneLabelRef_ref_57c4(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: MaglevAssembler_TemporaryRegisterScope_SavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
        args: ZoneLabelRef,
        args_5: *mut ReduceInterruptBudgetForLoop,
        args_6: Register,
        args_7: Register,
        args_8: FeedbackSlot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_ZoneLabelRef_6440::new_ZoneLabelRef_a75b(
                CopyForDeferred_134::<ZoneLabelRef>(compilation_info, args),
                CopyForDeferred_134::<*mut ReduceInterruptBudgetForLoop>(compilation_info, args_5),
                CopyForDeferred_134::<Register>(compilation_info, args_6),
                CopyForDeferred_134::<Register>(compilation_info, args_7),
                CopyForDeferred_134::<FeedbackSlot>(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_cfa90.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn detail_Generate_MaglevAssembler_ptr_524bc(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(scratch_scope);
        apply_fn_ref_3cd4(
            (*this).function,
            &mut tuple_cat_5e72(&mut __Cr_make_tuple_T_1148_7d1d1::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_7f4b(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_EnsureWritableFastElements_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut RegisterSnapshot,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_d2518>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_d2518::new_ZoneLabelRef_ref_a824(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_EnsureWritableFastElements_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_db52(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_ToBoolean_Lambda_178,
        args: *mut Register,
        args_3: *mut ZoneLabelRef,
        args_4: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_b95f9>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_b95f9::new_Register_ref_e392(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_ToBoolean_Lambda_178::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_035a(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_ToBoolean_Lambda_256,
        args: *mut Register,
        args_3: *mut ZoneLabelRef,
        args_4: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_baf0c>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_baf0c::new_Register_ref_5176(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_ToBoolean_Lambda_256::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_352b(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_ToBoolean_Lambda_270,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
        args_5: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_6cb66>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_6cb66::new_Register_ref_9336(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_ToBoolean_Lambda_270::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_d98e(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<0>,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut i32,
        args_5: *mut Register,
        args_6: *mut RegisterSnapshot,
        args_7: *mut MaglevAssembler_ValueIsCompressed,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_a9bde>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_a9bde::new_ZoneLabelRef_ref_d25a(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda::<0>::maglev_to_fn_const_5a245(
                    deferred_code_gen,
                ),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_69b8(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<1>,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut RegisterSnapshot,
        args_7: *mut MaglevAssembler_ValueIsCompressed,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_3ef32>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_3ef32::new_ZoneLabelRef_ref_5eed(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda::<1>::maglev_to_fn_const_c06c1(
                    deferred_code_gen,
                ),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_2c34(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut i32,
        args_5: *mut Register,
        args_6: *mut RegisterSnapshot,
        args_7: *mut TrustedPointerTag,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_21f23>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_21f23::new_ZoneLabelRef_ref_6029(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_d84a(
        this: *mut Self,
        deferred_code_gen: *mut FunctionEntryStackCheck_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut FunctionEntryStackCheck,
        args_4: *mut Builtin,
        args_5: *const i32,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_82fe9>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_82fe9::new_ZoneLabelRef_ref_89e7(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                FunctionEntryStackCheck_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_ec0a(
        this: *mut Self,
        deferred_code_gen: *mut CheckedObjectToIndex_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
        args_5: *mut *mut CheckedObjectToIndex,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_351d2>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_351d2::new_Register_ref_8833(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                CheckedObjectToIndex_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_702b(
        this: *mut Self,
        deferred_code_gen: *mut CheckMapsWithMigrationAndDeopt_GenerateCode_Lambda,
        args: *const RegisterSnapshot,
        args_3: *mut MapCompare,
        args_4: *mut *mut CheckMapsWithMigrationAndDeopt,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_3496c>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_3496c::new_3752(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                CheckMapsWithMigrationAndDeopt_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_4ac1(
        this: *mut Self,
        deferred_code_gen: *mut CheckMapsWithMigration_GenerateCode_Lambda,
        args: *mut RegisterSnapshot,
        args_3: *mut ZoneLabelRef,
        args_4: *mut MapCompare,
        args_5: *mut *mut CheckMapsWithMigration,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_19b27>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_19b27::new_6ad0(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                CheckMapsWithMigration_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_affb(
        this: *mut Self,
        deferred_code_gen: *mut MigrateMapIfNeeded_GenerateCode_Lambda,
        args: *mut RegisterSnapshot,
        args_3: *mut ZoneLabelRef,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut *mut MigrateMapIfNeeded,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_69740>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_69740::new_215d(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MigrateMapIfNeeded_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_f3dc(
        this: *mut Self,
        deferred_code_gen: *mut LoadContextSlot_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut *mut LoadContextSlot,
        args_5: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_f50a8>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_f50a8::new_Register_ref_f7c2(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                LoadContextSlot_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_2c94(
        this: *mut Self,
        deferred_code_gen: *mut LoadTaggedFieldByFieldIndex_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *const RegisterSnapshot,
        args_6: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_1e757>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_1e757::new_Register_ref_4971(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                LoadTaggedFieldByFieldIndex_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_dd31(
        this: *mut Self,
        deferred_code_gen: *mut CheckValueEqualsString_GenerateCode_Lambda,
        args: *mut *mut CheckValueEqualsString,
        args_3: *mut ZoneLabelRef,
        args_4: *mut DeoptimizeReason,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_8eb36>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_8eb36::new_d097(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                CheckValueEqualsString_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_7610(
        this: *mut Self,
        deferred_code_gen: *mut StoreContextSlotWithWriteBarrier_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut *mut StoreContextSlotWithWriteBarrier,
        args_7: *mut ZoneLabelRef,
        args_8: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_feee7>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_feee7::new_Register_ref_ce1a(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                StoreContextSlotWithWriteBarrier_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_160f(
        this: *mut Self,
        deferred_code_gen: *mut CheckDerivedConstructResult_GenerateCode_Lambda,
        args: *mut *mut CheckDerivedConstructResult,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_d3db8>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_d3db8::new_CheckDerivedConstructResult_ptr(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                CheckDerivedConstructResult_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_727f(
        this: *mut Self,
        deferred_code_gen: *mut HasInPrototypeChain_GenerateCode_Lambda,
        args: *const RegisterSnapshot,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut Register,
        args_8: *mut *mut HasInPrototypeChain,
        args_9: *mut ZoneLabelRef,
        args_10: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_896d3>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_896d3::new_bfb2(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                HasInPrototypeChain_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
                *args_9,
                *args_10,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_3e7a(
        this: *mut Self,
        deferred_code_gen: *mut MaybeGrowFastElements_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut *mut MaybeGrowFastElements,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_14c67>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_14c67::new_ZoneLabelRef_ref_3ff3(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaybeGrowFastElements_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_a36f(
        this: *mut Self,
        deferred_code_gen: *mut Int32ToNumber_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut ZoneLabelRef,
        args_6: *mut *mut Int32ToNumber,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_a5e8c>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_a5e8c::new_Register_ref_ebb3(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                Int32ToNumber_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_59b5(
        this: *mut Self,
        deferred_code_gen: *mut Uint32ToNumber_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
        args_5: *mut *mut Uint32ToNumber,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_04300>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_04300::new_Register_ref_e3bf(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                Uint32ToNumber_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_0ed3(
        this: *mut Self,
        deferred_code_gen: *mut IntPtrToNumber_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
        args_5: *mut *mut IntPtrToNumber,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_7fbc9>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_7fbc9::new_Register_ref_ae06(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                IntPtrToNumber_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_1dd6(
        this: *mut Self,
        deferred_code_gen: *mut HoleyFloat64ToTagged_GenerateCode_Lambda,
        args: *mut Register,
        args_3: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_e36f5>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_e36f5::new_Register_ref_ZoneLabelRef_ref(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                HoleyFloat64ToTagged_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_a3fe(
        this: *mut Self,
        deferred_code_gen: *mut ToNumberOrNumeric_GenerateCode_Lambda,
        args: *mut Object_Conversion,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut *mut ToNumberOrNumeric,
        args_6: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_b916e>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_b916e::new_Conversion_ff55(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                ToNumberOrNumeric_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_922a(
        this: *mut Self,
        deferred_code_gen: *mut ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda,
        args: *mut *mut ThrowReferenceErrorIfTdzHole,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_2eff9>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_2eff9::new_ThrowReferenceErrorIfTdzHole_ptr(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_3145(
        this: *mut Self,
        deferred_code_gen: *mut ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda,
        args: *mut *mut ThrowSuperNotCalledIfTdzHole,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_0b099>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_0b099::new_ThrowSuperNotCalledIfTdzHole_ptr(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_872d(
        this: *mut Self,
        deferred_code_gen: *mut ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda,
        args: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_a3ffe>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_a3ffe::new_9e7a(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_ThrowIfNotCallable_ptr(
        this: *mut Self,
        deferred_code_gen: *mut ThrowIfNotCallable_GenerateCode_Lambda,
        args: *mut *mut ThrowIfNotCallable,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_97260>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_97260::new_ThrowIfNotCallable_ptr(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                ThrowIfNotCallable_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_8fbb(
        this: *mut Self,
        deferred_code_gen: *mut ThrowIfNotSuperConstructor_GenerateCode_Lambda,
        args: *mut *mut ThrowIfNotSuperConstructor,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_fcd64>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_fcd64::new_ThrowIfNotSuperConstructor_ptr(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                ThrowIfNotSuperConstructor_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_b6f6(
        this: *mut Self,
        deferred_code_gen: *mut CheckedInternalizedString_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut CheckedInternalizedString,
        args_4: *mut Register,
        args_5: *mut Register,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_a0a88>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_a0a88::new_ZoneLabelRef_ref_12e5(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                CheckedInternalizedString_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_c27b(
        this: *mut Self,
        deferred_code_gen: *mut GenerateTransitionElementsKind_Lambda<TransitionElementsKindOrCheckMap>,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *const RegisterSnapshot,
        args_5: *const MapRef,
        args_6: *mut bool,
        args_7: *mut ZoneLabelRef,
        args_8: *mut __Cr_optional_15d95<Register>,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_3535b>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_3535b::new_Register_ref_6fe0(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                GenerateTransitionElementsKind_Lambda::<TransitionElementsKindOrCheckMap>::local_to_fn_const_1b49f(
                    deferred_code_gen,
                ),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_7675(
        this: *mut Self,
        deferred_code_gen: *mut GenerateTransitionElementsKind_Lambda<TransitionElementsKind>,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *const RegisterSnapshot,
        args_5: *const MapRef,
        args_6: *mut bool,
        args_7: *mut ZoneLabelRef,
        args_8: *mut __Cr_optional_15d95<Register>,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_b787d>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_b787d::new_Register_ref_b37f(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                GenerateTransitionElementsKind_Lambda::<TransitionElementsKind>::local_to_fn_const_0d5df(
                    deferred_code_gen,
                ),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_144f(
        this: *mut Self,
        deferred_code_gen: *mut HandleNoHeapWritesInterrupt_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut HandleNoHeapWritesInterrupt,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_4f35e>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_4f35e::new_ZoneLabelRef_ref_901e(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                HandleNoHeapWritesInterrupt_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_97d5(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_JumpIfUndefinedNan_Lambda,
        args: *mut XMMRegister,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
        args_5: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_0bf56>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_0bf56::new_XMMRegister_ref_a483(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_JumpIfUndefinedNan_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_062a(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_JumpIfHoleNan_Lambda,
        args: *mut XMMRegister,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
        args_5: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_e9484>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_e9484::new_XMMRegister_ref_0469(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_JumpIfHoleNan_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_3d63(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_StringFromCharCode_Lambda,
        args: *mut RegisterSnapshot,
        args_3: *mut ZoneLabelRef,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_ab1a9>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_ab1a9::new_cfb3(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_StringFromCharCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_Mode_ref_9697(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_StringCharCodeOrCodePointAt_Lambda,
        args: *mut BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        args_3: *mut RegisterSnapshot,
        args_4: *mut ZoneLabelRef,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut Register,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_dabb1>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_dabb1::new_Mode_ref_ca83(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_StringCharCodeOrCodePointAt_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_e77b(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_TruncateDoubleToInt32_Lambda,
        args: *mut XMMRegister,
        args_3: *mut Register,
        args_4: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_63de3>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_63de3::new_XMMRegister_ref_7960(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                MaglevAssembler_TruncateDoubleToInt32_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_bc33(
        this: *mut Self,
        deferred_code_gen: *mut LoadDictionaryField_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut LoadDictionaryField,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_cb3aa>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_cb3aa::new_ZoneLabelRef_ref_2b96(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                LoadDictionaryField_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_12f1(
        this: *mut Self,
        deferred_code_gen: *mut Int32Divide_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut ZoneLabelRef,
        args_4: *mut Register,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_d6650>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_d6650::new_ZoneLabelRef_ref_d7c4(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                Int32Divide_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_9d2d(
        this: *mut Self,
        deferred_code_gen: *mut Int32ModulusWithOverflow_GenerateCode_Lambda_495,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut *mut Int32ModulusWithOverflow,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_d8f4b>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_d8f4b::new_ZoneLabelRef_ref_0825(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                Int32ModulusWithOverflow_GenerateCode_Lambda_495::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_83a0(
        this: *mut Self,
        deferred_code_gen: *mut Int32ModulusWithOverflow_GenerateCode_Lambda_507,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut *mut Int32ModulusWithOverflow,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_38333>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_38333::new_ZoneLabelRef_ref_7c63(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                Int32ModulusWithOverflow_GenerateCode_Lambda_507::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_e750(
        this: *mut Self,
        deferred_code_gen: *mut Int32DivideWithOverflow_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut *mut Int32DivideWithOverflow,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_Lambda_89e1b>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_Lambda_89e1b::new_ZoneLabelRef_ref_827d(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                Int32DivideWithOverflow_GenerateCode_Lambda::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_fn_ref_51f0(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, RegisterSnapshot, u8, Builtin, i32, usize)>,
        args: *mut RegisterSnapshot,
        args_3: *mut Register,
        args_4: *mut Builtin,
        args_5: *mut i32,
        args_6: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_fn_ref_ee403>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_fn_ref_ee403::new_0344(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_fn_ref_0368(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, RegisterSnapshot, u8, Builtin, u8, usize)>,
        args: *mut RegisterSnapshot,
        args_3: *mut Register,
        args_4: *mut Builtin,
        args_5: *mut Register,
        args_6: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_fn_ref_f5983>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_fn_ref_f5983::new_70bb(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_fn_ref_8f61(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, usize, *mut Node, ReduceInterruptBudgetType)>,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut Node,
        args_4: *mut ReduceInterruptBudgetType,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_fn_ref_1674b>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_fn_ref_1674b::new_ZoneLabelRef_ref_8388(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_fn_ref_9aee(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut ReduceInterruptBudgetForLoop,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut FeedbackSlot,
    ) -> *mut Label {
        rt::local!(scratch_scope, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let deferred_code = Zone::internal_New_T_102_41a51::<detail_DeferredCodeInfoImpl_fn_ref_8622a>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            detail_DeferredCodeInfoImpl_fn_ref_8622a::new_ZoneLabelRef_ref_57c4(
                Self::compilation_info(this),
                MaglevAssembler_TemporaryRegisterScope::CopyForDefer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    /// Note this doesn't take capturing lambdas by design, since state may
    /// change until `deferred_code_gen` is actually executed. Use either a
    /// non-capturing lambda, or a plain function pointer.
    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_bc95(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut MaglevAssembler_EnsureWritableFastElements_Lambda,
        args: *mut ZoneLabelRef,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut RegisterSnapshot,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db72f.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_7f4b(this, deferred_code_gen, args, args_4, args_5, args_6),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_e58c(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut FunctionEntryStackCheck_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_4: *mut *mut FunctionEntryStackCheck,
        args_5: *mut Builtin,
        args_6: *const i32,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9bb6f.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_d84a(this, deferred_code_gen, args, args_4, args_5, args_6),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_6308(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut LoadContextSlot_GenerateCode_Lambda,
        args: *mut Register,
        args_4: *mut Register,
        args_5: *mut *mut LoadContextSlot,
        args_6: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dbd00.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_f3dc(this, deferred_code_gen, args, args_4, args_5, args_6),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_6a78(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut StoreContextSlotWithWriteBarrier_GenerateCode_Lambda,
        args: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut *mut StoreContextSlotWithWriteBarrier,
        args_8: *mut ZoneLabelRef,
        args_9: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd2a9.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_7610(
                this,
                deferred_code_gen,
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
            ),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_2ca5(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut HasInPrototypeChain_GenerateCode_Lambda,
        args: *const RegisterSnapshot,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut Register,
        args_8: *mut Register,
        args_9: *mut *mut HasInPrototypeChain,
        args_10: *mut ZoneLabelRef,
        args_11: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e6fbd.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_727f(
                this,
                deferred_code_gen,
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
            ),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_0671(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut ToNumberOrNumeric_GenerateCode_Lambda,
        args: *mut Object_Conversion,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut *mut ToNumberOrNumeric,
        args_7: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3aa59.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_a3fe(this, deferred_code_gen, args, args_4, args_5, args_6, args_7),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_6763(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda,
        args: *mut *mut ThrowReferenceErrorIfTdzHole,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d696f.p() }),
            );
        }
        Self::JumpIf(this, cond, Self::MakeDeferredCode_Lambda_922a(this, deferred_code_gen, args), Label::kFar);
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_6174(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda,
        args: *mut *mut ThrowSuperNotCalledIfTdzHole,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e907a.p() }),
            );
        }
        Self::JumpIf(this, cond, Self::MakeDeferredCode_Lambda_3145(this, deferred_code_gen, args), Label::kFar);
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_09de(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda,
        args: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb833.p() }),
            );
        }
        Self::JumpIf(this, cond, Self::MakeDeferredCode_Lambda_872d(this, deferred_code_gen, args), Label::kFar);
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_697a(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut MaglevAssembler_StringFromCharCode_Lambda,
        args: *mut RegisterSnapshot,
        args_4: *mut ZoneLabelRef,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut Register,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1687.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_3d63(this, deferred_code_gen, args, args_4, args_5, args_6, args_7),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_14ae(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut MaglevAssembler_TruncateDoubleToInt32_Lambda,
        args: *mut XMMRegister,
        args_4: *mut Register,
        args_5: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4bdd1.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_e77b(this, deferred_code_gen, args, args_4, args_5),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_1a00(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut Int32Divide_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_4: *mut ZoneLabelRef,
        args_5: *mut Register,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3f48c.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_12f1(this, deferred_code_gen, args, args_4, args_5),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_d446(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut Int32ModulusWithOverflow_GenerateCode_Lambda_495,
        args: *mut ZoneLabelRef,
        args_4: *mut Register,
        args_5: *mut *mut Int32ModulusWithOverflow,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d123.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_9d2d(this, deferred_code_gen, args, args_4, args_5),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_a54c(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut Int32ModulusWithOverflow_GenerateCode_Lambda_507,
        args: *mut ZoneLabelRef,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut *mut Int32ModulusWithOverflow,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_92299.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_83a0(this, deferred_code_gen, args, args_4, args_5, args_6),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_Lambda_dce0(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut Int32DivideWithOverflow_GenerateCode_Lambda,
        args: *mut ZoneLabelRef,
        args_4: *mut Register,
        args_5: *mut *mut Int32DivideWithOverflow,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bca9d.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_Lambda_e750(this, deferred_code_gen, args, args_4, args_5),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_fn_ref_5b0e(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, RegisterSnapshot, u8, Builtin, i32, usize)>,
        args: *mut RegisterSnapshot,
        args_4: *mut Register,
        args_5: *mut Builtin,
        args_6: *mut i32,
        args_7: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_164ae.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_fn_ref_51f0(this, deferred_code_gen, args, args_4, args_5, args_6, args_7),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_fn_ref_2ee0(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, RegisterSnapshot, u8, Builtin, u8, usize)>,
        args: *mut RegisterSnapshot,
        args_4: *mut Register,
        args_5: *mut Builtin,
        args_6: *mut Register,
        args_7: *mut ZoneLabelRef,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8784c.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_fn_ref_0368(this, deferred_code_gen, args, args_4, args_5, args_6, args_7),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn JumpToDeferredIf_fn_ref_bc06(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, usize, *mut Node, ReduceInterruptBudgetType)>,
        args: *mut ZoneLabelRef,
        args_4: *mut *mut Node,
        args_5: *mut ReduceInterruptBudgetType,
    ) {
        if FlagValues::code_comments.to_bool() {
            AssemblerBase::RecordComment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Jump to deferred code".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_059e9.p() }),
            );
        }
        Self::JumpIf(
            this,
            cond,
            Self::MakeDeferredCode_fn_ref_8f61(this, deferred_code_gen, args, args_4, args_5),
            Label::kFar,
        );
    }
}

#[inline]
pub unsafe fn AllocateSlow_i32(
    masm: *mut MaglevAssembler,
    mut register_snapshot: RegisterSnapshot,
    object: Register,
    builtin: Builtin,
    size_in_bytes: i32,
    mut done: ZoneLabelRef,
) {
    // Remove {object} from snapshot, since it is the returned allocated
    // HeapObject.
    RegListBase::<Register>::clear(&raw mut register_snapshot.live_registers, object);
    RegListBase::<Register>::clear(&raw mut register_snapshot.live_tagged_registers, object);
    {
        let mut save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot);
        let _save_register_state = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Move(
            masm,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::internal_GetRegisterParameter_i32_3b7b4(
                AllocateDescriptor::kRequestedSize,
            ),
            size_in_bytes,
        );
        MaglevAssembler::CallBuiltin(masm, builtin);
        SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
        MaglevAssembler::Move_Register(masm, object, kReturnRegister0);
    }
    MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
}

pub unsafe fn AllocateSlow_i32_plain(
    p0: *mut MaglevAssembler,
    p1: RegisterSnapshot,
    p2: u8,
    p3: Builtin,
    p4: i32,
    p5: usize,
) {
    AllocateSlow_i32(p0, p1, rt::same_bytes(p2), p3, p4, rt::same_bytes(p5))
}

#[inline]
pub unsafe fn AllocateSlow_Register(
    masm: *mut MaglevAssembler,
    mut register_snapshot: RegisterSnapshot,
    object: Register,
    builtin: Builtin,
    size_in_bytes: Register,
    mut done: ZoneLabelRef,
) {
    // Remove {object} from snapshot, since it is the returned allocated
    // HeapObject.
    RegListBase::<Register>::clear(&raw mut register_snapshot.live_registers, object);
    RegListBase::<Register>::clear(&raw mut register_snapshot.live_tagged_registers, object);
    {
        let mut save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot);
        let _save_register_state = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Move_Register(
            masm,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::internal_GetRegisterParameter_i32_3b7b4(
                AllocateDescriptor::kRequestedSize,
            ),
            size_in_bytes,
        );
        MaglevAssembler::CallBuiltin(masm, builtin);
        SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
        MaglevAssembler::Move_Register(masm, object, kReturnRegister0);
    }
    MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
}

pub unsafe fn AllocateSlow_Register_plain(
    p0: *mut MaglevAssembler,
    p1: RegisterSnapshot,
    p2: u8,
    p3: Builtin,
    p4: u8,
    p5: usize,
) {
    AllocateSlow_Register(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), rt::same_bytes(p5))
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn AssertContextCellState(
        this: *mut Self,
        cell: Register,
        state: ContextCell_State,
        condition: Condition,
    ) {
        if !FlagValues::slow_debug_code.to_bool() {
            return;
        }
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
        Self::LoadContextCellState(this, scratch, cell);
        Self::CompareInt32AndAssert(this, scratch, state, condition, abort_reason::kUnexpectedValue);
    }

    #[inline]
    pub unsafe fn LoadContextCellTaggedValue(this: *mut Self, value: Register, cell: Register) {
        const { assert!(ContextCell::kConst == 0) };
        const { assert!(ContextCell::kSmi == 1) };
        Self::AssertContextCellState(this, cell, ContextCell::kSmi, kLessThanEqual);
        Self::LoadTaggedField_Register(this, value, cell, offset_of!(ContextCell, tagged_value_) as i32);
    }

    /// Whether {value} is a constant that {StoreTaggedFieldNoWriteBarrier} can
    /// store as an immediate, without materializing it in a register.
    #[inline]
    pub unsafe fn CanStoreTaggedConstant(value: *mut ValueNode) -> bool {
        if !Self::kSupportsStoreTaggedConstant {
            return false;
        }
        match NodeBase::opcode(&raw const (*value).base.base) {
            opcode::kSmiConstant | opcode::kHeapConstant => true,
            opcode::kRootConstant => {
                MacroAssemblerBase::CanBeImmediate(RootConstant::index(NodeBase::Cast::<RootConstant>(
                    &raw mut (*value).base.base,
                )))
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn CompareInstanceTypeAndJumpIf(
        this: *mut Self,
        map: Register,
        type_: InstanceType,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Self::CompareInstanceType(this, map, type_);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareRootAndEmitEagerDeoptIf_CheckNotHole(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNotHole,
    ) {
        MacroAssembler::CompareRoot_Register(this as *mut MacroAssembler, reg, index, comparison_mode::kDefault);
        Self::EmitEagerDeoptIf_CheckNotHole(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn CompareRootAndEmitEagerDeoptIf_CheckNotUndefined(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNotUndefined,
    ) {
        MacroAssembler::CompareRoot_Register(this as *mut MacroAssembler, reg, index, comparison_mode::kDefault);
        Self::EmitEagerDeoptIf_CheckNotUndefined(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn CompareMapWithRootAndEmitEagerDeoptIf_CheckNumber(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        scratch: Register,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNumber,
    ) {
        Self::CompareMapWithRoot(this, reg, index, scratch);
        Self::EmitEagerDeoptIf_CheckNumber(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn CompareTaggedRootAndEmitEagerDeoptIf_CheckNumber(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNumber,
    ) {
        MacroAssembler::CompareTaggedRoot(this as *mut MacroAssembler, reg, index);
        Self::EmitEagerDeoptIf_CheckNumber(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn CompareUInt32AndEmitEagerDeoptIf_CheckUint32IsSmi(
        this: *mut Self,
        reg: Register,
        imm: i32,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckUint32IsSmi,
    ) {
        MacroAssembler::Cmp(this as *mut MacroAssembler, reg, imm);
        Self::EmitEagerDeoptIf_CheckUint32IsSmi(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn CompareInt32AndBranch(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::CompareInt32AndBranch_Label_ptr(
            this,
            r1,
            value,
            cond,
            BasicBlock::label(if_true),
            Label::kFar,
            if_true == next_block,
            BasicBlock::label(if_false),
            Label::kFar,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn CompareInt32AndBranch_Register_Register_Condition_BasicBlock_ptr_Basi(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::CompareInt32AndBranch_Register_Register_Condition_Label_ptr_Distance_(
            this,
            r1,
            r2,
            cond,
            BasicBlock::label(if_true),
            Label::kFar,
            if_true == next_block,
            BasicBlock::label(if_false),
            Label::kFar,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn CompareIntPtrAndBranch(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::CompareIntPtrAndBranch_Label_ptr(
            this,
            r1,
            value,
            cond,
            BasicBlock::label(if_true),
            Label::kFar,
            if_true == next_block,
            BasicBlock::label(if_false),
            Label::kFar,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn Branch(
        this: *mut Self,
        condition: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::Branch_Label_ptr(
            this,
            condition,
            BasicBlock::label(if_true),
            Label::kFar,
            if_true == next_block,
            BasicBlock::label(if_false),
            Label::kFar,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn Branch_Label_ptr(
        this: *mut Self,
        condition: Condition,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        if fallthrough_when_false {
            if fallthrough_when_true {
                // If both paths are a fallthrough, do nothing.
                return;
            }
            // Jump over the false block if true, otherwise fall through into it.
            Self::JumpIf(this, condition, if_true, true_distance);
        } else {
            // Jump to the false block if true.
            Self::JumpIf(this, NegateCondition(condition), if_false, false_distance);
            // Jump to the true block if it's not the next block.
            if !fallthrough_when_true {
                Self::Jump(this, if_true, true_distance);
            }
        }
    }

    #[inline]
    pub unsafe fn LoadTaggedField(this: *mut Self, result: Register, operand: Operand) {
        MacroAssembler::LoadTaggedField(this as *mut MacroAssembler, result, operand);
    }

    #[inline]
    pub unsafe fn LoadTaggedField_Register(this: *mut Self, result: Register, object: Register, offset: i32) {
        MacroAssembler::LoadTaggedField(this as *mut MacroAssembler, result, FieldMemOperand(object, offset));
    }

    #[inline]
    pub unsafe fn LoadAndUntagTaggedSignedField(this: *mut Self, result: Register, object: Register, offset: i32) {
        MacroAssembler::SmiUntagField(this as *mut MacroAssembler, result, FieldMemOperand(object, offset));
    }

    #[inline]
    pub unsafe fn LoadHeapNumberOrOddballValue(this: *mut Self, result: XMMRegister, object: Register) {
        const { assert!(offset_of!(HeapNumber, value_) == offset_of!(Oddball, to_number_raw_)) };
        Self::LoadHeapNumberValue(this, result, object);
    }
}

pub unsafe fn PushArgumentsForBuiltin_41fe(
    mut masm: *mut MaglevAssembler,
    mut args: __Cr_tuple_39ed7<transform_view<CallWithSpread_args_no_spread_Lambda>>,
) {
    apply_Lambda_234f(
        &mut PushArgumentsForBuiltin_41fe_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
        &raw mut args,
    );
}

pub unsafe fn PushArgumentsForBuiltin_8678(
    mut masm: *mut MaglevAssembler,
    mut args: __Cr_tuple_39ed7<transform_view<ConstructWithSpread_args_no_spread_Lambda>>,
) {
    apply_Lambda_016f(
        &mut PushArgumentsForBuiltin_8678_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
        &raw mut args,
    );
}

pub unsafe fn PushArgumentsForBuiltin<Descriptor: Copy, const N: i32>(
    mut masm: *mut MaglevAssembler,
    mut args: __Cr_tuple_39ed7<Handle<FeedbackVector>>,
) {
    apply_Lambda_ref_tuple_Handle_FeedbackVector_ref_1370::<Descriptor, N>(
        &mut PushArgumentsForBuiltin_Lambda::<Descriptor, Handle<FeedbackVector>> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
        &raw mut args,
    );
}

pub unsafe fn PushArgumentsForBuiltin_c05e(
    mut masm: *mut MaglevAssembler,
    mut args: __Cr_tuple_39ed7<ranges_transform_view_iota_view_i32_i32_Lambda_7d220>,
) {
    apply_Lambda_e73c(
        &mut PushArgumentsForBuiltin_Lambda::<
            Construct_WithFeedbackDescriptor,
            ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
        &raw mut args,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_Lambda<Descriptor, Args0> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type PushArgumentsForBuiltin_ae4c_Lambda =
    PushArgumentsForBuiltin_Lambda<Construct_WithFeedbackDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltin_f8fd_Lambda =
    PushArgumentsForBuiltin_Lambda<ForInNextDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltin_ede6_Lambda =
    PushArgumentsForBuiltin_Lambda<DefineKeyedOwnWithVectorDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltin_a8a4_Lambda =
    PushArgumentsForBuiltin_Lambda<ConstructWithSpread_WithFeedbackDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltin_41fe_Lambda =
    PushArgumentsForBuiltin_Lambda<CallWithSpreadDescriptor, transform_view<CallWithSpread_args_no_spread_Lambda>>;

pub type PushArgumentsForBuiltin_8678_Lambda = PushArgumentsForBuiltin_Lambda<
    ConstructWithSpread_WithFeedbackDescriptor,
    transform_view<ConstructWithSpread_args_no_spread_Lambda>,
>;

impl PushArgumentsForBuiltin_41fe_Lambda {
    #[inline]
    pub unsafe fn call_ec21(this: *const Self, stack_args: transform_view<CallWithSpread_args_no_spread_Lambda>) {
        if CallWithSpreadDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_7490(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_32ab(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_8678_Lambda {
    #[inline]
    pub unsafe fn call_b67d(this: *const Self, stack_args: transform_view<ConstructWithSpread_args_no_spread_Lambda>) {
        if ConstructWithSpread_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_4a04(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_9676(*(*this).masm, stack_args);
        }
    }
}

impl
    PushArgumentsForBuiltin_Lambda<
        Construct_WithFeedbackDescriptor,
        ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    >
{
    #[inline]
    pub unsafe fn call_9a46(this: *const Self, stack_args: ranges_transform_view_iota_view_i32_i32_Lambda_7d220) {
        if Construct_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_transform_view_iota_view_i32_i32_Lambda::<
                3,
                Construct,
                { maglev_kFixedInputCount_a3f83 },
            >(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse::<3, Construct, { maglev_kFixedInputCount_a3f83 }>(*(*this).masm, stack_args);
        }
    }
}

impl<Descriptor: Copy> PushArgumentsForBuiltin_Lambda<Descriptor, Handle<FeedbackVector>> {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, stack_args: Handle<FeedbackVector>) {
        if N == stack_argument_order::kDefault {
            MaglevAssembler::Push::<FeedbackVector>(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_Handle_FeedbackVector(*(*this).masm, stack_args);
        }
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_d4db3<
    const kBuiltin: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle<BytecodeArray>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_a753::new_3e82(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_de50(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_a3aa(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_Input_i32_9b4b_ref::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
            kBuiltin,
            Handle<NativeContext>,
            Input,
            Input,
            i32,
            Handle<BytecodeArray>,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_34a19<
    const kBuiltin: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Input,
    args_4: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_7eb5::new_3b2e(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_c030(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_Input_ref::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<kBuiltin, Handle<NativeContext>, Input, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_57cc7<
    const kBuiltin: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_3902::new_Handle_NativeContext_Input_0(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_2fcf(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_bcf35::<kBuiltin, Handle<NativeContext>, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d::<kBuiltin, Handle<NativeContext>, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_c6c8(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_68987<
    const kBuiltin: i32,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Handle<BytecodeArray>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_9581::new_256b(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_1512(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_fdc5(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_i32_Handle_BytecodeArray_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_73185::<
            kBuiltin,
            Handle<NativeContext>,
            Input,
            i32,
            Handle<BytecodeArray>,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_ce39(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_Ex<const kBuiltin: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut ExternalReference,
    args_4: *mut i32,
    args_5: *mut Handle<FunctionTemplateInfo>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_56a8::new_867f(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_0147(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_6947(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_f97c_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_73185::<
            kBuiltin,
            Handle<NativeContext>,
            *mut ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_241f(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_i32_ref<const kBuiltin: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut i32,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_3407::new_Input_Input_i32_i32_0(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_5ebb(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_tuple_Input_i32_i32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_i32_i32_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_73185::<kBuiltin, Input, Input, i32, i32> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_u32_ref<const kBuiltin: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut u32,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_Input_ref_u32_ref::new_Input_Input_u32_ref_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_bb58(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_u32_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<kBuiltin, Input, Input, *mut u32> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_37_Input_Input_Input(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_Input_ref_Input_ref::new_Input_Input_Input_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_48c5(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_Input_ref_Lambda(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_34_Input_Input_530a(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Input,
    args_6: *mut transform_view<CallWithSpread_args_no_spread_Lambda>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_a3c0::new_Input_Input_i32_14d1(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_3644(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_f4e7(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_3_16dc(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let vararg_stack_args = tuple_drop_0_dd60(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallWithSpreadDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin_41fe(masm, vararg_stack_args);
    } else {
        PushArgumentsForBuiltin_41fe(masm, vararg_stack_args);
    }
    tuple_for_each_with_index_tuple_Input_i32_Input_ref_Lambda(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_917_Input_Tagged_Smi(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Tagged_Smi,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_Tagged_Smi_ref::new_Input_Tagged_Smi_0(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_192b(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Input_Tagged_Smi_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_4fed(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_Input_r_5c77b<
    const kBuiltin: i32,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut i32,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_ba12::new_Input_Input_Input_i32_i32_0(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_2124(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_tuple_Input_Input_i32_i32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_Input_i32_i32_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<kBuiltin, Input, Input, Input, i32, i32> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_52_Input_Input_2ef2(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Input,
    args_7: *mut Tagged_TaggedIndex,
    args_8: *mut Handle<FeedbackVector>,
    args_9: *mut transform_view<ConstructWithSpread_args_no_spread_Lambda>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_Input_ref_333e::new_Input_Input_ea29(args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_36ee(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_b8db(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_5_5436(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_1_c8f0(&raw mut stack_args);
    let vararg_stack_args = tuple_drop_1_9b39(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if ConstructWithSpread_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin::<
            ConstructWithSpread_WithFeedbackDescriptor,
            { ConstructWithSpread_WithFeedbackDescriptor::kStackArgumentOrder },
        >(masm, fixed_stack_args);
        PushArgumentsForBuiltin_8678(masm, vararg_stack_args);
    } else {
        PushArgumentsForBuiltin_8678(masm, vararg_stack_args);
        PushArgumentsForBuiltin::<
            ConstructWithSpread_WithFeedbackDescriptor,
            { ConstructWithSpread_WithFeedbackDescriptor::kStackArgumentOrder },
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_38c5(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_60_Input_Input_db34(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut i32,
    args_7: *mut Handle<FeedbackVector>,
    args_8: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_Input_ref_a606::new_Input_Input_9cc8(args, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_c48e(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_8161(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_4_cad2(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_1_ed48(&raw mut stack_args);
    let vararg_stack_args = tuple_drop_1_77d1(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if Construct_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin::<
            Construct_WithFeedbackDescriptor,
            { Construct_WithFeedbackDescriptor::kStackArgumentOrder },
        >(masm, fixed_stack_args);
        PushArgumentsForBuiltin_c05e(masm, vararg_stack_args);
    } else {
        PushArgumentsForBuiltin_c05e(masm, vararg_stack_args);
        PushArgumentsForBuiltin::<
            Construct_WithFeedbackDescriptor,
            { Construct_WithFeedbackDescriptor::kStackArgumentOrder },
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_758d(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_135_Register_ref(mut masm: *mut MaglevAssembler, args: *mut Register) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = __Cr_tuple_39ed7::<*mut Register>::__Cr_new_T_596_c27a1(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop::<Register>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<Register>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_34fa9(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5::<135, *mut Register> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_Ha_2f71d<
    const kBuiltin: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Handle<FeedbackVector>,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle<HeapObject>,
    args_6: *mut Tagged_Smi,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_9834::new_d991(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_875a(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_798b(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_bbe0_ref::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
            kBuiltin,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            Tagged_TaggedIndex,
            Handle<HeapObject>,
            Tagged_Smi,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_b891(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_Ha_e054f<
    const kBuiltin: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Handle<FeedbackVector>,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle<ObjectBoilerplateDescription>,
    args_6: *mut Tagged_Smi,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_09b5::new_3a47(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_c8a5(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_4aef(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
            kBuiltin,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            Tagged_TaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            Tagged_Smi,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_6f04(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1069_df53(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Handle<FeedbackVector>,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle<String_>,
    args_6: *mut Tagged_Smi,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_f901::new_10f3(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_2308(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_1385(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_c00c(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1069_df53_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_4084(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_488_Input_Input_9682(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Input,
    args_7: *mut Tagged_TaggedIndex,
    args_8: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_Input_ref_12b2::new_Input_Input_195b(args, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_4e58(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_b22c(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_5_e7fd(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head::<Handle<FeedbackVector>>(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin::<DefineKeyedOwnWithVectorDescriptor, { kStackArgumentOrder }>(masm, fixed_stack_args);
    } else {
        PushArgumentsForBuiltin::<DefineKeyedOwnWithVectorDescriptor, { kStackArgumentOrder }>(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_8288(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_Handle_<const kBuiltin: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Handle<Name>,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_907e::new_Input_Input_67a3(args, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_67c3(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_5e09(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_f56c_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<kBuiltin, Input, Handle<Name>, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Tagged_Smi,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_a7cc::new_Input_Input_Input_Tagged_Smi_0(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_07bb(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_fdc1(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_1ad9(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1421_8557(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
    args_4: *mut i32,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Register_ref_a90c::new_Register_ref_Register_ref_i32_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_a8d1(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_0d2d(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_a677(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1421_8557_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_64_Input_bb0c(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle<SharedFunctionInfo>,
    args_4: *mut Handle<FeedbackCell>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_2a0c::new_Input_c6c4(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_621c(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_1b5d(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_54e6(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_64_Input_bb0c_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_Handle_ScopeInfo_ref<const kBuiltin: i32, T: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle<ScopeInfo>,
    args_4: *mut u32,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_c22c::new_Input_Handle_ScopeInfo_u32_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_3770(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Handle_ScopeInfo_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Handle_ScopeInfo_u32_ref::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<kBuiltin, Input, Handle<ScopeInfo>, u32> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1129_Input_i32_ed54(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut i32,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Input,
    args_7: *mut Input,
    args_8: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_Input_ref_7f6f::new_Input_i32_Input_dcb2(args, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_8d05(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_5d35(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_5_4ef2(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head::<Handle<FeedbackVector>>(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin::<ForInNextDescriptor, { kStackArgumentOrder }>(masm, fixed_stack_args);
    } else {
        PushArgumentsForBuiltin::<ForInNextDescriptor, { kStackArgumentOrder }>(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_fd02(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_734_Input_Input_5af2(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_6539::new_Input_Input_18b9(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_4889(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_ef99(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_9fb2(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1131_Input_Input_21bf(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_2fd3::new_Input_Input_4dc6(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_981e(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_6236(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_5f95(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1128_2bf5(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Handle<SharedFunctionInfo>,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_51a2::new_88ca(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_22f9(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_aa53(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_16fd(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1128_2bf5_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_5b29(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Register_ref_Register_ref_6<const kBuiltin: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_Register_ref_Register_ref::__Cr_new__And_0_Register_ref_Register_ref_596_7d69f(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_203f(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Register_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Register_Register_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d::<kBuiltin, *mut Register, *mut Register> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_731_Input_Input_a353(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *const Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_3b20::new_Input_Input_360d(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_7425(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_5b50(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_0989(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin<const kBuiltin: i32, T: Copy>(mut masm: *mut MaglevAssembler, args: *mut Input) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = __Cr_tuple_39ed7::<*mut Input>::__Cr_new_T_617_7c417(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop::<Input>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_da8bb::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5::<kBuiltin, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_463_Input_Input_881b(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_182f::new_Input_Input_2203(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_12c6(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_232b(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_5236(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_Input_r_0a9ab<
    const kBuiltin: i32,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_439f::new_Input_Input_dc28(args, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_cbc6(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_f1c9(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Input_Input_3c3b_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<kBuiltin, Input, Input, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_Handle_Name_ref<const kBuiltin: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle<Name>,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_cb8b::new_Input_d9da(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_76ad(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_806d(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Handle_Name_a4c2_ref::<kBuiltin>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_73185::<
            kBuiltin,
            Input,
            Handle<Name>,
            Tagged_TaggedIndex,
            Handle<FeedbackVector>,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_437_Input_800b(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Register,
    args_4: *mut Handle<Name>,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_57b9::new_Input_8dae(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_0288(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_11ef(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_2417(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_437_Input_800b_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_437_Input_Input_f979(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Handle<Name>,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_fc71::new_Input_Input_5b95(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_7a8a(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_0ce0(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_8e88(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_461_Input_b4fe(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Register,
    args_4: *mut Register,
    args_5: *mut Handle<Name>,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_b43e::new_Input_f5ad(args, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_a7a4(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_04ae(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_ff7b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_461_Input_b4fe_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_461_Input_Input_d9ce(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Handle<Name>,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_a288::new_Input_Input_b532(args, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_ce3b(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5_5894(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_7beb(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_134_XMMRegister_ref(mut masm: *mut MaglevAssembler, args: *mut XMMRegister) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = __Cr_tuple_39ed7::<*mut XMMRegister>::__Cr_new_T_596_c27a1(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop::<XMMRegister>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<XMMRegister>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_XMMRegister_ref_Lambda(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5::<134, *mut XMMRegister> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Register_ref_i32_ref_Regist<const kBuiltin: i32, T: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut i32,
    args_4: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Register_ref_ba4c::new_Register_i32_Register_ref_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_91d6(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_e841(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_Register_i32_Register_ref::<kBuiltin, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<kBuiltin, Register, i32, *mut Register> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_470_Input_80a2(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle<Name>,
    args_4: *mut Input,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle<FeedbackVector>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_684a::new_Input_0e26(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_67dd(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_6b71(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_e92a(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_470_Input_80a2_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_74_Input_842f(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle<InternalizedString>,
    args_4: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_f246::new_Input_95cf(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_8445(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_6425(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_7396(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_74_Input_842f_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_74_Input_Input_Register(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_Input_ref_Register_ref::new_Input_Input_Register_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_330a(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_tuple_Input_Input_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_eefe(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1460_8a90(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_1af2::new_e695(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_4d7e(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4_5008(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_aa12(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1460_8a90_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_dfb6(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1423_Input_Input_Input(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_Input_ref_Input_ref::new_Input_Input_Input_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_476f(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_tuple_Input_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_2b94(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_82_Register_ref_98fb(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
    args_4: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_Register_ref_551a::__Cr_new__And_0_Register_ref_Register_ref_Register_ref_596_928e1(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_87fd(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_d109(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_34b0(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_668<const kBuiltin: i32, T: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref_Input_ref::new_Input_Input_0(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_tuple_Input_ref_Input_ref_ref(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_bcf35::<kBuiltin, Input, T>(
        &raw mut register_args,
        &mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d::<kBuiltin, Input, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_140_dd20(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_9cab::new_1e2c(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_40f4(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<Register>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_c16ac(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_140_dd20_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_2310(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1080_e5da(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_9cab::new_1e2c(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_40f4(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<Register>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_e0d80(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1080_e5da_Lambda { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_2310(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle::<HeapObject>::new_T_172::<NativeContext>(*context),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<const kBuiltin: i32, Args1, Args2, Args3> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args1, Args2, Args3)>,
}

pub type MoveArgumentsForBuiltin_461_Input_b4fe_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<461, *mut Register, *mut Register, Handle<Name>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_abe35<const kBuiltin: i32, Args0, Args1, Args2, Args3, Args4> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3, Args4)>,
}

pub type MoveArgumentsForBuiltin_437_Input_800b_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    437,
    Input,
    *mut Register,
    Handle<Name>,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<484, Input, Input, Input>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_fe403<const kBuiltin: i32, Args0, Args1, Args2> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1423, Input, Input, Input>;

pub type MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<473, Input, Handle<Name>, Input>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<const kBuiltin: i32, Args0> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<Args0>,
}

pub type MoveArgumentsForBuiltin_1039_3778_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1039, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_1037_55b4_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1037, Handle<NativeContext>, Input, Input>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_73185<const kBuiltin: i32, Args0, Args1, Args2, Args3> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3)>,
}

pub type MoveArgumentsForBuiltin_700_329d_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<700, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    463,
    Input,
    Input,
    Input,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_623_4090_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    623,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_64_Input_bb0c_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<64, Input, Handle<SharedFunctionInfo>, Handle<FeedbackCell>>;

pub type MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<82, *mut Register, *mut Register, *mut Register>;

pub type MoveArgumentsForBuiltin_678_572a_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    678,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

pub type MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1066, Input, Handle<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltin_625_b72e_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    625,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<const kBuiltin: i32, Args0, Args1> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type MoveArgumentsForBuiltin_140_dd20_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<140, Handle<NativeContext>, *mut Register>;

pub type MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    437,
    Input,
    Input,
    Handle<Name>,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_1035_f733_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1035, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<137, *mut Register, *mut Register>;

pub type MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<461, Input, Input, Handle<Name>>;

pub type MoveArgumentsForBuiltin_1421_8557_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1421, *mut Register, *mut Register, i32>;

pub type MoveArgumentsForBuiltin_624_5975_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    624,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1067, Input, Handle<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltin_501_Input_e1c2_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_73185<
    501,
    Input,
    Handle<Name>,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_1045_45fe_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1045, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_1051_Input_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1051, Input, Input>;

pub type MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<39, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltin_1128_2bf5_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    1128,
    Handle<NativeContext>,
    Handle<SharedFunctionInfo>,
    Input,
    i32,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<74, Input, Input, Register>;

pub type MoveArgumentsForBuiltin_630_f633_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    630,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_121_e687_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_73185<
    121,
    Handle<NativeContext>,
    *mut ExternalReference,
    i32,
    Handle<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltin_1089_Input_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1089, Input, Input>;

pub type MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<21, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltin_622_0eee_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    622,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<191, Input, Input, Input, Tagged_Smi>;

pub type MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<20, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltin_1043_7f1d_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1043, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_699_24be_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<699, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1412, Register, i32, *mut Register>;

pub type MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<136, *mut Register, *mut Register>;

pub type MoveArgumentsForBuiltin_1048_6103_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1048, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_1072_c097_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    1072,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type MoveArgumentsForBuiltin_1029_39c0_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1029, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_676_e778_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    676,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<731, Input, Input, Input, i32, *const Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltin_1033_9e13_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1033, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_680_cf45_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    680,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_MoveArgumentsForBuiltin_Lambda_739_1c37f<const kBuiltin: i32, Args1, Args3, Args5, Args6> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args1, Args3, Args5, Args6)>,
}

pub type MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1c37f<1129, i32, Input, Input, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<17, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1414, Register, i32, *mut Register>;

pub type MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1050, Handle<NativeContext>, Input>;

pub type MoveArgumentsForBuiltin_1070_ff3f_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    1070,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type MoveArgumentsForBuiltin_621_f912_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    621,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1c37f<488, Input, Input, Tagged_TaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltin_906_d3a8_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<906, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_1c37f<
    60,
    Input,
    i32,
    Handle<FeedbackVector>,
    ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
>;

pub type MoveArgumentsForBuiltin_1088_Input_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1088, Input, Input>;

pub type MoveArgumentsForBuiltin_502_Input_9d6e_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_73185<
    502,
    Input,
    Handle<Name>,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_698_3add_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<698, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    34,
    Input,
    Input,
    i32,
    Input,
    transform_view<CallWithSpread_args_no_spread_Lambda>,
>;

pub type MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<734, Input, Input, Tagged_TaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltin_120_000a_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_73185<
    120,
    Handle<NativeContext>,
    *mut ExternalReference,
    i32,
    Handle<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<478, Input, Handle<Name>, Input>;

pub type MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<491, Input, Input, Input>;

pub type MoveArgumentsForBuiltin_1069_df53_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    1069,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<String_>,
    Tagged_Smi,
>;

pub type MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<37, Input, Input, Input>;

pub type MoveArgumentsForBuiltin_470_Input_80a2_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    470,
    Input,
    Handle<Name>,
    Input,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_679_d491_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    679,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_1080_e5da_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1080, Handle<NativeContext>, *mut Register>;

pub type MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<58, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<22, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltin_1041_4391_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1041, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    1131,
    Input,
    Input,
    Tagged_TaggedIndex,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltin_1031_abb6_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1031, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_675_1fe8_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    675,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_701_6d2f_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<701, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltin_256_393c_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    256,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<15, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<917, Input, Tagged_Smi>;

pub type MoveArgumentsForBuiltin_1027_b743_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1027, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_1025_daf0_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1025, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_628_790b_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    628,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<54, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltin_1046_eb5e_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1046, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltin_631_9e3a_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    631,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<16, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1089, Handle<NativeContext>, Input>;

pub type MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<1413, Register, i32, *mut Register>;

pub type MoveArgumentsForBuiltin_1052_Input_Input_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<1052, Input, Input>;

pub type MoveArgumentsForBuiltin_677_33ac_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    677,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_620_6773_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    620,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_629_4024_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    629,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_255_f7de_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    255,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type MoveArgumentsForBuiltin_1460_8a90_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<1460, Handle<NativeContext>, Input, Input, Input, Input>;

pub type MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<40, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltin_627_5216_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    627,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_74_Input_842f_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<74, Input, Handle<InternalizedString>, *mut Register>;

pub type MoveArgumentsForBuiltin_626_9142_Lambda = detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
    626,
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda =
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<481, Input, Handle<Name>, Input>;

impl<const kBuiltin: i32>
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        kBuiltin,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >
{
    #[inline]
    pub unsafe fn detail_call_i32_ref_integral_constant_usize_1_const_739_a5f85(
        this: *const Self,
        arg: i32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallApiCallbackOptimizedDescriptor>::internal_GetRegisterParameter_i32_cc6c9(index.to_usize::<1>() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_ExternalReference_ref(
        this: *const Self,
        arg: ExternalReference,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallApiCallbackOptimizedDescriptor>::internal_GetRegisterParameter_i32_cc6c9(index.to_usize::<0>() as i32);
        MaglevAssembler::Move_Register_ExternalReference(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Handle_FunctionTemplateInfo_ref(
        this: *const Self,
        arg: Handle<FunctionTemplateInfo>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallApiCallbackOptimizedDescriptor>::internal_GetRegisterParameter_i32_cc6c9(index.to_usize::<2>() as i32);
        MaglevAssembler::Move_Handle_HeapObject(
            *(*this).masm,
            target,
            Handle::<HeapObject>::new_T_172::<FunctionTemplateInfo>(arg),
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<kBuiltin, Args0, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn detail_call_T_T_const_739_0e3d1<T: Copy, U: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<U>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_58fef<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32>
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        kBuiltin,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >
{
    #[inline]
    pub unsafe fn call_Handle_HeapObject_ref<T: Copy>(
        this: *const Self,
        arg: Handle<HeapObject>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<2>() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, T: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        kBuiltin,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<T>,
        Tagged_Smi,
    >
{
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref<U: Copy>(this: *const Self, arg: Tagged_Smi, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<U>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<3>() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args1: Copy, Args3: Copy, Args4: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<kBuiltin, Args0, Args1, Tagged_TaggedIndex, Args3, Args4>
{
    #[inline]
    pub unsafe fn call_Tagged_TaggedIndex_ref_T_const_739<T: Copy, const N: usize>(
        this: *const Self,
        arg: Tagged_TaggedIndex,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args1: Copy, Args4: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<kBuiltin, Args0, Args1, Input, i32, Args4>
{
    #[inline]
    pub unsafe fn call_i32_ref_integral_constant_usize_2_const_739<T: Copy>(
        this: *const Self,
        arg: i32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<2>() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_140_dd20_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_1a85(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<TypeConversionDescriptor>::internal_GetRegisterParameter_i32_f2485(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_1080_e5da_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_384a(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ToNumericDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args1: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<kBuiltin, Args0, Args1>
{
    #[inline]
    pub unsafe fn call_Input_ref<T: Copy>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<0>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32>
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<kBuiltin, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>
{
    #[inline]
    pub unsafe fn detail_call_i32_ref_integral_constant_usize_1_const_739_cc049(
        this: *const Self,
        arg: i32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<UnaryOp_WithEmbeddedFeedbackDescriptor>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<1>() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args2: Copy, T: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<kBuiltin, Args0, Input, Args2, Handle<T>>
{
    #[inline]
    pub unsafe fn call_integral_constant_usize_2<U: Copy>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<U>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<2>() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args2: Copy, Args3: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<kBuiltin, Args0, Input, Args2, Args3>
{
    #[inline]
    pub unsafe fn call_Input_ref_T_const_739<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args0: Copy, Args1: Copy, Args2: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<kBuiltin, Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_7a713<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_i32_ref<T: Copy, const N: usize>(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Register_ref<T: Copy, const N: usize>(
        this: *const Self,
        arg: Register,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<135, *mut Register> {
    #[inline]
    pub unsafe fn call_Register_ref_546b(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CopyFastSmiOrObjectElementsDescriptor>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<0>() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32> detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<kBuiltin, *mut Register, *mut Register> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<GrowArrayElementsDescriptor>::internal_GetRegisterParameter_i32_b1760(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<134, *mut XMMRegister> {
    #[inline]
    pub unsafe fn call_XMMRegister_ref_7ce5(this: *const Self, arg: XMMRegister, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<NewHeapNumberDescriptor>::GetDoubleRegisterParameter(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::Move_XMMRegister_XMMRegister(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32> detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<kBuiltin, Input> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<0>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_023f(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_82f67<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, T: Copy, Args2: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403<kBuiltin, Input, Handle<T>, Args2>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<U>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<V>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<U>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32>
    detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        kBuiltin,
        Input,
        Handle<Name>,
        Tagged_TaggedIndex,
        Handle<FeedbackVector>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(this: *const Self, arg: Handle<T>, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<LoadGlobalWithVectorDescriptor>::internal_GetRegisterParameter_i32_d425b(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Tagged_TaggedIndex_ref(
        this: *const Self,
        arg: Tagged_TaggedIndex,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<LoadGlobalWithVectorDescriptor>::internal_GetRegisterParameter_i32_d425b(
                index.to_usize::<1>() as i32,
            );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_470_Input_80a2_Lambda {
    #[inline]
    pub unsafe fn detail_call_T_T_const_739_55817<T: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<StoreGlobalWithVectorDescriptor>::internal_GetRegisterParameter_i32_da146(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_9cfc(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<StoreGlobalWithVectorDescriptor>::internal_GetRegisterParameter_i32_da146(
                index.to_usize::<2>() as i32,
            );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Input_ref_96fe(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<StoreGlobalWithVectorDescriptor>::internal_GetRegisterParameter_i32_da146(
            index.to_usize::<1>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32> detail_MoveArgumentsForBuiltin_Lambda_739_fe403<kBuiltin, Input, Handle<ScopeInfo>, u32> {
    #[inline]
    pub unsafe fn detail_call_u32_ref_integral_constant_usize_1_const_739_c5e4f<T: Copy>(
        this: *const Self,
        arg: u32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<T>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<1>() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<Args1: Copy>
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        437,
        Input,
        Args1,
        Handle<Name>,
        Tagged_TaggedIndex,
        Handle<FeedbackVector>,
    >
{
    #[inline]
    pub unsafe fn detail_call_T_T_const_739_57ef7<T: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<LoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_9a3b1(
            index.to_usize::<N>() as i32,
        );
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Tagged_TaggedIndex_ref_integral_constant_usize_(
        this: *const Self,
        arg: Tagged_TaggedIndex,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<LoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_9a3b1(
            index.to_usize::<2>() as i32,
        );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_437_Input_800b_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_36bc(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<LoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_9a3b1(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<Args1: Copy> detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<461, Args1, Args1, Handle<Name>> {
    #[inline]
    pub unsafe fn detail_call_T_T_const_739_16f11<T: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverAndVectorDescriptor>::internal_GetRegisterParameter_i32_1116e(index.to_usize::<N>() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Tagged_TaggedIndex_ref_integral_constant_usize__756a9(
        this: *const Self,
        arg: Tagged_TaggedIndex,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverAndVectorDescriptor>::internal_GetRegisterParameter_i32_1116e(index.to_usize::<3>() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_461_Input_b4fe_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref<const N: usize>(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverAndVectorDescriptor>::internal_GetRegisterParameter_i32_1116e(index.to_usize::<N>() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_54b7(this: *const Self, arg: Tagged_Smi, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<CheckMaglevTypeDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                index.to_usize::<1>() as i32,
            );
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32> detail_MoveArgumentsForBuiltin_Lambda_739_73185<kBuiltin, Input, Input, i32, i32> {
    #[inline]
    pub unsafe fn call_i32_ref_T_const_739<const N: usize>(
        this: *const Self,
        arg: i32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<CallForwardVarargsDescriptor>::internal_GetRegisterParameter_i32_f35ee(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Input_ref_integral_constant_usize_0_const_739(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallForwardVarargsDescriptor>::internal_GetRegisterParameter_i32_f35ee(
            index.to_usize::<0>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_ebbf(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallWithSpreadDescriptor>::internal_GetRegisterParameter_i32_8c167(
            index.to_usize::<1>() as i32,
        );
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_e0b55<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallWithSpreadDescriptor>::internal_GetRegisterParameter_i32_8c167(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32> detail_MoveArgumentsForBuiltin_Lambda_739_fe403<kBuiltin, Input, Input, *mut u32> {
    #[inline]
    pub unsafe fn detail_call_u32_ref_integral_constant_usize_1_const_739_17437(
        this: *const Self,
        arg: u32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::internal_GetRegisterParameter_i32_7db55(
            index.to_usize::<1>() as i32,
        );
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_Input_ref_integral_constant_usize_0_const_739(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::internal_GetRegisterParameter_i32_7db55(
            index.to_usize::<0>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_6fe1(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<LoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_9a3b1(
            index.to_usize::<0>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32, Args2: Copy> detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<kBuiltin, Input, Args2, Input> {
    #[inline]
    pub unsafe fn detail_call_T_T_const_739_825c9<T: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<StoreWithVectorDescriptor>::internal_GetRegisterParameter_i32_5dcdc(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle::<HeapObject>::new_T_172::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Tagged_TaggedIndex_ref_integral_constant_usize__cb697(
        this: *const Self,
        arg: Tagged_TaggedIndex,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<StoreWithVectorDescriptor>::internal_GetRegisterParameter_i32_5dcdc(
                index.to_usize::<3>() as i32,
            );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_bc695<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<StoreWithVectorDescriptor>::internal_GetRegisterParameter_i32_5dcdc(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda {
    #[inline]
    pub unsafe fn call_5dda(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ForInPrepareDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
            index.to_usize::<1>() as i32,
        );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda {
    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_f0223<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallWithArrayLikeDescriptor>::internal_GetRegisterParameter_i32_7df06(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const kBuiltin: i32> detail_MoveArgumentsForBuiltin_Lambda_739_abe35<kBuiltin, Input, Input, Input, i32, i32> {
    #[inline]
    pub unsafe fn call_i32_ref_T_const_739<const N: usize>(
        this: *const Self,
        arg: i32,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<ConstructForwardVarargsDescriptor>::internal_GetRegisterParameter_i32_0ec40(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_00d59<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<ConstructForwardVarargsDescriptor>::internal_GetRegisterParameter_i32_0ec40(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<Construct_WithFeedbackDescriptor>::internal_GetRegisterParameter_i32_59269(
                index.to_usize::<N>() as i32,
            );
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_9f4a5<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<Construct_WithFeedbackDescriptor>::internal_GetRegisterParameter_i32_59269(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_4084(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_WithFeedbackDescriptor>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<2>() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_aee5(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_WithFeedbackDescriptor>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<4>() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<ConstructWithSpread_WithFeedbackDescriptor>::internal_GetRegisterParameter_i32_ac0f9(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda {
    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_20895<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<LoadWithReceiverAndVectorDescriptor>::internal_GetRegisterParameter_i32_1116e(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_fe5b(this: *const Self, arg: Tagged_Smi, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<DeletePropertyDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
            index.to_usize::<2>() as i32,
        );
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda {
    #[inline]
    pub unsafe fn call_2b39(this: *const Self, arg: Handle<FeedbackVector>, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<KeyedLoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_d2288(
                index.to_usize::<3>() as i32,
            );
        MaglevAssembler::Move_Handle_HeapObject(
            *(*this).masm,
            target,
            Handle::<HeapObject>::new_T_172::<FeedbackVector>(arg),
        );
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_32c9(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<KeyedLoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_d2288(
                index.to_usize::<2>() as i32,
            );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_33721<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<KeyedLoadWithVectorDescriptor>::internal_GetRegisterParameter_i32_d2288(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda {
    #[inline]
    pub unsafe fn call_329d(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<DefineKeyedOwnWithVectorDescriptor>::internal_GetRegisterParameter_i32_99c8d(index.to_usize::<4>() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn detail_call_Input_ref_T_const_739_2cb27<const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<DefineKeyedOwnWithVectorDescriptor>::internal_GetRegisterParameter_i32_99c8d(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn CallJSBuiltin(this: *mut Self, builtin: Builtin, parameter_count: u16) {
        // Non-JS builtins must be called via CallBuiltin().
        // This SBXCHECK is a defense-in-depth measure to ensure that we always
        // generate valid calls here (with matching signatures).
        rt::check!(
            Builtins::IsCompatibleJSBuiltin(builtin, parameter_count),
            V8_Fatal,
            c"Builtins::IsCompatibleJSBuiltin(builtin, parameter_count)"
        );
        Self::CallBuiltinImpl(this, builtin);
    }

    #[inline]
    pub unsafe fn CallBuiltin(this: *mut Self, builtin: Builtin) {
        // JS builtins must be called via CallJSBuiltin().
        Self::CallBuiltinImpl(this, builtin);
    }

    #[inline]
    pub unsafe fn CallBuiltinImpl(this: *mut Self, builtin: Builtin) {
        // Special case allowing calls to DoubleToI, which takes care to preserve all
        // registers and therefore doesn't require special spill handling.
        // Checking that the allow_allocate effect is correct.
        // TODO(dmercadier): also check this on Bazel (currently disabled by the
        // "ifndef GOOGLE3" check), which requires linking the dynamically generated
        // builtins-effects.cc in the final v8 binary.

        // Temporaries have to be reset before calling CallBuiltin, in case it uses
        // temporaries that alias register parameters.
        rt::local!(reset_temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(reset_temps, this);
        let _reset_temps = rt::guard(reset_temps);
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ResetToDefault(
            reset_temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        MacroAssembler::CallBuiltin(this as *mut MacroAssembler, builtin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Handle_NativeContext_ref_Input_ref_Input_ref_i3<const kBuiltin: i32, T: Copy>(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle<BytecodeArray>,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_d4db3::<kBuiltin, T>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Handle_NativeContext_ref_Input_ref_Input_ref_85<const kBuiltin: i32, T: Copy>(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_34a19::<kBuiltin, T>(
            this, args, args_2, args_3,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Handle_NativeContext_ref_Input_ref_857<const kBuiltin: i32, T: Copy>(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Input,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_57cc7::<kBuiltin, T>(
            this, args, args_2,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Handle_NativeContext_ref_Input_ref_i32_ref_Hand<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut Handle<BytecodeArray>,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_In_68987::<kBuiltin>(
            this, args, args_2, args_3, args_4,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Handle_NativeContext_ref_ExternalReference_ref_<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut ExternalReference,
        args_3: *mut i32,
        args_4: *mut Handle<FunctionTemplateInfo>,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_Ex::<kBuiltin>(
            this, args, args_2, args_3, args_4,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Input_ref_i32_ref_i32_ref_857<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut i32,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_i32_ref::<kBuiltin>(
            this, args, args_2, args_3, args_4,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Input_ref_u32_ref_857<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_u32_ref::<kBuiltin>(this, args, args_2, args_3);
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Input_ref_Input_ref_i32_ref_i32_ref_8<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut i32,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_Input_r_5c77b::<kBuiltin>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn maglev_CallBuiltin_Handle_NativeContext_ref_Handle_FeedbackVector__c4497<
        const kBuiltin: i32,
        T: Copy,
    >(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Handle<FeedbackVector>,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle<HeapObject>,
        args_5: *mut Tagged_Smi,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_Ha_2f71d::<kBuiltin, T>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn maglev_CallBuiltin_Handle_NativeContext_ref_Handle_FeedbackVector__df8d7<
        const kBuiltin: i32,
        T: Copy,
    >(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Handle<FeedbackVector>,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle<ObjectBoilerplateDescription>,
        args_5: *mut Tagged_Smi,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Handle_NativeContext_ref_Ha_e054f::<kBuiltin, T>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Input_ref_Handle_Name_ref_Input_ref_T<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Handle<Name>,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_Handle_::<kBuiltin>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Handle_ScopeInfo_ref_u32_ref_857<const kBuiltin: i32, T: Copy>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle<ScopeInfo>,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_Handle_ScopeInfo_ref::<kBuiltin, T>(this, args, args_2, args_3);
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Register_ref_Register_ref_857<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut Register,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Register_ref_Register_ref_6::<kBuiltin>(this, args, args_2);
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_857<const kBuiltin: i32, T: Copy>(this: *mut Self, args: *mut Input) {
        MoveArgumentsForBuiltin::<kBuiltin, T>(this, args);
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Input_ref_Input_ref_Input_ref_Tagged_<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle<FeedbackVector>,
    ) {
        detail_MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_Input_r_0a9ab::<kBuiltin>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Handle_Name_ref_Tagged_TaggedIndex_re<const kBuiltin: i32>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle<Name>,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_Handle_Name_ref::<kBuiltin>(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Register_ref_i32_ref_Register_ref_857<const kBuiltin: i32, T: Copy>(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut i32,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Register_ref_i32_ref_Regist::<kBuiltin, T>(
            this, args, args_2, args_3,
        );
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_Input_ref_Input_ref_857<const kBuiltin: i32, T: Copy>(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
    ) {
        MoveArgumentsForBuiltin_MaglevAssembler_ptr_Input_ref_Input_ref_668::<kBuiltin, T>(this, args, args_2);
        Self::CallBuiltin(this, kBuiltin);
    }

    #[inline]
    pub unsafe fn LoadBitField<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        result: Register,
        operand: Operand,
    ) {
        Self::LoadUnsignedField(this, result, operand, N);
        MacroAssembler::DecodeField::<M, K>(this as *mut MacroAssembler, result);
    }

    #[inline]
    pub unsafe fn GetDeoptLabel<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(node as *mut NodeBase);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn CallBuiltin_37_Input_Input_Input(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_37_Input_Input_Input(this, args, args_2, args_3);
        Self::CallBuiltin(this, 37);
    }

    #[inline]
    pub unsafe fn CallBuiltin_34_Input_Input_c011(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut Input,
        args_5: *mut transform_view<CallWithSpread_args_no_spread_Lambda>,
    ) {
        MoveArgumentsForBuiltin_34_Input_Input_530a(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 34);
    }

    #[inline]
    pub unsafe fn CallBuiltin_917_Input_Tagged_Smi(this: *mut Self, args: *mut Input, args_2: *mut Tagged_Smi) {
        MoveArgumentsForBuiltin_917_Input_Tagged_Smi(this, args, args_2);
        Self::CallBuiltin(this, 917);
    }

    #[inline]
    pub unsafe fn CallBuiltin_52_Input_Input_7c02(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Input,
        args_6: *mut Tagged_TaggedIndex,
        args_7: *mut Handle<FeedbackVector>,
        args_8: *mut transform_view<ConstructWithSpread_args_no_spread_Lambda>,
    ) {
        MoveArgumentsForBuiltin_52_Input_Input_2ef2(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::CallBuiltin(this, 52);
    }

    #[inline]
    pub unsafe fn CallBuiltin_60_Input_Input_47f7(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut i32,
        args_6: *mut Handle<FeedbackVector>,
        args_7: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    ) {
        MoveArgumentsForBuiltin_60_Input_Input_db34(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::CallBuiltin(this, 60);
    }

    #[inline]
    pub unsafe fn CallBuiltin_135_Register_ref(this: *mut Self, args: *mut Register) {
        MoveArgumentsForBuiltin_135_Register_ref(this, args);
        Self::CallBuiltin(this, 135);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1069_42ab(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Handle<FeedbackVector>,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle<String_>,
        args_5: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1069_df53(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1069);
    }

    #[inline]
    pub unsafe fn CallBuiltin_488_Input_Input_0ce9(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Input,
        args_6: *mut Tagged_TaggedIndex,
        args_7: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_488_Input_Input_9682(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::CallBuiltin(this, 488);
    }

    #[inline]
    pub unsafe fn CallBuiltin_191_Input_Input_Input_Tagged_Smi(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 191);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1421_dc4b(this: *mut Self, args: *mut Register, args_2: *mut Register, args_3: *mut i32) {
        MoveArgumentsForBuiltin_1421_8557(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1421);
    }

    #[inline]
    pub unsafe fn CallBuiltin_64_Input_d10d(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle<SharedFunctionInfo>,
        args_3: *mut Handle<FeedbackCell>,
    ) {
        MoveArgumentsForBuiltin_64_Input_bb0c(this, args, args_2, args_3);
        Self::CallBuiltin(this, 64);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1129_Input_i32_7223(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut i32,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Input,
        args_6: *mut Input,
        args_7: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_1129_Input_i32_ed54(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::CallBuiltin(this, 1129);
    }

    #[inline]
    pub unsafe fn CallBuiltin_734_Input_Input_8ac8(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_734_Input_Input_5af2(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 734);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1131_Input_Input_0d72(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_1131_Input_Input_21bf(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1131);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1128_a9b3(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Handle<SharedFunctionInfo>,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_1128_2bf5(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1128);
    }

    #[inline]
    pub unsafe fn CallBuiltin_731_Input_Input_b529(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *const Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_731_Input_Input_a353(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 731);
    }

    #[inline]
    pub unsafe fn CallBuiltin_463_Input_Input_dda6(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_463_Input_Input_881b(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 463);
    }

    #[inline]
    pub unsafe fn CallBuiltin_437_Input_5ced(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Register,
        args_3: *mut Handle<Name>,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_437_Input_800b(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 437);
    }

    #[inline]
    pub unsafe fn CallBuiltin_437_Input_Input_e219(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Handle<Name>,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_437_Input_Input_f979(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 437);
    }

    #[inline]
    pub unsafe fn CallBuiltin_461_Input_65bc(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Register,
        args_3: *mut Register,
        args_4: *mut Handle<Name>,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_461_Input_b4fe(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 461);
    }

    #[inline]
    pub unsafe fn CallBuiltin_461_Input_Input_1b66(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Handle<Name>,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_461_Input_Input_d9ce(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 461);
    }

    #[inline]
    pub unsafe fn CallBuiltin_134_XMMRegister_ref(this: *mut Self, args: *mut XMMRegister) {
        MoveArgumentsForBuiltin_134_XMMRegister_ref(this, args);
        Self::CallBuiltin(this, 134);
    }

    #[inline]
    pub unsafe fn CallBuiltin_470_Input_9d55(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle<Name>,
        args_3: *mut Input,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle<FeedbackVector>,
    ) {
        MoveArgumentsForBuiltin_470_Input_80a2(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 470);
    }

    #[inline]
    pub unsafe fn CallBuiltin_74_Input_14f8(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle<InternalizedString>,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_74_Input_842f(this, args, args_2, args_3);
        Self::CallBuiltin(this, 74);
    }

    #[inline]
    pub unsafe fn CallBuiltin_74_Input_Input_Register(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_74_Input_Input_Register(this, args, args_2, args_3);
        Self::CallBuiltin(this, 74);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1460_1c3d(
        this: *mut Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1460_8a90(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1460);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1423_Input_Input_Input(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1423_Input_Input_Input(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1423);
    }

    #[inline]
    pub unsafe fn CallBuiltin_82_Register_ref_28af(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut Register,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_82_Register_ref_98fb(this, args, args_2, args_3);
        Self::CallBuiltin(this, 82);
    }

    #[inline]
    pub unsafe fn CallBuiltin_140_c0bf(this: *mut Self, args: *mut Handle<NativeContext>, args_2: *mut Register) {
        MoveArgumentsForBuiltin_140_dd20(this, args, args_2);
        Self::CallBuiltin(this, 140);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1080_fc8a(this: *mut Self, args: *mut Handle<NativeContext>, args_2: *mut Register) {
        MoveArgumentsForBuiltin_1080_e5da(this, args, args_2);
        Self::CallBuiltin(this, 1080);
    }

    #[inline]
    pub unsafe fn CallRuntime(this: *mut Self, fid: Runtime_FunctionId) {
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        rt::local!(reset_temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(reset_temps, this);
        let _reset_temps = rt::guard(reset_temps);
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ResetToDefault(
            reset_temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        MacroAssembler::CallRuntime(this as *mut MacroAssembler, fid);
    }

    #[inline]
    pub unsafe fn CallRuntime_i32(this: *mut Self, fid: Runtime_FunctionId, num_args: i32) {
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        rt::local!(reset_temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(reset_temps, this);
        let _reset_temps = rt::guard(reset_temps);
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ResetToDefault(
            reset_temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        MacroAssembler::CallRuntime_i32(this as *mut MacroAssembler, fid, num_args);
    }

    #[inline]
    pub unsafe fn SetMapAsRoot(this: *mut Self, object: Register, map: RootIndex) {
        MacroAssembler::StoreTaggedRoot(
            this as *mut MacroAssembler,
            FieldMemOperand(object, offset_of!(HeapObject, map_) as i32),
            map,
        );
    }

    #[inline]
    pub unsafe fn SmiTagInt32AndJumpIfFail_Register(
        this: *mut Self,
        dst: Register,
        src: Register,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        let cond = Self::TrySmiTagInt32(this, dst, src);
        Self::JumpIf(this, NegateCondition(cond), fail, distance);
    }

    #[inline]
    pub unsafe fn SmiTagInt32AndJumpIfFail(this: *mut Self, reg: Register, fail: *mut Label, distance: Label_Distance) {
        Self::SmiTagInt32AndJumpIfFail_Register(this, reg, reg, fail, distance);
    }

    #[inline]
    pub unsafe fn SmiTagInt32AndJumpIfSuccess(
        this: *mut Self,
        dst: Register,
        src: Register,
        success: *mut Label,
        distance: Label_Distance,
    ) {
        let cond = Self::TrySmiTagInt32(this, dst, src);
        Self::JumpIf(this, cond, success, distance);
    }

    #[inline]
    pub unsafe fn UncheckedSmiTagInt32_Register(this: *mut Self, dst: Register, src: Register) {
        Self::TrySmiTagInt32(this, dst, src);
    }

    #[inline]
    pub unsafe fn UncheckedSmiTagInt32(this: *mut Self, reg: Register) {
        Self::UncheckedSmiTagInt32_Register(this, reg, reg);
    }

    #[inline]
    pub unsafe fn SmiTagUint32AndJumpIfFail_Register(
        this: *mut Self,
        dst: Register,
        src: Register,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        // Perform an unsigned comparison against Smi::kMaxValue.
        Self::CompareInt32AndJumpIf(this, src, Smi::kMaxValue, kUnsignedGreaterThan, fail, distance);
        Self::TrySmiTagInt32(this, dst, src);
    }

    #[inline]
    pub unsafe fn SmiTagUint32AndJumpIfFail(
        this: *mut Self,
        reg: Register,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        Self::SmiTagUint32AndJumpIfFail_Register(this, reg, reg, fail, distance);
    }

    #[inline]
    pub unsafe fn SmiTagIntPtrAndJumpIfFail(
        this: *mut Self,
        dst: Register,
        src: Register,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        Self::CheckIntPtrIsSmi(this, src, fail, distance);
        // If the IntPtr is in the Smi range, we can treat it as Int32.
        Self::TrySmiTagInt32(this, dst, src);
    }

    #[inline]
    pub unsafe fn SmiTagIntPtrAndJumpIfSuccess(
        this: *mut Self,
        dst: Register,
        src: Register,
        success: *mut Label,
        distance: Label_Distance,
    ) {
        let mut done = Label::new();
        Self::SmiTagIntPtrAndJumpIfFail(this, dst, src, &raw mut done, Label::kFar);
        Self::Jump(this, success, distance);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    #[inline]
    pub unsafe fn SmiTagUint32AndJumpIfSuccess(
        this: *mut Self,
        dst: Register,
        src: Register,
        success: *mut Label,
        distance: Label_Distance,
    ) {
        let mut fail = Label::new();
        Self::SmiTagUint32AndJumpIfFail_Register(this, dst, src, &raw mut fail, Label::kNear);
        Self::Jump(this, success, distance);
        Assembler::bind(this as *mut Assembler, &raw mut fail);
    }

    #[inline]
    pub unsafe fn UncheckedSmiTagUint32_Register(this: *mut Self, dst: Register, src: Register) {
        if FlagValues::debug_code.to_bool() {
            // Perform an unsigned comparison against Smi::kMaxValue.
            Self::CompareInt32AndAssert(
                this,
                src,
                Smi::kMaxValue,
                kUnsignedLessThanEqual,
                abort_reason::kInputDoesNotFitSmi,
            );
        }
        Self::TrySmiTagInt32(this, dst, src);
    }

    #[inline]
    pub unsafe fn UncheckedSmiTagUint32(this: *mut Self, reg: Register) {
        Self::UncheckedSmiTagUint32_Register(this, reg, reg);
    }

    #[inline]
    pub unsafe fn CheckIntPtrIsSmi(this: *mut Self, obj: Register, fail: *mut Label, distance: Label_Distance) {
        // TODO(388844115): Optimize this per platform.
        let kSmiMaxValueInt32 = Smi::kMaxValue;
        let kSmiMinValueInt32 = Smi::kMinValue;
        Self::CompareIntPtrAndJumpIf(this, obj, kSmiMaxValueInt32, kGreaterThan, fail, distance);
        Self::CompareIntPtrAndJumpIf(this, obj, kSmiMinValueInt32, kLessThan, fail, distance);
    }

    #[inline]
    pub unsafe fn SmiAddConstant(
        this: *mut Self,
        reg: Register,
        value: i32,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        Self::SmiAddConstant_Register(this, reg, reg, value, fail, distance);
    }

    #[inline]
    pub unsafe fn SmiSubConstant(
        this: *mut Self,
        reg: Register,
        value: i32,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        Self::SmiSubConstant_Register(this, reg, reg, value, fail, distance);
    }

    #[inline]
    pub unsafe fn JumpIfStringMap(
        this: *mut Self,
        map: Register,
        target: *mut Label,
        distance: Label_Distance,
        jump_if_true: bool,
    ) {
        // All string maps are allocated at the start of the read only heap. Thus,
        // non-strings must have maps with larger (compressed) addresses.
        Self::CompareInt32AndJumpIf(
            this,
            map,
            kStringMapUpperBound as i32,
            if jump_if_true { kUnsignedLessThanEqual } else { kUnsignedGreaterThan },
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn JumpIfString(this: *mut Self, heap_object: Register, target: *mut Label, distance: Label_Distance) {
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
        MacroAssembler::LoadCompressedMap(this as *mut MacroAssembler, scratch, heap_object);
        Self::JumpIfStringMap(this, scratch, target, distance, true);
    }

    #[inline]
    pub unsafe fn JumpIfNotString(
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
        MacroAssembler::LoadCompressedMap(this as *mut MacroAssembler, scratch, heap_object);
        Self::JumpIfStringMap(this, scratch, target, distance, false);
    }

    #[inline]
    pub unsafe fn CheckJSAnyIsStringAndBranch(
        this: *mut Self,
        heap_object: Register,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        Self::BranchOnObjectTypeInRange(
            this,
            heap_object,
            instance_types::FIRST_STRING_TYPE,
            LAST_STRING_TYPE,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn StringLength(this: *mut Self, result: Register, string: Register) {
        if FlagValues::debug_code.to_bool() {
            // Check if {string} is a string.
            Self::AssertObjectTypeInRange(
                this,
                string,
                instance_types::FIRST_STRING_TYPE,
                LAST_STRING_TYPE,
                abort_reason::kUnexpectedValue,
            );
        }
        Self::LoadSignedField(
            this,
            result,
            FieldMemOperand(string, offset_of!(String_, length_) as i32),
            size_of::<i32>() as i32,
        );
    }

    #[inline]
    pub unsafe fn LoadMapForCompare(this: *mut Self, dst: Register, obj: Register) {
        MacroAssembler::LoadCompressedMap(this as *mut MacroAssembler, dst, obj);
    }

    #[inline]
    pub unsafe fn DefineLazyDeoptPoint(this: *mut Self, info: *mut LazyDeoptInfo) {
        LazyDeoptInfo::set_deopting_call_return_pc(
            info,
            AssemblerBase::pc_offset_for_safepoint(this as *const AssemblerBase),
        );
        MaglevCodeGenState::PushLazyDeopt(Self::code_gen_state(this), info);
        {
            rt::temp!(t_1, MaglevSafepointTableBuilder_Safepoint);
            MaglevSafepointTableBuilder::DefineSafepoint(
                t_1.p(),
                Self::safepoint_table_builder(this),
                this as *mut Assembler,
            );
            t_1.live();
        }
        Self::MaybeEmitPlaceHolderForDeopt(this);
    }

    #[inline]
    pub unsafe fn DefineExceptionHandlerPoint(this: *mut Self, node: *mut NodeBase) {
        let info = NodeBase::exception_handler_info(node);
        if !ExceptionHandlerInfo::HasExceptionHandler(info) {
            return;
        }
        ExceptionHandlerInfo::set_pc_offset(info, AssemblerBase::pc_offset_for_safepoint(this as *const AssemblerBase));
        MaglevCodeGenState::PushHandlerInfo(Self::code_gen_state(this), node);
    }

    #[inline]
    pub unsafe fn DefineExceptionHandlerAndLazyDeoptPoint(this: *mut Self, node: *mut NodeBase) {
        Self::DefineExceptionHandlerPoint(this, node);
        Self::DefineLazyDeoptPoint(this, NodeBase::lazy_deopt_info(node));
    }
}

impl SaveRegisterStateForCall {
    #[inline]
    pub unsafe fn DefineSafepointWithLazyDeopt(this: *mut Self, lazy_deopt_info: *mut LazyDeoptInfo) {
        LazyDeoptInfo::set_deopting_call_return_pc(
            lazy_deopt_info,
            AssemblerBase::pc_offset_for_safepoint((*this).masm as *const AssemblerBase),
        );
        MaglevCodeGenState::PushLazyDeopt(MaglevAssembler::code_gen_state((*this).masm), lazy_deopt_info);
        Self::DefineSafepoint(this);
        MaglevAssembler::MaybeEmitPlaceHolderForDeopt((*this).masm);
    }
}

impl MaglevAssembler {
    pub unsafe fn AllocateHeapNumber(
        this: *mut Self,
        mut register_snapshot: RegisterSnapshot,
        result: Register,
        value: XMMRegister,
    ) {
        // In the case we need to call the runtime, we should spill the value
        // register. Even if it is not live in the next node, otherwise the
        // allocation call might trash it.
        RegListBase::<XMMRegister>::set_XMMRegister(&raw mut register_snapshot.live_double_registers, value);
        Self::Allocate(
            this,
            register_snapshot,
            result,
            size_of::<HeapNumber>() as i32,
            allocation_type::kYoung,
            kTaggedAligned,
        );
        Self::SetMapAsRoot(this, result, root_index::kHeapNumberMap);
        Self::StoreFloat64(this, FieldMemOperand(result, offset_of!(HeapNumber, value_) as i32), value);
    }

    pub unsafe fn AllocateTwoByteString(
        this: *mut Self,
        register_snapshot: RegisterSnapshot,
        result: Register,
        length: i32,
    ) {
        let size = SeqTwoByteString::SizeFor(length);
        Self::Allocate(this, register_snapshot, result, size, allocation_type::kYoung, kTaggedAligned);
        Self::StoreTaggedSignedField_Tagged_Smi(this, result, size.wrapping_sub(kObjectAlignment as i32), Smi::zero());
        Self::SetMapAsRoot(this, result, root_index::kSeqTwoByteStringMap);
        Self::StoreInt32Field(this, result, offset_of!(Name, raw_hash_field_) as i32, Name::kEmptyHashField);
        Self::StoreInt32Field(this, result, offset_of!(String_, length_) as i32, length);
    }

    pub unsafe fn FromAnyToRegister(this: *mut Self, input: ConstInput, scratch: Register) -> Register {
        if (*input.operand()).IsConstant() {
            ValueNode::LoadToRegister(input.node(), this, scratch);
            return scratch;
        }
        let operand = AllocatedOperand::cast_InstructionOperand_ref(input.operand());
        if InstructionOperand::IsRegister(&raw const operand.base.base) {
            ToRegister_InstructionOperand_ref(input.operand())
        } else {
            Self::Move_Register_Operand(this, scratch, Self::ToMemOperand(this, input.operand()));
            scratch
        }
    }

    pub unsafe fn LoadSingleCharacterString(this: *mut Self, result: Register, char_code: i32) {
        MacroAssembler::LoadRoot(
            this as *mut MacroAssembler,
            result,
            RootsTable::SingleCharacterStringIndex(char_code),
        );
    }

    pub unsafe fn LoadDataField(
        this: *mut Self,
        access_info: *const PolymorphicAccessInfo,
        result: Register,
        object: Register,
        scratch: Register,
    ) {
        let mut load_source = object;
        // Resolve property holder.
        if PolymorphicAccessInfo::holder(access_info).has_value() {
            load_source = scratch;
            Self::Move_Handle_HeapObject(
                this,
                load_source,
                Handle::<HeapObject>::new_T_172::<JSObject>(JSObjectRef::object(
                    &PolymorphicAccessInfo::holder(access_info).compiler_value_const_7dc3a(),
                )),
            );
        }
        let field_index = PolymorphicAccessInfo::field_index(access_info);
        if !field_index.is_inobject() {
            let load_source_object = load_source;
            if load_source.base.op_eq(object.base) {
                load_source = scratch;
            }
            // The field is in the property array, first load it from there.
            Self::LoadTaggedField_Register(
                this,
                load_source,
                load_source_object,
                offset_of!(JSReceiver, properties_or_hash_) as i32,
            );
        }
        Self::LoadTaggedField_Register(this, result, load_source, field_index.offset());
    }

    pub unsafe fn JumpIfNotUndetectable(
        this: *mut Self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        if check_type == check_type::kCheckHeapObject {
            Self::JumpIfSmi(this, object, target, distance);
        } else {
            FlagValues::debug_code.to_bool();
        }
        // For heap objects, check the map's undetectable bit.
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        Self::TestUint8AndJumpIfAllClear(
            this,
            FieldMemOperand(scratch, offset_of!(Map, bit_field_) as i32),
            BitField_bool_1_1_u8::base_kMask_66d35,
            target,
            distance,
        );
    }

    pub unsafe fn JumpIfUndetectable(
        this: *mut Self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        let mut detectable = Label::new();
        if check_type == check_type::kCheckHeapObject {
            Self::JumpIfSmi(this, object, &raw mut detectable, Label::kNear);
        } else {
            FlagValues::debug_code.to_bool();
        }
        // For heap objects, check the map's undetectable bit.
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        Self::TestUint8AndJumpIfAnySet(
            this,
            FieldMemOperand(scratch, offset_of!(Map, bit_field_) as i32),
            BitField_bool_1_1_u8::base_kMask_66d35,
            target,
            distance,
        );
        Assembler::bind(this as *mut Assembler, &raw mut detectable);
    }

    pub unsafe fn JumpIfNotCallable(
        this: *mut Self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        if check_type == check_type::kCheckHeapObject {
            Self::JumpIfSmi(this, object, target, distance);
        } else {
            FlagValues::debug_code.to_bool();
        }
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        Self::TestUint8AndJumpIfAllClear(
            this,
            FieldMemOperand(scratch, offset_of!(Map, bit_field_) as i32),
            BitField_bool_0_1_u8::base_kMask_b9260,
            target,
            distance,
        );
    }

    pub unsafe fn EnsureWritableFastElements(
        this: *mut Self,
        mut register_snapshot: RegisterSnapshot,
        mut elements: Register,
        mut object: Register,
        scratch: Register,
    ) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        Self::CompareMapWithRoot(this, elements, root_index::kFixedArrayMap, scratch);
        Self::JumpToDeferredIf_Lambda_bc95(
            this,
            kNotEqual,
            &mut MaglevAssembler_EnsureWritableFastElements_Lambda { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut elements,
            &raw mut register_snapshot,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_EnsureWritableFastElements_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_EnsureWritableFastElements_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        result_reg: Register,
        snapshot: RegisterSnapshot,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, object, result_reg, snapshot);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: usize, p2: u8, p3: u8, p4: RegisterSnapshot) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        result_reg: Register,
        mut snapshot: RegisterSnapshot,
    ) {
        {
            RegListBase::<Register>::clear(&raw mut snapshot.live_registers, result_reg);
            RegListBase::<Register>::clear(&raw mut snapshot.live_tagged_registers, result_reg);
            let mut save_register_state = SaveRegisterStateForCall::new(masm, snapshot);
            let _save_register_state = rt::guard(&raw mut save_register_state);
            MaglevAssembler::CallBuiltin_135_Register_ref(masm, &raw mut object);
            SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
            MaglevAssembler::Move_Register(masm, result_reg, kReturnRegister0);
        }
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler {
    pub unsafe fn ToBoolean(
        this: *mut Self,
        mut value: Register,
        check_type: CheckType,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
        fallthrough_when_true: bool,
    ) {
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        if check_type == check_type::kCheckHeapObject {
            // Check if {{value}} is Smi. Going through JumpIfSmi rather than a
            // CheckSmi condition lets arm64 use tbz instead of tst+b.eq.
            if FlagValues::code_comments.to_bool() {
                AssemblerBase::RecordComment(
                    this as *mut AssemblerBase,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-- Jump to deferred code".as_ptr(),
                        __size_: 24,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a41c.p() }),
                );
            }
            Self::JumpIfSmi(
                this,
                value,
                Self::MakeDeferredCode_Lambda_db52(
                    this,
                    &mut MaglevAssembler_ToBoolean_Lambda_178 { _empty: 0 },
                    &raw mut value,
                    &raw mut is_true,
                    &raw mut is_false,
                ),
                Label::kFar,
            );
        } else {
            FlagValues::debug_code.to_bool();
        }
        // Check if {{value}} is a falsey root or the true value.
        // Undefined is the first root, so it's the smallest possible pointer
        // value, which means we don't have to subtract it for the range check.
        const {
            assert!(
                crate::static_roots::UndefinedValue as usize + size_of::<Undefined>()
                    == crate::static_roots::NullValue as usize
            )
        };
        const {
            assert!(
                crate::static_roots::FalseValue as usize + size_of::<False>()
                    == crate::static_roots::TrueValue as usize
            )
        };
        Self::CompareInt32AndJumpIf(
            this,
            value,
            crate::static_roots::TrueValue as i32,
            kUnsignedLessThan,
            ZoneLabelRef::op_deref(&raw mut is_false),
            Label::kFar,
        );
        // Reuse the condition flags from the above int32 compare to also check for
        // the true value itself.
        Self::JumpIf(this, kEqual, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
        let mut map = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
        MacroAssembler::LoadMap(this as *mut MacroAssembler, map, value);
        if !CompilationDependencies::DependOnNoUndetectableObjectsProtector(JSHeapBroker::dependencies(
            MaglevCompilationInfo::broker(Self::compilation_info(this)),
        )) {
            // Check if {{value}} is undetectable.
            Self::TestUint8AndJumpIfAnySet(
                this,
                FieldMemOperand(map, offset_of!(Map, bit_field_) as i32),
                BitField_bool_1_1_u8::base_kMask_66d35,
                ZoneLabelRef::op_deref(&raw mut is_false),
                Label::kFar,
            );
        }
        // Check if {{value}} is a HeapNumber.
        Self::JumpIfRoot(
            this,
            map,
            root_index::kHeapNumberMap,
            Self::MakeDeferredCode_Lambda_035a(
                this,
                &mut MaglevAssembler_ToBoolean_Lambda_256 { _empty: 0 },
                &raw mut value,
                &raw mut is_true,
                &raw mut is_false,
            ),
            Label::kFar,
        );
        // Check if {{value}} is a BigInt.
        // {{map}} is not needed after this check, we pass to the deferred code, so it
        // can be added to the temporary registers.
        Self::JumpIfRoot(
            this,
            map,
            root_index::kBigIntMap,
            Self::MakeDeferredCode_Lambda_352b(
                this,
                &mut MaglevAssembler_ToBoolean_Lambda_270 { _empty: 0 },
                &raw mut value,
                &raw mut map,
                &raw mut is_true,
                &raw mut is_false,
            ),
            Label::kFar,
        );
        // Otherwise true.
        if !fallthrough_when_true {
            Self::Jump(this, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_ToBoolean_Lambda_178 {
    pub _empty: u8,
}

impl MaglevAssembler_ToBoolean_Lambda_178 {
    #[inline]
    pub unsafe fn __invoke(masm: *mut MaglevAssembler, value: Register, is_true: ZoneLabelRef, is_false: ZoneLabelRef) {
        Self::call(std::ptr::null::<Self>(), masm, value, is_true, is_false);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: usize, p3: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: Register,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
    ) {
        // Check if {value} is not zero.
        MaglevAssembler::CompareSmiAndJumpIf(
            masm,
            value,
            Smi::FromInt(0),
            kEqual,
            ZoneLabelRef::op_deref(&raw mut is_false),
            Label::kFar,
        );
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_ToBoolean_Lambda_256 {
    pub _empty: u8,
}

impl MaglevAssembler_ToBoolean_Lambda_256 {
    #[inline]
    pub unsafe fn __invoke(masm: *mut MaglevAssembler, value: Register, is_true: ZoneLabelRef, is_false: ZoneLabelRef) {
        Self::call(std::ptr::null::<Self>(), masm, value, is_true, is_false);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: usize, p3: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: Register,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
    ) {
        MaglevAssembler::CompareDoubleAndJumpIfZeroOrNaN(
            masm,
            FieldMemOperand(value, offset_of!(HeapNumber, value_) as i32),
            ZoneLabelRef::op_deref(&raw mut is_false),
            Label::kFar,
        );
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_ToBoolean_Lambda_270 {
    pub _empty: u8,
}

impl MaglevAssembler_ToBoolean_Lambda_270 {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        value: Register,
        map: Register,
        is_true: ZoneLabelRef,
        is_false: ZoneLabelRef,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, value, map, is_true, is_false);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: u8, p3: usize, p4: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: Register,
        map: Register,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
    ) {
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
        let _temps = rt::guard(temps);
        MaglevAssembler_TemporaryRegisterScope::IncludeScratch(temps, map);
        MaglevAssembler::TestInt32AndJumpIfAllClear(
            masm,
            FieldMemOperand(value, offset_of!(BigInt, base.bitfield_) as i32),
            base_kMask_65ab0 as i32,
            ZoneLabelRef::op_deref(&raw mut is_false),
            Label::kFar,
        );
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
    }
}

impl MaglevAssembler {
    /// Loads {obj} with LoadRoot if it is an immortal immovable root, and returns
    /// whether it did.
    pub unsafe fn TryLoadRoot(this: *mut Self, dst: Register, obj: Handle<HeapObject>) -> bool {
        let mut root_index: RootIndex = 0;
        if !RootsTable::IsRootHandle_HeapObject(
            Isolate::roots_table(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            obj,
            &raw mut root_index,
        ) || !RootsTable::IsImmortalImmovable(root_index)
        {
            return false;
        }
        MacroAssembler::LoadRoot(this as *mut MacroAssembler, dst, root_index);
        true
    }

    pub unsafe fn MaterialiseValueNode(this: *mut Self, dst: Register, value: *mut ValueNode) {
        match NodeBase::opcode(&raw const (*value).base.base) {
            opcode::kInt32Constant => {
                let int_value = Int32Constant::value(NodeBase::Cast::<Int32Constant>(&raw mut (*value).base.base));
                if Smi::IsValid_i32(int_value) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(int_value));
                } else {
                    Self::MoveHeapNumber(this, dst, int_value as f64);
                }
                return;
            }
            opcode::kIntPtrConstant => {
                let intptr_value = IntPtrConstant::value(NodeBase::Cast::<IntPtrConstant>(&raw mut (*value).base.base));
                if intptr_value <= i32::MAX as isize && Smi::IsValid_i32(intptr_value as i32) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(intptr_value as i32));
                } else {
                    Self::MoveHeapNumber(this, dst, intptr_value as f64);
                }
                return;
            }
            opcode::kUint32Constant => {
                let uint_value = Uint32Constant::value(NodeBase::Cast::<Uint32Constant>(&raw mut (*value).base.base));
                if Smi::IsValid_u32(uint_value) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(uint_value as i32));
                } else {
                    Self::MoveHeapNumber(this, dst, uint_value as f64);
                }
                return;
            }
            opcode::kFloat64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::Cast::<Float64Constant>(
                    &raw mut (*value).base.base,
                )));
                let mut smi_value: i32 = 0;
                if DoubleToSmiInteger(double_value, &raw mut smi_value) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(smi_value));
                } else {
                    Self::MoveHeapNumber(this, dst, double_value);
                }
                return;
            }
            opcode::kHoleyFloat64Constant => {
                let float64_value =
                    HoleyFloat64Constant::value(NodeBase::Cast::<HoleyFloat64Constant>(&raw mut (*value).base.base));
                if float64_value.is_undefined_or_hole_nan() {
                    MacroAssembler::LoadRoot(this as *mut MacroAssembler, dst, root_index::kUndefinedValue);
                    return;
                }
                let double_value = Float64::get_scalar(&raw const float64_value);
                let mut smi_value: i32 = 0;
                if DoubleToSmiInteger(double_value, &raw mut smi_value) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(smi_value));
                } else {
                    Self::MoveHeapNumber(this, dst, double_value);
                }
                return;
            }
            _ => {}
        }
        let mut builtin_input_value =
            StaticCallInterfaceDescriptor::<NewHeapNumberDescriptor>::GetDoubleRegisterParameter(
                NewHeapNumberDescriptor::kValue,
            );
        let src = Self::ToMemOperand(this, &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(value)));
        match NodeBase::properties(&raw const (*value).base.base).value_representation() {
            value_representation::kInt32 => {
                let mut done = Label::new();
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps = rt::guard(temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Self::Move_Register_Operand(this, scratch, src);
                Self::SmiTagInt32AndJumpIfSuccess(this, dst, scratch, &raw mut done, Label::kNear);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                Self::Int32ToDouble(this, builtin_input_value, scratch);
                Self::CallBuiltin_134_XMMRegister_ref(this, &raw mut builtin_input_value);
                Self::Move_Register(this, dst, kReturnRegister0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            value_representation::kUint32 => {
                let mut done = Label::new();
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps_2 = rt::guard(temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Self::Move_Register_Operand(this, scratch, src);
                Self::SmiTagUint32AndJumpIfSuccess(this, dst, scratch, &raw mut done, Label::kNear);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                Self::Uint32ToDouble(this, builtin_input_value, scratch);
                Self::CallBuiltin_134_XMMRegister_ref(this, &raw mut builtin_input_value);
                Self::Move_Register(this, dst, kReturnRegister0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            value_representation::kFloat64 => {
                Self::LoadFloat64(this, builtin_input_value, src);
                Self::CallBuiltin_134_XMMRegister_ref(this, &raw mut builtin_input_value);
                Self::Move_Register(this, dst, kReturnRegister0);
            }
            value_representation::kHoleyFloat64 => {
                let mut load_undefined = Label::new();
                let mut done = Label::new();
                Self::JumpIfHoleNan(this, src, &raw mut load_undefined, Label::kNear);
                Self::JumpIfUndefinedNan(this, src, &raw mut load_undefined, Label::kNear);
                Self::LoadFloat64(this, builtin_input_value, src);
                Self::CallBuiltin_134_XMMRegister_ref(this, &raw mut builtin_input_value);
                Self::Move_Register(this, dst, kReturnRegister0);
                Self::Jump(this, &raw mut done, Label::kFar);
                Assembler::bind(this as *mut Assembler, &raw mut load_undefined);
                MacroAssembler::LoadRoot(this as *mut MacroAssembler, dst, root_index::kUndefinedValue);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            value_representation::kIntPtr => {
                let mut done = Label::new();
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps_3 = rt::guard(temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Self::Move_Register_Operand(this, scratch, src);
                Self::SmiTagIntPtrAndJumpIfSuccess(this, dst, scratch, &raw mut done, Label::kNear);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                Self::IntPtrToDouble(this, builtin_input_value, scratch);
                Self::CallBuiltin_134_XMMRegister_ref(this, &raw mut builtin_input_value);
                Self::Move_Register(this, dst, kReturnRegister0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            value_representation::kTagged | value_representation::kRawPtr | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn TestTypeOf(
        this: *mut Self,
        object: Register,
        literal: TestTypeOfFlags_LiteralFlag,
        is_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        is_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        // If both true and false are fallthroughs, we don't have to do anything.
        if fallthrough_when_true && fallthrough_when_false {
            return;
        }
        // IMPORTANT: Note that `object` could be a register that aliases registers in
        // the TemporaryRegisterScope. Make sure that all reads of `object` are before
        // any writes to scratch registers
        match literal {
            test_type_of_flags_literal_flag::kNumber => {
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps = rt::guard(temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Self::JumpIfSmi(this, object, is_true, true_distance);
                Self::CompareMapWithRoot(this, object, root_index::kHeapNumberMap, scratch);
                Self::Branch_Label_ptr(
                    this,
                    kEqual,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kString => {
                Self::JumpIfSmi(this, object, is_false, false_distance);
                Self::CheckJSAnyIsStringAndBranch(
                    this,
                    object,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kSymbol => {
                Self::JumpIfSmi(this, object, is_false, false_distance);
                Self::BranchOnObjectType(
                    this,
                    object,
                    instance_types::SYMBOL_TYPE,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kBoolean => {
                Self::JumpIfRoot(this, object, root_index::kTrueValue, is_true, true_distance);
                MacroAssembler::CompareRoot_Register(
                    this as *mut MacroAssembler,
                    object,
                    root_index::kFalseValue,
                    comparison_mode::kDefault,
                );
                Self::Branch_Label_ptr(
                    this,
                    kEqual,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kBigInt => {
                Self::JumpIfSmi(this, object, is_false, false_distance);
                Self::BranchOnObjectType(
                    this,
                    object,
                    instance_types::BIGINT_TYPE,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kUndefined => {
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps_2 = rt::guard(temps);
                let map = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                // Make sure `object` isn't a valid temp here, since we reuse it.
                Self::JumpIfSmi(this, object, is_false, false_distance);
                // Check it has the undetectable bit set and it is not null.
                MacroAssembler::LoadMap(this as *mut MacroAssembler, map, object);
                Self::TestUint8AndJumpIfAllClear(
                    this,
                    FieldMemOperand(map, offset_of!(Map, bit_field_) as i32),
                    BitField_bool_1_1_u8::base_kMask_66d35,
                    is_false,
                    false_distance,
                );
                MacroAssembler::CompareRoot_Register(
                    this as *mut MacroAssembler,
                    object,
                    root_index::kNullValue,
                    comparison_mode::kDefault,
                );
                Self::Branch_Label_ptr(
                    this,
                    kNotEqual,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kFunction => {
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps_3 = rt::guard(temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Self::JumpIfSmi(this, object, is_false, false_distance);
                // Check if callable bit is set and not undetectable.
                MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
                Self::Branch_Label_ptr(
                    this,
                    Self::IsCallableAndNotUndetectable(this, scratch, scratch),
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kObject => {
                rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
                let _temps_4 = rt::guard(temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Self::JumpIfSmi(this, object, is_false, false_distance);
                // If the object is null then return true.
                Self::JumpIfRoot(this, object, root_index::kNullValue, is_true, true_distance);
                // Check if the object is a receiver type,
                MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
                Self::CompareInstanceTypeAndJumpIf(
                    this,
                    scratch,
                    instance_types::FIRST_JS_RECEIVER_TYPE,
                    kLessThan,
                    is_false,
                    false_distance,
                );
                // ... and is not undefined (undetectable) nor callable.
                Self::Branch_Label_ptr(
                    this,
                    Self::IsNotCallableNorUndetactable(this, scratch, scratch),
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
                return;
            }
            test_type_of_flags_literal_flag::kOther => {
                if !fallthrough_when_false {
                    Self::Jump(this, is_false, false_distance);
                }
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CheckAndEmitDeferredWriteBarrier_0(
        this: *mut Self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: MaglevAssembler_ValueIsCompressed,
        value_can_be_smi: MaglevAssembler_ValueCanBeSmi,
    ) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        let deferred_write_barrier = Self::MakeDeferredCode_Lambda_d98e(
            this,
            &mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda::<0> { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut value_is_compressed,
        );
        MacroAssembler::MaybeJumpIfReadOnlyOrSmallSmi(
            this as *mut MacroAssembler,
            value,
            ZoneLabelRef::op_deref(&raw mut done),
        );
        if value_can_be_smi != 0 {
            Self::JumpIfSmi(this, value, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        }
        rt::local!(temp, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temp, this);
        let _temp = rt::guard(temp);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temp);
        MacroAssembler::CheckPageFlag(
            this as *mut MacroAssembler,
            object,
            scratch,
            MemoryChunk::kPointersFromHereAreInterestingMask.to_usize() as i32,
            kNotEqual,
            deferred_write_barrier,
            Label::kFar,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }

    pub unsafe fn CheckAndEmitDeferredWriteBarrier_1(
        this: *mut Self,
        mut object: Register,
        mut offset: Register,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: MaglevAssembler_ValueIsCompressed,
        value_can_be_smi: MaglevAssembler_ValueCanBeSmi,
    ) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        let deferred_write_barrier = Self::MakeDeferredCode_Lambda_69b8(
            this,
            &mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda::<1> { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut value_is_compressed,
        );
        MacroAssembler::MaybeJumpIfReadOnlyOrSmallSmi(
            this as *mut MacroAssembler,
            value,
            ZoneLabelRef::op_deref(&raw mut done),
        );
        if value_can_be_smi != 0 {
            Self::JumpIfSmi(this, value, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        }
        rt::local!(temp, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temp, this);
        let _temp = rt::guard(temp);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temp);
        MacroAssembler::CheckPageFlag(
            this as *mut MacroAssembler,
            object,
            scratch,
            MemoryChunk::kPointersFromHereAreInterestingMask.to_usize() as i32,
            kNotEqual,
            deferred_write_barrier,
            Label::kFar,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<const STORE_MODE: u32> {
    pub _empty: u8,
}

impl MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<0> {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: MaglevAssembler_ValueIsCompressed,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, object, offset, value, register_snapshot, value_type);
    }

    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: i32,
        p4: u8,
        p5: RegisterSnapshot,
        p6: MaglevAssembler_ValueIsCompressed,
    ) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
    }

    #[inline]
    pub unsafe fn maglev_to_fn_const_5a245(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed)>
    {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: MaglevAssembler_ValueIsCompressed,
    ) {
        if PointerCompressionIsEnabled() && value_type == MaglevAssembler::kValueIsCompressed {
            MacroAssembler::DecompressTagged_Register(masm as *mut MacroAssembler, value, value);
        }
        {
            // Use the value as the scratch register if possible, since
            // CheckPageFlag emits slightly better code when value == scratch.
            rt::local!(temp, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temp, masm);
            let _temp = rt::guard(temp);
            let mut scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temp);
            if value.base.op_ne(object.base) && !register_snapshot.live_registers.has(value) {
                scratch = value;
            }
            MacroAssembler::CheckPageFlag(
                masm as *mut MacroAssembler,
                value,
                scratch,
                MemoryChunk::kPointersToHereAreInterestingMask.to_usize() as i32,
                kEqual,
                ZoneLabelRef::op_deref(&raw mut done),
                Label::kFar,
            );
        }
        let stub_object_reg = WriteBarrierDescriptor::ObjectRegister();
        let slot_reg = WriteBarrierDescriptor::SlotAddressRegister();
        let mut saved = RegListBase::<Register>::new();
        // The RecordWrite stub promises to restore all allocatable registers,
        // but not necessarily non-allocatable registers like temporaries. Make
        // sure we're not trying to keep any non-allocatable registers alive.
        rt::check!(
            register_snapshot.live_registers.op_sub(kAllocatableGeneralRegisters).is_empty(),
            V8_Fatal,
            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
        );
        if object.base.op_ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase::<Register>::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase::<Register>::set(&raw mut saved, slot_reg);
        }
        MacroAssembler::PushAll(masm as *mut MacroAssembler, saved);
        {
            rt::local!(temp, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temp, masm);
            let _temp_2 = rt::guard(temp);
            if object.base.op_ne(stub_object_reg.base) {
                // Move the object into the right register before setting the slot
                // address, in case object == slot_reg and overridden by
                // SetSlotAddress.
                MaglevAssembler::Move_Register(masm, stub_object_reg, object);
                object = stub_object_reg;
            }
            MaglevAssembler::SetSlotAddressForTaggedField(masm, slot_reg, object, offset);
        }
        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
            save_fp_regs_mode::kSave
        } else {
            save_fp_regs_mode::kIgnore
        };
        MacroAssembler::CallRecordWriteStub(
            masm as *mut MacroAssembler,
            object,
            slot_reg,
            save_fp_mode,
            stub_call_mode::kCallBuiltinPointer,
        );
        MacroAssembler::PopAll(masm as *mut MacroAssembler, saved);
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler_CheckAndEmitDeferredWriteBarrier_Lambda<1> {
    #[inline]
    pub unsafe fn __invoke_Register(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: MaglevAssembler_ValueIsCompressed,
    ) {
        Self::call_Register(std::ptr::null::<Self>(), masm, done, object, offset, value, register_snapshot, value_type);
    }

    pub unsafe fn __invoke_plain_Register(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: u8,
        p4: u8,
        p5: RegisterSnapshot,
        p6: MaglevAssembler_ValueIsCompressed,
    ) {
        Self::__invoke_Register(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            p6,
        )
    }

    #[inline]
    pub unsafe fn maglev_to_fn_const_c06c1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed)>
    {
        Some(Self::__invoke_plain_Register)
    }

    #[inline]
    pub unsafe fn call_Register(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        mut offset: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: MaglevAssembler_ValueIsCompressed,
    ) {
        if PointerCompressionIsEnabled() && value_type == MaglevAssembler::kValueIsCompressed {
            MacroAssembler::DecompressTagged_Register(masm as *mut MacroAssembler, value, value);
        }
        {
            // Use the value as the scratch register if possible, since
            // CheckPageFlag emits slightly better code when value == scratch.
            rt::local!(temp, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temp, masm);
            let _temp = rt::guard(temp);
            let mut scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temp);
            if value.base.op_ne(object.base) && !register_snapshot.live_registers.has(value) {
                scratch = value;
            }
            MacroAssembler::CheckPageFlag(
                masm as *mut MacroAssembler,
                value,
                scratch,
                MemoryChunk::kPointersToHereAreInterestingMask.to_usize() as i32,
                kEqual,
                ZoneLabelRef::op_deref(&raw mut done),
                Label::kFar,
            );
        }
        let stub_object_reg = WriteBarrierDescriptor::ObjectRegister();
        let slot_reg = WriteBarrierDescriptor::SlotAddressRegister();
        let mut saved = RegListBase::<Register>::new();
        // The RecordWrite stub promises to restore all allocatable registers,
        // but not necessarily non-allocatable registers like temporaries. Make
        // sure we're not trying to keep any non-allocatable registers alive.
        rt::check!(
            register_snapshot.live_registers.op_sub(kAllocatableGeneralRegisters).is_empty(),
            V8_Fatal,
            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
        );
        if object.base.op_ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase::<Register>::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase::<Register>::set(&raw mut saved, slot_reg);
        }
        MacroAssembler::PushAll(masm as *mut MacroAssembler, saved);
        {
            rt::local!(temp, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temp, masm);
            let _temp_2 = rt::guard(temp);
            if offset.base.op_eq(stub_object_reg.base) || offset.base.op_eq(slot_reg.base) {
                // Move the offset into a scratch register before setting up
                // stub_object_reg or slot_reg, in case it aliases one of them and
                // is clobbered by the write to them.
                // TODO(leszeks): We could instead be smarter in
                // SetSlotAddressForFixedArrayElement and allow the slot_reg to
                // alias either object or offset.
                let mut scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temp);
                MaglevAssembler::Move_Register(masm, scratch, offset);
                offset = scratch;
            }
            if object.base.op_ne(stub_object_reg.base) {
                // Move the object into the right register before setting the slot
                // address, in case object == slot_reg and overridden by
                // SetSlotAddress.
                MaglevAssembler::Move_Register(masm, stub_object_reg, object);
                object = stub_object_reg;
            }
            rt::check!(
                !AreAliased_Register_Register_Register(slot_reg, object, offset),
                V8_Fatal,
                c"!AreAliased(slot_reg, object, offset)"
            );
            MaglevAssembler::SetSlotAddressForFixedArrayElement(masm, slot_reg, object, offset);
        }
        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
            save_fp_regs_mode::kSave
        } else {
            save_fp_regs_mode::kIgnore
        };
        MacroAssembler::CallRecordWriteStub(
            masm as *mut MacroAssembler,
            object,
            slot_reg,
            save_fp_mode,
            stub_call_mode::kCallBuiltinPointer,
        );
        MacroAssembler::PopAll(masm as *mut MacroAssembler, saved);
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler {
    pub unsafe fn CheckAndEmitDeferredTrustedPointerWriteBarrier(
        this: *mut Self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut tag: TrustedPointerTag,
    ) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        let deferred_write_barrier = Self::MakeDeferredCode_Lambda_2c34(
            this,
            &mut MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut tag,
        );
        MacroAssembler::JumpIfMarking(this as *mut MacroAssembler, deferred_write_barrier, Label::kFar);
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_CheckAndEmitDeferredTrustedPointerWriteBarrier_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, object, offset, value, register_snapshot, tag);
    }

    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: i32,
        p4: u8,
        p5: RegisterSnapshot,
        p6: TrustedPointerTag,
    ) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        let stub_object_reg = TrustedPointerWriteBarrierDescriptor::ObjectRegister();
        let slot_reg = TrustedPointerWriteBarrierDescriptor::SlotAddressRegister();
        let tag_reg = TrustedPointerWriteBarrierDescriptor::TrustedPointerTagRegister();
        let mut saved = RegListBase::<Register>::new();
        if object.base.op_ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase::<Register>::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase::<Register>::set(&raw mut saved, slot_reg);
        }
        if register_snapshot.live_registers.has(tag_reg) {
            RegListBase::<Register>::set(&raw mut saved, tag_reg);
        }
        MacroAssembler::PushAll(masm as *mut MacroAssembler, saved);
        if object.base.op_ne(stub_object_reg.base) {
            MaglevAssembler::Move_Register(masm, stub_object_reg, object);
            object = stub_object_reg;
        }
        MaglevAssembler::SetSlotAddressForTaggedField(masm, slot_reg, object, offset);
        MaglevAssembler::Move_TrustedPointerTag(masm, tag_reg, tag);
        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
            save_fp_regs_mode::kSave
        } else {
            save_fp_regs_mode::kIgnore
        };
        MaglevAssembler::CallBuiltin(masm, Builtins::TrustedPointerBarrier(save_fp_mode));
        MacroAssembler::PopAll(masm as *mut MacroAssembler, saved);
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler {
    /// Preserves all registers that are in the register snapshot, but is otherwise
    /// allowed to clobber both input registers if they are not in the snapshot.
    ///
    /// For maximum efficiency, prefer:
    ///   * Having `object` == WriteBarrierDescriptor::ObjectRegister(),
    ///   * Not having WriteBarrierDescriptor::SlotAddressRegister() in the
    ///     register snapshot,
    ///   * Not having `value` in the register snapshot, allowing it to be
    ///     clobbered.
    pub unsafe fn StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_is_compressed: MaglevAssembler_ValueIsCompressed,
        value_can_be_smi: MaglevAssembler_ValueCanBeSmi,
    ) {
        Self::StoreTaggedFieldNoWriteBarrier(this, object, offset, value);
        Self::CheckAndEmitDeferredWriteBarrier_0(
            this,
            object,
            offset,
            value,
            register_snapshot,
            value_is_compressed,
            value_can_be_smi,
        );
    }

    pub unsafe fn StoreTrustedPointerFieldWithWriteBarrier(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        Self::StoreTrustedPointerFieldNoWriteBarrier(this, object, offset, value);
        Self::CheckAndEmitDeferredTrustedPointerWriteBarrier(this, object, offset, value, register_snapshot, tag);
    }

    /// The registers WriteBarrierDescriptor::ObjectRegister and
    /// WriteBarrierDescriptor::SlotAddressRegister can be clobbered.
    pub unsafe fn StoreFixedArrayElementWithWriteBarrier(
        this: *mut Self,
        array: Register,
        index: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
    ) {
        if FlagValues::debug_code.to_bool() {
            let mut ok = Label::new();
            // Allow WeakHomomorphicFixedArray down this FixedArray path since it has
            // the same data start offset.
            Self::JumpIfObjectType(
                this,
                array,
                instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE,
                &raw mut ok,
                Label::kNear,
            );
            Self::AssertObjectType(
                this,
                array,
                instance_types::FIXED_ARRAY_TYPE,
                abort_reason::kUnexpectedInstanceType,
            );
            Assembler::bind(this as *mut Assembler, &raw mut ok);
            Self::CompareInt32AndAssert(this, index, 0, kGreaterThanEqual, abort_reason::kUnexpectedNegativeValue);
        }
        Self::StoreFixedArrayElementNoWriteBarrier(this, array, index, value);
        Self::CheckAndEmitDeferredWriteBarrier_1(
            this,
            array,
            index,
            value,
            register_snapshot,
            Self::kValueIsDecompressed,
            Self::kValueCanBeSmi,
        );
    }

    pub unsafe fn TryMigrateInstance(
        this: *mut Self,
        object: Register,
        register_snapshot: *mut RegisterSnapshot,
        fail: *mut Label,
    ) {
        let mut return_val: Register;
        {
            let mut save_register_state = SaveRegisterStateForCall::new(this, *register_snapshot);
            let _save_register_state = rt::guard(&raw mut save_register_state);
            Self::Push_Register(this, object);
            Self::Move_Handle_HeapObject(
                this,
                kContextRegister,
                Handle::<HeapObject>::new_T_172::<NativeContext>(NativeContextRef::object(&Self::native_context(this))),
            );
            Self::CallRuntime(this, Runtime::kTryMigrateInstance);
            SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
            // Make sure the return value is preserved across the live register
            // restoring pop all.
            return_val = kReturnRegister0;
            rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
            let _temps = rt::guard(temps);
            let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
            if (*register_snapshot).live_registers.has(return_val) {
                Self::Move_Register(this, scratch, return_val);
                return_val = scratch;
            }
        }
        // On failure, the returned value is Smi zero.
        Self::CompareTaggedAndJumpIf_Tagged_Smi(this, return_val, Smi::zero(), kEqual, fail, Label::kFar);
    }

    pub unsafe fn TryMigrateInstanceAndMarkMapAsMigrationTarget(
        this: *mut Self,
        object: Register,
        register_snapshot: *mut RegisterSnapshot,
    ) {
        let mut save_register_state = SaveRegisterStateForCall::new(this, *register_snapshot);
        let _save_register_state = rt::guard(&raw mut save_register_state);
        Self::Push_Register(this, object);
        Self::Move_Handle_HeapObject(
            this,
            kContextRegister,
            Handle::<HeapObject>::new_T_172::<NativeContext>(NativeContextRef::object(&Self::native_context(this))),
        );
        Self::CallRuntime(this, Runtime::kTryMigrateInstanceAndMarkMapAsMigrationTarget);
        SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
    }

    pub unsafe fn ResetLastYoungAllocation(this: *mut Self) {
        let last_young_allocation_address =
            ExternalReference::last_young_allocation_address((*(this as *mut MacroAssemblerBase)).isolate_);
        Self::Move_ExternalReference_i32(this, last_young_allocation_address, 0);
    }
}

pub unsafe fn AttemptOnStackReplacement(
    masm: *mut MaglevAssembler,
    mut no_code_for_osr: ZoneLabelRef,
    node: *mut ReduceInterruptBudgetForLoop,
    scratch0: Register,
    scratch1: Register,
    feedback_slot: FeedbackSlot,
) {
    // 1) Presence of cached OSR Turbofan code.
    // 2) The OSR urgency exceeds the current loop depth - in that case, call
    //    into runtime to trigger a Turbofan OSR compilation. A non-zero return
    //    value means we should deopt into Ignition which will handle all further
    //    necessary steps (rewriting the stack frame, jumping to OSR'd code).
    //
    // See also: InterpreterAssembler::OnStackReplacement.

    // Case 1).
    let mut deopt = Label::new();
    MacroAssembler::TryLoadOptimizedOsrCode(
        masm as *mut MacroAssembler,
        scratch1,
        code_kind::TURBOFAN_JS,
        scratch0,
        feedback_slot,
        &raw mut deopt,
        Label::kFar,
    );
    // Case 2).
    MaglevAssembler::LoadByte(masm, scratch1, FieldMemOperand(scratch0, offset_of!(FeedbackVector, osr_state_) as i32));
    MacroAssembler::DecodeField::<
        { MacroAssembler_DecodeField_BitField_u32_0_3_u8_shift },
        { MacroAssembler_DecodeField_BitField_u32_0_3_u8_mask },
    >(masm as *mut MacroAssembler, scratch1);
    MaglevAssembler::JumpIfByte(
        masm,
        kUnsignedLessThanEqual,
        scratch1,
        ReduceInterruptBudgetForLoop::loop_depth(node),
        ZoneLabelRef::op_deref(&raw mut no_code_for_osr),
        Label::kFar,
    );
    // If tiering is already in progress wait.
    const { assert!(BitField_bool_1_1_u16::base_kMask_41bc2 as i32 <= 0xff) };
    MaglevAssembler::TestUint8AndJumpIfAnySet(
        masm,
        FieldMemOperand(scratch0, offset_of!(FeedbackVector, flags_) as i32),
        BitField_bool_1_1_u16::base_kMask_41bc2 as u8,
        ZoneLabelRef::op_deref(&raw mut no_code_for_osr),
        Label::kFar,
    );
    {
        // The osr_urgency exceeds the current loop_depth, signaling an OSR
        // request. Call into runtime to compile.
        let snapshot = *NodeBase::register_snapshot(&raw const (*node).base.base.base.base.base);
        let mut save_register_state = SaveRegisterStateForCall::new(masm, snapshot);
        let _save_register_state = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Push_Tagged_Smi(masm, Smi::FromInt(ReduceInterruptBudgetForLoop::osr_offset(node).ToInt()));
        MaglevAssembler::Move_Handle_HeapObject(
            masm,
            kContextRegister,
            Handle::<HeapObject>::new_T_172::<NativeContext>(NativeContextRef::object(
                &MaglevAssembler::native_context(masm),
            )),
        );
        MaglevAssembler::CallRuntime_i32(masm, Runtime::kCompileOptimizedOSRFromMaglev, 1);
        SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
        MaglevAssembler::Move_Register(masm, scratch1, kReturnRegister0);
    }
    // A `0` return value means there is no OSR code available yet. Continue
    // execution in Maglev, OSR code will be picked up once it exists and is
    // cached on the feedback vector.
    MaglevAssembler::CompareTaggedAndJumpIf_Tagged_Smi(
        masm,
        scratch1,
        Smi::zero(),
        kEqual,
        ZoneLabelRef::op_deref(&raw mut no_code_for_osr),
        Label::kFar,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut deopt);
    if (*v8_flags.p()).turbofan.to_bool() {
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::EmitEagerDeopt_ReduceInterruptBudgetForLoop(
            masm,
            node,
            deoptimize_reason::kPrepareForOnStackReplacement,
        );
    } else {
        // Continue execution in Maglev. With TF disabled we cannot OSR and thus it
        // doesn't make sense to start the process. We do still perform all
        // remaining bookkeeping above though, to keep Maglev code behavior roughly
        // the same in both configurations.
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut no_code_for_osr), Label::kFar);
    }
}

pub unsafe fn AttemptOnStackReplacement_plain(
    p0: *mut MaglevAssembler,
    p1: usize,
    p2: *mut ReduceInterruptBudgetForLoop,
    p3: u8,
    p4: u8,
    p5: u32,
) {
    AttemptOnStackReplacement(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4), rt::same_bytes(p5))
}

impl MaglevAssembler {
    pub unsafe fn TryOnStackReplacement(
        this: *mut Self,
        mut node: *mut ReduceInterruptBudgetForLoop,
        mut feedback_slot: FeedbackSlot,
    ) {
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let mut scratch0 = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        let mut scratch1 = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        let osr_state = scratch1;
        Self::Move_Handle_HeapObject(
            this,
            scratch0,
            Handle::<HeapObject>::new_T_172::<FeedbackVector>(FeedbackVectorRef::object(
                &MaglevCompilationUnit::feedback(MaglevCompilationInfo::toplevel_compilation_unit(
                    Self::compilation_info(this),
                )),
            )),
        );
        Self::LoadByte(this, osr_state, FieldMemOperand(scratch0, offset_of!(FeedbackVector, osr_state_) as i32));
        let mut no_code_for_osr = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        if (*v8_flags.p()).maglev_osr.to_bool() {
            // In case we use maglev_osr, we need to explicitly know if there is
            // turbofan code waiting for us (i.e., ignore the
            // MaybeHasMaglevOsrCodeBit).
            MacroAssembler::DecodeField::<
                { MacroAssembler_DecodeField_da9e_shift },
                { MacroAssembler_DecodeField_da9e_mask },
            >(this as *mut MacroAssembler, osr_state);
        }
        // The quick initial OSR check. If it passes, we proceed on to more
        // expensive OSR logic.
        Self::CompareInt32AndJumpIf(
            this,
            osr_state,
            ReduceInterruptBudgetForLoop::loop_depth(node),
            kUnsignedGreaterThan,
            Self::MakeDeferredCode_fn_ref_9aee(
                this,
                Some(AttemptOnStackReplacement_plain),
                &raw mut no_code_for_osr,
                &raw mut node,
                &raw mut scratch0,
                &raw mut scratch1,
                &raw mut feedback_slot,
            ),
            Label::kFar,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut no_code_for_osr));
    }
}

#[inline]
pub unsafe fn SpaceAllocationTopAddress(alloc_type: AllocationType) -> IsolateFieldId {
    if alloc_type == allocation_type::kYoung {
        return isolate_field_id::kNewAllocationInfoTop;
    }
    isolate_field_id::kOldAllocationInfoTop
}

#[inline]
pub unsafe fn SpaceAllocationLimitAddress(alloc_type: AllocationType) -> IsolateFieldId {
    if alloc_type == allocation_type::kYoung {
        return isolate_field_id::kNewAllocationInfoLimit;
    }
    isolate_field_id::kOldAllocationInfoLimit
}

#[inline]
pub unsafe fn AllocateBuiltin(alloc_type: AllocationType) -> Builtin {
    if alloc_type == allocation_type::kYoung {
        return builtin::AllocateInYoungGeneration;
    }
    builtin::AllocateInOldGeneration
}

/// Label allowed to be passed to deferred code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLabelRef {
    pub label_: *mut Label,
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { label_: Zone::internal_New_T_102_41a51::<Label>(zone, Label::new()) }
    }

    #[inline]
    pub unsafe fn UnsafeFromLabelPointer(label: *mut Label) -> Self {
        // This is an unsafe operation, {label} must be zone allocated.
        Self::new_Label_ptr(label)
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Label { (*this).label_ }

    /// Unsafe constructor. {label} must be zone allocated.
    #[inline]
    pub unsafe fn new_Label_ptr(label: *mut Label) -> Self { Self { label_: label } }
}

/// The slot index is the offset from the frame pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSlot {
    pub index: i32,
}

/// Helper for generating the platform-specific parts of map comparison
/// operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapCompare {
    pub masm_: *mut MaglevAssembler,
    pub object_: Register,
    pub map_count_: usize,
    pub map_: Register,
}

impl MapCompare {
    #[inline]
    pub unsafe fn GetObject(this: *const Self) -> Register { (*this).object_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler {
    pub base: MacroAssembler,
    pub code_gen_state_: *mut MaglevCodeGenState,
    pub scratch_register_scope_: *mut MaglevAssembler_TemporaryRegisterScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_vtable {
    pub destroy: unsafe fn(*mut MaglevAssembler),
    pub delete: unsafe fn(*mut MaglevAssembler),
    pub AbortedCodeGeneration: unsafe fn(*mut MaglevAssembler),
    pub PatchInHeapNumberRequest: unsafe fn(*mut MaglevAssembler, usize, usize),
    pub LoadFromConstantsTable: unsafe fn(*mut MaglevAssembler, u8, i32),
    pub LoadRootRegisterOffset: unsafe fn(*mut MaglevAssembler, u8, isize),
    pub LoadRootRelative: unsafe fn(*mut MaglevAssembler, u8, i32),
    pub StoreRootRelative: unsafe fn(*mut MaglevAssembler, i32, u8),
    pub LoadRoot: unsafe fn(*mut MaglevAssembler, u8, RootIndex),
}

pub static MaglevAssembler_VTABLE: rt::Const<(rt::VTable<MaglevAssembler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssembler_vtable {
        destroy: MaglevAssembler::dtor,
        delete: |p0| unsafe {
            MaglevAssembler::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
        PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
            Assembler::PatchInHeapNumberRequest(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        LoadFromConstantsTable: |p0, p1, p2| unsafe {
            MacroAssembler::LoadFromConstantsTable(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        LoadRootRegisterOffset: |p0, p1, p2| unsafe {
            MacroAssembler::LoadRootRegisterOffset(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        LoadRootRelative: |p0, p1, p2| unsafe {
            MacroAssembler::LoadRootRelative(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        StoreRootRelative: |p0, p1, p2| unsafe {
            MacroAssembler::StoreRootRelative(p0 as *mut MacroAssembler, p1, rt::same_bytes(p2))
        },
        LoadRoot: |p0, p1, p2| unsafe { MacroAssembler::LoadRoot(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2) },
    },
},));

impl MaglevAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MacroAssembler::dtor(this as *mut MacroAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        code_gen_state: *mut MaglevCodeGenState,
    ) {
        MacroAssembler::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_8af1f(
            this as *mut MacroAssembler,
            isolate,
            variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_190ad(zone),
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
            unique_ptr_AssemblerBuffer::new_157(),
        );
        *(this as *mut *const rt::Table) = &raw const MaglevAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).code_gen_state_ = code_gen_state;
        (*this).scratch_register_scope_ = std::ptr::null_mut::<MaglevAssembler_TemporaryRegisterScope>();
    }

    #[inline]
    pub unsafe fn GetAllocatableRegisters() -> RegListBase<Register> { kAllocatableGeneralRegisters }

    #[inline]
    pub unsafe fn GetAllocatableDoubleRegisters() -> RegListBase<XMMRegister> { kAllocatableDoubleRegisters }

    #[inline]
    pub unsafe fn GetFramePointerOffsetForStackSlot_AllocatedOperand_ref(
        this: *mut Self,
        operand: AllocatedOperand,
    ) -> i32 {
        let mut index = operand.base.index();
        if operand.base.representation() != machine_representation::kTagged {
            index = index.wrapping_add(MaglevCodeGenState::tagged_slots(Self::code_gen_state(this)));
        }
        Self::GetFramePointerOffsetForStackSlot(this, index)
    }
}

pub const MaglevAssembler_LoadBitField_BitField_i32_0_10_load_size: i32 = size_of::<u32>() as i32;

pub const MaglevAssembler_LoadBitField_BitField_ElementsKind_2_6_u8_load_size: i32 = size_of::<u8>() as i32;

pub type MaglevAssembler_ValueIsCompressed = u32;
impl MaglevAssembler {
    pub const kValueIsDecompressed: MaglevAssembler_ValueIsCompressed = 0;
    pub const kValueIsCompressed: MaglevAssembler_ValueIsCompressed = 1;
}

pub type MaglevAssembler_ValueCanBeSmi = u32;
impl MaglevAssembler {
    pub const kValueCannotBeSmi: MaglevAssembler_ValueCanBeSmi = 0;
    pub const kValueCanBeSmi: MaglevAssembler_ValueCanBeSmi = 1;

    // Whether tagged constants (Smis, read-only roots and compressed heap
    // objects) can be stored as immediates, i.e. whether the overloads below are
    // implemented.

    pub const kSupportsStoreTaggedConstant: bool = true;
}

pub type MaglevAssembler_CharCodeMaskMode = i32;
pub mod maglev_assembler_char_code_mask_mode {
    pub const kValueIsInRange: i32 = 0;
    pub const kMustApplyMask: i32 = 1;
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(MaglevCodeGenState::broker(Self::code_gen_state(this)))
    }

    #[inline]
    pub unsafe fn code_gen_state(this: *const Self) -> *mut MaglevCodeGenState { (*this).code_gen_state_ }

    #[inline]
    pub unsafe fn safepoint_table_builder(this: *const Self) -> *mut MaglevSafepointTableBuilder {
        MaglevCodeGenState::safepoint_table_builder(Self::code_gen_state(this))
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut MaglevCompilationInfo {
        MaglevCodeGenState::compilation_info(Self::code_gen_state(this))
    }

    #[inline]
    pub unsafe fn scratch_register_scope(this: *const Self) -> *mut MaglevAssembler_TemporaryRegisterScope {
        (*this).scratch_register_scope_
    }

    #[inline]
    pub unsafe fn GetFramePointerOffsetForStackSlot(this: *mut Self, index: i32) -> i32 {
        StandardFrameConstants::kExpressionsOffset.wrapping_sub(index.wrapping_mul(kSystemPointerSize))
    }
}

/// Shared logic for per-architecture TemporaryRegisterScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope {
    pub masm_: *mut MaglevAssembler,
    pub prev_scope_: *mut MaglevAssembler_TemporaryRegisterScope,
    pub available_: RegListBase<Register>,
    pub available_double_: RegListBase<XMMRegister>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData {
    pub available_: RegListBase<Register>,
    pub available_double_: RegListBase<XMMRegister>,
}

impl MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, masm: *mut MaglevAssembler) {
        (*this).masm_ = masm;
        (*this).prev_scope_ = (*masm).scratch_register_scope_;
        if !(*masm).scratch_register_scope_.is_null() {
            (*this).available_ = (*((*this).prev_scope_ as *mut Self)).available_;
        } else {
            (*this).available_ = RegListBase::<Register>::new();
        }
        if !(*masm).scratch_register_scope_.is_null() {
            (*this).available_double_ = (*((*this).prev_scope_ as *mut Self)).available_double_;
        } else {
            (*this).available_double_ = RegListBase::<XMMRegister>::new();
        }
        (*(*this).masm_).scratch_register_scope_ = this as *mut MaglevAssembler_TemporaryRegisterScope;
    }

    #[inline]
    pub unsafe fn ctor_SavedData_ref(
        this: *mut Self,
        masm: *mut MaglevAssembler,
        saved_data: MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData,
    ) {
        (*this).masm_ = masm;
        (*this).prev_scope_ = (*masm).scratch_register_scope_;
        (*this).available_ = saved_data.available_;
        (*this).available_double_ = saved_data.available_double_;
        (*(*this).masm_).scratch_register_scope_ = this as *mut MaglevAssembler_TemporaryRegisterScope;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).masm_).scratch_register_scope_ = (*this).prev_scope_;
        // TODO(leszeks): Clear used registers.
    }

    #[inline]
    pub unsafe fn ResetToDefault(this: *mut Self) {
        (*this).available_ = RegListBase::<Register>::new();
        (*this).available_double_ = RegListBase::<XMMRegister>::new();
        MaglevAssembler_TemporaryRegisterScope::ResetToDefaultImpl(this as *mut MaglevAssembler_TemporaryRegisterScope);
    }

    #[inline]
    pub unsafe fn Acquire(this: *mut Self) -> Register {
        rt::check!(!(*this).available_.is_empty(), V8_Fatal, c"!available_.is_empty()");
        RegListBase::<Register>::internal_PopFirst_c2869(&raw mut (*this).available_)
    }

    #[inline]
    pub unsafe fn Include(this: *mut Self, list: RegListBase<Register>) {
        (*this).available_ = (*this).available_.op_or(list);
    }

    #[inline]
    pub unsafe fn AcquireDouble(this: *mut Self) -> XMMRegister {
        rt::check!(!(*this).available_double_.is_empty(), V8_Fatal, c"!available_double_.is_empty()");
        RegListBase::<XMMRegister>::internal_PopFirst_dc4eb(&raw mut (*this).available_double_)
    }

    #[inline]
    pub unsafe fn IncludeDouble(this: *mut Self, list: RegListBase<XMMRegister>) {
        (*this).available_double_ = (*this).available_double_.op_or(list);
    }

    #[inline]
    pub unsafe fn Available(this: *mut Self) -> RegListBase<Register> { (*this).available_ }

    #[inline]
    pub unsafe fn SetAvailable(this: *mut Self, list: RegListBase<Register>) { (*this).available_ = list; }

    #[inline]
    pub unsafe fn CopyForDeferBase(
        this: *mut Self,
    ) -> MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData {
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData {
            available_: (*this).available_,
            available_double_: (*this).available_double_,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveRegisterStateForCall {
    pub masm: *mut MaglevAssembler,
    pub snapshot_: RegisterSnapshot,
}

impl rt::Destroy for SaveRegisterStateForCall {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveRegisterStateForCall) { SaveRegisterStateForCall::dtor(this) }
}

impl SaveRegisterStateForCall {
    #[inline]
    pub unsafe fn new(masm: *mut MaglevAssembler, snapshot: RegisterSnapshot) -> Self {
        let this = Self { masm, snapshot_: snapshot };
        MacroAssembler::PushAll(masm as *mut MacroAssembler, this.snapshot_.live_registers);
        MacroAssembler::PushAll_RegListBase_XMMRegister(
            masm as *mut MacroAssembler,
            this.snapshot_.live_double_registers,
            kDoubleSize,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MacroAssembler::PopAll_RegListBase_XMMRegister(
            (*this).masm as *mut MacroAssembler,
            (*this).snapshot_.live_double_registers,
            kDoubleSize,
        );
        MacroAssembler::PopAll((*this).masm as *mut MacroAssembler, (*this).snapshot_.live_registers);
    }

    #[inline]
    pub unsafe fn DefineSafepoint(this: *mut Self) {
        // TODO(leszeks): Avoid emitting safepoints when there are no registers to
        // save.
        rt::local!(safepoint, MaglevSafepointTableBuilder_Safepoint);
        MaglevSafepointTableBuilder::DefineSafepoint(
            safepoint,
            MaglevAssembler::safepoint_table_builder((*this).masm),
            (*this).masm as *mut Assembler,
        );
        let _safepoint = rt::guard(safepoint);
        let mut pushed_reg_index: i32 = 0;
        let mut begin_1 = (*this).snapshot_.live_registers.begin();
        let end_1 = (*this).snapshot_.live_registers.end();
        while RegListBase_Iterator_::<Register>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<Register>::internal_op_deref_024c1(&raw mut begin_1);
            if (*this).snapshot_.live_tagged_registers.has(reg) {
                MaglevSafepointTableBuilder_Safepoint::DefineTaggedRegister(safepoint, pushed_reg_index);
            }
            pushed_reg_index = pushed_reg_index.wrapping_add(1);
            RegListBase_Iterator_::<Register>::internal_op_inc_39d95(&raw mut begin_1);
        }
        let num_double_slots =
            ((*this).snapshot_.live_double_registers.Count() as i32).wrapping_mul(kDoubleSize / kSystemPointerSize);
        MaglevSafepointTableBuilder_Safepoint::SetNumExtraSpillSlots(
            safepoint,
            pushed_reg_index.wrapping_add(num_double_slots) as u8,
        );
    }
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn new_MaglevAssembler_ptr(masm: *mut MaglevAssembler) -> Self {
        Self::new(MaglevCompilationInfo::zone(MaglevAssembler::compilation_info(masm)))
    }
}

impl MaglevAssembler {
    // ---
    // Deopt
    // ---

    #[inline]
    pub unsafe fn IsDeoptLabel(this: *mut Self, label: *mut Label) -> bool {
        let range_1 = MaglevCodeGenState::eager_deopts((*this).code_gen_state_);
        for deopt in rt::values(
            vector_EagerDeoptInfo_ptr::begin_const(range_1).__i_,
            vector_EagerDeoptInfo_ptr::end_const(range_1).__i_,
        ) {
            if DeoptInfo::deopt_entry_label(deopt as *mut DeoptInfo) == label {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5d84.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel::<CheckValueEqualsString>(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_Deopt(this: *mut Self, node: *mut Deopt, reason: DeoptimizeReason) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b87c.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel::<Deopt>(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4afe.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel::<Int32DivideWithOverflow>(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d46f6.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel::<Int32ModulusWithOverflow>(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9890d.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel::<ReduceInterruptBudgetForLoop>(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80cc6.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel::<TransitionElementsKindOrCheckMap>(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckJSDataViewBounds(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckJSDataViewBounds,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d2c5.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckJSDataViewBounds>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckNotHole(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNotHole,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e52dd.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckNotHole>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckNotUndefined(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNotUndefined,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_acdac.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckNotUndefined>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckNumber(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNumber,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27ad8.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckNumber>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckTypedArrayValid(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckTypedArrayValid,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_15980.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckTypedArrayValid>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckUint32IsSmi(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckUint32IsSmi,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89ca9.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckUint32IsSmi>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckValueEqualsString(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckValueEqualsString,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9be98.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckValueEqualsString>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_CheckedIntPtrToInt32(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckedIntPtrToInt32,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_401b0.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<CheckedIntPtrToInt32>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32AbsWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32AbsWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0df48.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32AbsWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32AddWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32AddWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ab7d.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32AddWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32DecrementWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32DecrementWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a412.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32DecrementWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32DivideWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32DivideWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4442a.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32DivideWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32IncrementWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32IncrementWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d873a.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32IncrementWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32ModulusWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32ModulusWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30320.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32ModulusWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32MultiplyWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32MultiplyWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52dc8.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32MultiplyWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32NegateWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32NegateWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f08aa.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32NegateWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIf_Int32SubtractWithOverflow(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut Int32SubtractWithOverflow,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f6e3.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel::<Int32SubtractWithOverflow>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2039.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckHeapObject>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e732.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckInstanceType>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35b9c.p() }),
        );
        Self::JumpIfSmi(
            this,
            object,
            Self::GetDeoptLabel::<CheckJSReceiverOrNullOrUndefined>(this, node, reason),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9546.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckMaps>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd1e6.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckMapsWithMigration>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99f61.p() }),
        );
        Self::JumpIfSmi(
            this,
            object,
            Self::GetDeoptLabel::<CheckMapsWithMigrationAndDeopt>(this, node, reason),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41a21.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckString>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6eac5.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckStringOrOddball>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2c691.p() }),
        );
        Self::JumpIfSmi(
            this,
            object,
            Self::GetDeoptLabel::<CheckStringOrStringWrapper>(this, node, reason),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8dc0a.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckSymbol>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1c29.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<CheckValueEqualsString>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ff90.p() }),
        );
        Self::JumpIfSmi(
            this,
            object,
            Self::GetDeoptLabel::<CheckedInternalizedString>(this, node, reason),
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfSmi_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dc416.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel::<MaybeGrowFastElements>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfNotSmi_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_976a7.p() }),
        );
        Self::JumpIfNotSmi(this, object, Self::GetDeoptLabel::<CheckSmi>(this, node, reason), Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptIfNotSmi_CheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        object: Register,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-- Jump to eager deopt".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23f1c.p() }),
        );
        Self::JumpIfNotSmi(this, object, Self::GetDeoptLabel::<CheckedSmiUntag>(this, node, reason), Label::kFar);
    }
}

/// Helpers for pushing arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepeatIterator_Register {
    pub val_: Register,
    pub count_: i32,
}

impl RepeatIterator_Register {
    #[inline]
    pub unsafe fn new(val: Register, count: i32) -> Self { Self { val_: val, count_: count } }

    #[inline]
    pub unsafe fn op_deref(self) -> Register { self.val_ }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).count_ = (*this).count_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn op_ne(self, that: Self) -> bool { self.count_ != that.count_ }
}

pub unsafe fn RepeatValue_Register(val: Register, count: i32) -> iterator_range<RepeatIterator_Register> {
    make_iterator_range::<RepeatIterator_Register>(
        RepeatIterator_Register::new(val, 0),
        RepeatIterator_Register::new(val, count),
    )
}

// General helpers.

#[inline]
pub unsafe fn ToCondition(cond: AssertCondition) -> Condition {
    match cond {
        assert_condition::kEqual => return kEqual,
        assert_condition::kNotEqual => return kNotEqual,
        assert_condition::kLessThan => return kLessThan,
        assert_condition::kLessThanEqual => return kLessThanEqual,
        assert_condition::kGreaterThan => return kGreaterThan,
        assert_condition::kGreaterThanEqual => return kGreaterThanEqual,
        assert_condition::kUnsignedLessThan => return kUnsignedLessThan,
        assert_condition::kUnsignedLessThanEqual => return kUnsignedLessThanEqual,
        assert_condition::kUnsignedGreaterThan => return kUnsignedGreaterThan,
        assert_condition::kUnsignedGreaterThanEqual => return kUnsignedGreaterThanEqual,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn ConditionFor(operation: Operation) -> Condition {
    match operation {
        operation::kEqual | operation::kStrictEqual => kEqual,
        operation::kLessThan => kLessThan,
        operation::kLessThanOrEqual => kLessThanEqual,
        operation::kGreaterThan => kGreaterThan,
        operation::kGreaterThanOrEqual => kGreaterThanEqual,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[inline]
pub unsafe fn UnsignedConditionFor(operation: Operation) -> Condition {
    match operation {
        operation::kEqual | operation::kStrictEqual => kEqual,
        operation::kLessThan => kUnsignedLessThan,
        operation::kLessThanOrEqual => kUnsignedLessThanEqual,
        operation::kGreaterThan => kUnsignedGreaterThan,
        operation::kGreaterThanOrEqual => kUnsignedGreaterThanEqual,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}
