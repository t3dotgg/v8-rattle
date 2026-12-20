// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-assembler-inl.h, src/maglev/maglev-assembler.cc, src/maglev/maglev-assembler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::PointerCompressionIsEnabled;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ranges::transform_view::{
    ranges_transform_view_iota_view_i32_i32_Lambda_5fc42, ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
};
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
use crate::lib::string_view::string_view;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u16, BitField_bool_1_1_u8, BitField_u32_8_24};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::template_utils::{
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_005bf,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_12319,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_20c2e,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_2a07b,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_40a8a,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_46809,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_674ed,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_8519b,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_8e70b,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_b033b,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_c33e8,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_c86c0,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_e1489,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_fcfc7,
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_ffb4c,
    base_tuple_for_each_with_index_tuple_Input_i32_i32_ref_Lambda_tuple_Input_i32_i32_ref_Lambda_ref_159_21aa9,
    base_tuple_for_each_with_index_tuple_Input_i32_i32_ref_Lambda_tuple_Input_i32_i32_ref_Lambda_ref_159_d8e50,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_5754f,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_5b06c,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_68ed4,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_7b787,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_a8272,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_bb3ea,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_dcdf7,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_e82c9,
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_f2381,
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_03941,
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_250de,
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_4fc8b,
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_946f4,
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_c0753,
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_d9ea7,
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_34fa9,
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_c16ac,
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_e0d80,
    tuple_drop_0_192b, tuple_drop_0_203f, tuple_drop_0_330a, tuple_drop_0_476f, tuple_drop_0_8445, tuple_drop_0_87fd,
    tuple_drop_0_91d6, tuple_drop_0_a8d1, tuple_drop_0_dd60, tuple_drop_0_tuple_Input_ref_ref,
    tuple_drop_0_tuple_Register_ref_ref, tuple_drop_0_tuple_XMMRegister_ref_ref, tuple_drop_0_tuple_ref,
    tuple_drop_1_0147, tuple_drop_1_0288, tuple_drop_1_07bb, tuple_drop_1_12c6, tuple_drop_1_1512, tuple_drop_1_2124,
    tuple_drop_1_22f9, tuple_drop_1_2308, tuple_drop_1_2fcf, tuple_drop_1_3644, tuple_drop_1_36ee, tuple_drop_1_3770,
    tuple_drop_1_40f4, tuple_drop_1_4889, tuple_drop_1_48c5, tuple_drop_1_4d7e, tuple_drop_1_4e58, tuple_drop_1_5ebb,
    tuple_drop_1_621c, tuple_drop_1_67c3, tuple_drop_1_67dd, tuple_drop_1_7425, tuple_drop_1_76ad, tuple_drop_1_77d1,
    tuple_drop_1_7a8a, tuple_drop_1_82d4, tuple_drop_1_875a, tuple_drop_1_8d05, tuple_drop_1_981e, tuple_drop_1_9b39,
    tuple_drop_1_a7a4, tuple_drop_1_bb58, tuple_drop_1_c030, tuple_drop_1_c48e, tuple_drop_1_c8a5, tuple_drop_1_cbc6,
    tuple_drop_1_ce3b, tuple_drop_1_de50, tuple_drop_1_tuple_Input_ref, tuple_drop_1_tuple_Input_ref_Input_ref_ref,
    tuple_drop_1_tuple_Register_ref, tuple_drop_1_tuple_XMMRegister_ref, tuple_drop_2_b393,
    tuple_drop_2_tuple_Handle_ScopeInfo_u32_ref, tuple_drop_2_tuple_Input_Input_ref,
    tuple_drop_2_tuple_Input_Tagged_Smi_ref, tuple_drop_2_tuple_Input_u32_ref,
    tuple_drop_2_tuple_Register_Register_ref, tuple_drop_3_16dc, tuple_drop_3_16ff, tuple_drop_3_1faf,
    tuple_drop_3_3ca3, tuple_drop_3_4070, tuple_drop_3_42d4, tuple_drop_3_4498, tuple_drop_3_9a9e, tuple_drop_3_cccb,
    tuple_drop_3_efba, tuple_drop_3_tuple_Input_Input_Input_ref, tuple_drop_3_tuple_Input_Input_Register_ref,
    tuple_drop_3_tuple_Input_i32_i32_ref, tuple_drop_4_0c13, tuple_drop_4_1ed1, tuple_drop_4_3483, tuple_drop_4_3925,
    tuple_drop_4_3bcd, tuple_drop_4_479c, tuple_drop_4_7c5c, tuple_drop_4_9b79, tuple_drop_4_bdaa, tuple_drop_4_cad2,
    tuple_drop_4_d41c, tuple_drop_4_f687, tuple_drop_4_ff6e, tuple_drop_4_tuple_Input_Input_i32_i32_ref,
    tuple_drop_5_4ef2, tuple_drop_5_5436, tuple_drop_5_5a39, tuple_drop_5_65be, tuple_drop_5_721a, tuple_drop_5_c2e9,
    tuple_drop_5_e7fd, tuple_for_each_with_index_0095, tuple_for_each_with_index_080f, tuple_for_each_with_index_0989,
    tuple_for_each_with_index_0fe2, tuple_for_each_with_index_1086, tuple_for_each_with_index_14ef,
    tuple_for_each_with_index_16fd, tuple_for_each_with_index_1ad9, tuple_for_each_with_index_1d38,
    tuple_for_each_with_index_1dd1, tuple_for_each_with_index_22c1, tuple_for_each_with_index_2417,
    tuple_for_each_with_index_2b94, tuple_for_each_with_index_30e4, tuple_for_each_with_index_31b0,
    tuple_for_each_with_index_3308, tuple_for_each_with_index_34b0, tuple_for_each_with_index_3776,
    tuple_for_each_with_index_3884, tuple_for_each_with_index_38c5, tuple_for_each_with_index_3e49,
    tuple_for_each_with_index_3ea8, tuple_for_each_with_index_4fed, tuple_for_each_with_index_50bd,
    tuple_for_each_with_index_5236, tuple_for_each_with_index_54e6, tuple_for_each_with_index_5aa7,
    tuple_for_each_with_index_5f95, tuple_for_each_with_index_6c38, tuple_for_each_with_index_6d1a,
    tuple_for_each_with_index_7396, tuple_for_each_with_index_758d, tuple_for_each_with_index_7beb,
    tuple_for_each_with_index_7e71, tuple_for_each_with_index_7f22, tuple_for_each_with_index_80e7,
    tuple_for_each_with_index_8288, tuple_for_each_with_index_8732, tuple_for_each_with_index_8cfc,
    tuple_for_each_with_index_8e88, tuple_for_each_with_index_93b2, tuple_for_each_with_index_9646,
    tuple_for_each_with_index_9e50, tuple_for_each_with_index_9fb2, tuple_for_each_with_index_a131,
    tuple_for_each_with_index_a677, tuple_for_each_with_index_a8f2, tuple_for_each_with_index_aa12,
    tuple_for_each_with_index_bb9a, tuple_for_each_with_index_c00c, tuple_for_each_with_index_ca4d,
    tuple_for_each_with_index_cf69, tuple_for_each_with_index_d5a5, tuple_for_each_with_index_d7bf,
    tuple_for_each_with_index_de10, tuple_for_each_with_index_df14, tuple_for_each_with_index_e0a8,
    tuple_for_each_with_index_e283, tuple_for_each_with_index_e352, tuple_for_each_with_index_e355,
    tuple_for_each_with_index_e92a, tuple_for_each_with_index_eb0b, tuple_for_each_with_index_ec98,
    tuple_for_each_with_index_eefe, tuple_for_each_with_index_f050, tuple_for_each_with_index_fd02,
    tuple_for_each_with_index_ff11, tuple_for_each_with_index_ff7b,
    tuple_for_each_with_index_tuple_Input_i32_Input_ref_Lambda, tuple_for_each_with_index_tuple_XMMRegister_ref_Lambda,
    tuple_head_0_c5b1, tuple_head_0_tuple_ref, tuple_head_1_55d6, tuple_head_1_c8f0, tuple_head_1_ed48,
    tuple_head_1_tuple_Input_ref, tuple_head_1_tuple_Register_ref, tuple_head_1_tuple_XMMRegister_ref,
    tuple_head_2_1b5d, tuple_head_2_tuple_Handle_ScopeInfo_u32_ref, tuple_head_2_tuple_Input_Input_ref,
    tuple_head_2_tuple_Input_Tagged_Smi_ref, tuple_head_2_tuple_Input_u32_ref,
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
    CallTrampolineDescriptor, CallWithSpreadDescriptor, ConstructForwardVarargsDescriptor,
    ConstructWithSpread_WithFeedbackDescriptor, Construct_WithFeedbackDescriptor, NewHeapNumberDescriptor,
    StaticCallInterfaceDescriptor_2431, StaticCallInterfaceDescriptor_2533, StaticCallInterfaceDescriptor_2c53,
    StaticCallInterfaceDescriptor_3c23, StaticCallInterfaceDescriptor_4725, StaticCallInterfaceDescriptor_49b3,
    StaticCallInterfaceDescriptor_5528, StaticCallInterfaceDescriptor_796c, StaticCallInterfaceDescriptor_7cbf,
    StaticCallInterfaceDescriptor_AllocateDescriptor, StaticCallInterfaceDescriptor_BigIntAddNoThrowDescriptor,
    StaticCallInterfaceDescriptor_BigIntBitwiseOrNoThrowDescriptor,
    StaticCallInterfaceDescriptor_BigIntDivideNoThrowDescriptor, StaticCallInterfaceDescriptor_BigIntEqualDescriptor,
    StaticCallInterfaceDescriptor_BigIntLessThanDescriptor,
    StaticCallInterfaceDescriptor_BigIntLessThanOrEqualDescriptor,
    StaticCallInterfaceDescriptor_BigIntModulusNoThrowDescriptor,
    StaticCallInterfaceDescriptor_BigIntMultiplyNoThrowDescriptor,
    StaticCallInterfaceDescriptor_BigIntShiftLeftNoThrowDescriptor,
    StaticCallInterfaceDescriptor_BigIntSubtractNoThrowDescriptor,
    StaticCallInterfaceDescriptor_BigIntUnaryMinusDescriptor,
    StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor, StaticCallInterfaceDescriptor_CallTrampolineDescriptor,
    StaticCallInterfaceDescriptor_CallWithArrayLikeDescriptor, StaticCallInterfaceDescriptor_CallWithSpreadDescriptor,
    StaticCallInterfaceDescriptor_CheckMaglevTypeDescriptor,
    StaticCallInterfaceDescriptor_Compare_WithFeedbackDescriptor,
    StaticCallInterfaceDescriptor_Construct_WithFeedbackDescriptor,
    StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor,
    StaticCallInterfaceDescriptor_DeletePropertyDescriptor, StaticCallInterfaceDescriptor_DetachContextCellDescriptor,
    StaticCallInterfaceDescriptor_FastNewClosureDescriptor, StaticCallInterfaceDescriptor_ForInNextDescriptor,
    StaticCallInterfaceDescriptor_ForInPrepareDescriptor, StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor,
    StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor, StaticCallInterfaceDescriptor_Int32ToStringDescriptor,
    StaticCallInterfaceDescriptor_KeyedLoadWithVectorDescriptor,
    StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor,
    StaticCallInterfaceDescriptor_LoadWithVectorDescriptor, StaticCallInterfaceDescriptor_NewHeapNumberDescriptor,
    StaticCallInterfaceDescriptor_NumberToStringDescriptor, StaticCallInterfaceDescriptor_SmiToStringDescriptor,
    StaticCallInterfaceDescriptor_StoreGlobalWithVectorDescriptor,
    StaticCallInterfaceDescriptor_StoreWithVectorDescriptor,
    StaticCallInterfaceDescriptor_StringAdd_NoMapCheckDescriptor, StaticCallInterfaceDescriptor_StringEqualDescriptor,
    StaticCallInterfaceDescriptor_StringIndexOfDescriptor, StaticCallInterfaceDescriptor_StringSubstringDescriptor,
    StaticCallInterfaceDescriptor_ToNameDescriptor, StaticCallInterfaceDescriptor_ToNumericDescriptor,
    StaticCallInterfaceDescriptor_ToObjectDescriptor, StaticCallInterfaceDescriptor_ToStringConvertSymbolDescriptor,
    StaticCallInterfaceDescriptor_ToStringDescriptor, StaticCallInterfaceDescriptor_TypeConversionDescriptor,
    StaticCallInterfaceDescriptor_b358, StaticCallInterfaceDescriptor_b490, StaticCallInterfaceDescriptor_b8d8,
    StaticCallInterfaceDescriptor_c82f, StaticCallInterfaceDescriptor_ce39, StaticCallInterfaceDescriptor_d8d1,
    StaticCallInterfaceDescriptor_e506, StaticCallInterfaceDescriptor_e559, StaticCallInterfaceDescriptor_ea08,
    StaticCallInterfaceDescriptor_eba0, StaticCallInterfaceDescriptor_f102, StaticCallInterfaceDescriptor_f523,
    StaticCallInterfaceDescriptor_fc6f, StaticCallInterfaceDescriptor_ffb2, TrustedPointerWriteBarrierDescriptor,
    WriteBarrierDescriptor, stack_argument_order,
};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::macro_assembler::comparison_mode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointTableBuilder, MaglevSafepointTableBuilder_Safepoint};
use crate::src::codegen::register::AreAliased_Register_Register_Register;
use crate::src::codegen::register_base::RegisterBase_Register_16;
use crate::src::codegen::reglist::{kAllocatableDoubleRegisters, kAllocatableGeneralRegisters};
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_Register_Iterator_, RegListBase_XMMRegister};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, NegateCondition, Operand, kEqual, kGreaterThan, kGreaterThanEqual, kLessThan, kLessThanEqual,
    kNotEqual, kUnsignedGreaterThan, kUnsignedGreaterThanEqual, kUnsignedLessThan, kUnsignedLessThanEqual,
};
use crate::src::codegen::x64::macro_assembler_x64::{FieldMemOperand, MacroAssembler};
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
use crate::src::copies::base::iterator::{
    iterator_range_RepeatIterator_Register, make_iterator_range_RepeatIterator_Register,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_Register};
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__vector::vector::vector_EagerDeoptInfo_ptr;
use crate::src::copies::lib::tuple::{
    __Cr_tuple_Register_ref_Register_ref_8ec84, apply_Lambda_016f, apply_Lambda_047b, apply_Lambda_234f,
    apply_Lambda_7af2, apply_Lambda_8a23, apply_Lambda_c686, apply_Lambda_e73c, apply_fn_ref_0669, apply_fn_ref_08a3,
    apply_fn_ref_0cb2, apply_fn_ref_0e0a, apply_fn_ref_0e7c, apply_fn_ref_17f9, apply_fn_ref_181d, apply_fn_ref_2673,
    apply_fn_ref_2e09, apply_fn_ref_320b, apply_fn_ref_3379, apply_fn_ref_3768, apply_fn_ref_3798, apply_fn_ref_3b12,
    apply_fn_ref_3cab, apply_fn_ref_3cd4, apply_fn_ref_46ec, apply_fn_ref_49ca, apply_fn_ref_4f01, apply_fn_ref_5b89,
    apply_fn_ref_6888, apply_fn_ref_6be5, apply_fn_ref_6db6, apply_fn_ref_769f, apply_fn_ref_791c, apply_fn_ref_7b0f,
    apply_fn_ref_7c50, apply_fn_ref_81c7, apply_fn_ref_8b20, apply_fn_ref_9bc7, apply_fn_ref_9f15, apply_fn_ref_a0b6,
    apply_fn_ref_a1e5, apply_fn_ref_aca8, apply_fn_ref_aeb6, apply_fn_ref_b0ed, apply_fn_ref_b933, apply_fn_ref_d761,
    apply_fn_ref_dd1c, apply_fn_ref_e15e, apply_fn_ref_e4f3, apply_fn_ref_f029, apply_fn_ref_f75b, apply_fn_ref_fde0,
    get_0_2310, get_0_241f, get_0_3a95, get_0_4084, get_0_4f56, get_0_5b29, get_0_6f04, get_0_b891, get_0_c6c8,
    get_0_ce39, get_0_dfb6, make_tuple_MaglevAssembler_ptr_ref, tuple_09b5, tuple_1af2, tuple_3902, tuple_51a2,
    tuple_56a8, tuple_7b02, tuple_7bad, tuple_7eb5, tuple_9581, tuple_9834, tuple_9cab, tuple_9ccf, tuple_9e1e,
    tuple_CheckDerivedConstructResult_ptr, tuple_Conversion_3164, tuple_Handle_FeedbackVector, tuple_Input_ref,
    tuple_Input_ref_12b2, tuple_Input_ref_182f, tuple_Input_ref_2a0c, tuple_Input_ref_2fd3, tuple_Input_ref_333e,
    tuple_Input_ref_3407, tuple_Input_ref_3b20, tuple_Input_ref_439f, tuple_Input_ref_57b9, tuple_Input_ref_6539,
    tuple_Input_ref_684a, tuple_Input_ref_7f6f, tuple_Input_ref_907e, tuple_Input_ref_Input_ref,
    tuple_Input_ref_Input_ref_Input_ref, tuple_Input_ref_Input_ref_Register_ref, tuple_Input_ref_Input_ref_u32_ref,
    tuple_Input_ref_Tagged_Smi_ref, tuple_Input_ref_a288, tuple_Input_ref_a3c0, tuple_Input_ref_a606,
    tuple_Input_ref_a7cc, tuple_Input_ref_b43e, tuple_Input_ref_ba12, tuple_Input_ref_c22c, tuple_Input_ref_cb8b,
    tuple_Input_ref_f246, tuple_Input_ref_fc71, tuple_Mode_3a5f, tuple_RegisterSnapshot_043c,
    tuple_RegisterSnapshot_0973, tuple_RegisterSnapshot_2c8f, tuple_RegisterSnapshot_4c92, tuple_RegisterSnapshot_52f3,
    tuple_RegisterSnapshot_5d7d, tuple_RegisterSnapshot_a153, tuple_Register_1cd8, tuple_Register_2717,
    tuple_Register_311b, tuple_Register_3245, tuple_Register_40e2, tuple_Register_6a49, tuple_Register_73a2,
    tuple_Register_ZoneLabelRef, tuple_Register_b27f, tuple_Register_c151, tuple_Register_cf59, tuple_Register_ref,
    tuple_Register_ref_551a, tuple_Register_ref_a90c, tuple_Register_ref_ba4c, tuple_ThrowIfNotCallable_ptr,
    tuple_ThrowIfNotSuperConstructor_ptr, tuple_ThrowReferenceErrorIfTdzHole_ptr,
    tuple_ThrowSuperNotCalledIfTdzHole_ptr, tuple_XMMRegister_c68c, tuple_XMMRegister_e29d, tuple_XMMRegister_ref,
    tuple_ZoneLabelRef_2566, tuple_ZoneLabelRef_5582, tuple_ZoneLabelRef_5dcb, tuple_ZoneLabelRef_6440,
    tuple_ZoneLabelRef_67f5, tuple_ZoneLabelRef_6cb9, tuple_ZoneLabelRef_9e23, tuple_ZoneLabelRef_9e85,
    tuple_ZoneLabelRef_Node_ptr, tuple_ZoneLabelRef_d467, tuple_ZoneLabelRef_e230, tuple_ZoneLabelRef_f195,
    tuple_ZoneLabelRef_f8d4, tuple_ZoneLabelRef_fbed, tuple_ZoneLabelRef_fd46, tuple_a753, tuple_bb99, tuple_cat_018e,
    tuple_cat_0345, tuple_cat_041e, tuple_cat_0509, tuple_cat_1cb2, tuple_cat_1d31, tuple_cat_206b, tuple_cat_2178,
    tuple_cat_3590, tuple_cat_3974, tuple_cat_3c01, tuple_cat_3e7a, tuple_cat_3f6f, tuple_cat_4532, tuple_cat_46bd,
    tuple_cat_4b72, tuple_cat_52e4, tuple_cat_56c7, tuple_cat_5ce1, tuple_cat_5e25, tuple_cat_5e72, tuple_cat_5ed1,
    tuple_cat_61d2, tuple_cat_6770, tuple_cat_6c96, tuple_cat_7115, tuple_cat_73d3, tuple_cat_7a46, tuple_cat_7d3c,
    tuple_cat_8003, tuple_cat_88e2, tuple_cat_8d37, tuple_cat_92a6, tuple_cat_9f5a, tuple_cat_9fca, tuple_cat_a789,
    tuple_cat_a92e, tuple_cat_ab67, tuple_cat_d1a2, tuple_cat_e434, tuple_cat_e458, tuple_cat_ecc6, tuple_cat_fbcf,
    tuple_cat_fe2d, tuple_f901,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::static_roots::StaticReadOnlyRoot;
use crate::src::handles::handles::{
    Handle_BytecodeArray, Handle_FeedbackCell, Handle_FeedbackVector, Handle_FunctionTemplateInfo, Handle_HeapObject,
    Handle_InternalizedString, Handle_Name, Handle_NativeContext, Handle_ObjectBoilerplateDescription,
    Handle_ScopeInfo, Handle_SharedFunctionInfo, Handle_String_,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::interpreter::bytecode_flags_and_tokens::{TestTypeOfFlags_LiteralFlag, test_type_of_flags_literal_flag};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{DeferredCodeInfo, MaglevCodeGenState, ToRegister_InstructionOperand_ref};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_ir::{
    AllocateElementsArray, AssertCondition, BigIntBinaryOperation, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    CheckCacheIndicesNotCleared, CheckDerivedConstructResult, CheckDerivedConstructResult_GenerateCode_Lambda,
    CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue, CheckHeapObject,
    CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap, CheckInstanceType,
    CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined,
    CheckMaps, CheckMapsWithAlreadyLoadedMap, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt,
    CheckMapsWithMigrationAndDeopt_GenerateCode_Lambda, CheckMapsWithMigration_GenerateCode_Lambda, CheckNotHole,
    CheckNotUndefined, CheckNumber, CheckSmi, CheckString, CheckStringOrOddball, CheckStringOrStringWrapper,
    CheckSymbol, CheckType, CheckTypedArrayBounds, CheckTypedArrayValid, CheckUint32IsSmi, CheckValue,
    CheckValueEqualsInt32, CheckValueEqualsString, CheckValueEqualsString_GenerateCode_Lambda, CheckedFloat64ToInt32,
    CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32,
    CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32, CheckedIntPtrToInt32,
    CheckedIntPtrToUint32, CheckedInternalizedString, CheckedInternalizedString_GenerateCode_Lambda,
    CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped,
    CheckedNumberToFloat64, CheckedNumberToInt32, CheckedObjectToIndex, CheckedObjectToIndex_GenerateCode_Lambda,
    CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32, CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64,
    CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32, CheckedSmiUntag, CheckedUint32ToInt32, ConstInput,
    Deopt, DeoptInfo, EagerDeoptInfo, ExceptionHandlerInfo, Float64Constant, FunctionEntryStackCheck,
    FunctionEntryStackCheck_GenerateCode_Lambda,
    GenerateTransitionElementsKind_TransitionElementsKindOrCheckMap_Lambda,
    GenerateTransitionElementsKind_TransitionElementsKind_Lambda, HandleNoHeapWritesInterrupt,
    HandleNoHeapWritesInterrupt_GenerateCode_Lambda, HasInPrototypeChain, HasInPrototypeChain_GenerateCode_Lambda,
    HoleyFloat64Constant, HoleyFloat64ToTagged_GenerateCode_Lambda, Input, Int32AbsWithOverflow, Int32AddWithOverflow,
    Int32Constant, Int32DecrementWithOverflow, Int32DivideWithOverflow, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32SubtractWithOverflow,
    Int32ToNumber, Int32ToNumber_GenerateCode_Lambda, IntPtrConstant, IntPtrToNumber,
    IntPtrToNumber_GenerateCode_Lambda, LazyDeoptInfo, LoadContextSlot, LoadContextSlot_GenerateCode_Lambda,
    LoadDictionaryField, LoadTaggedFieldByFieldIndex_GenerateCode_Lambda, MaybeGrowFastElements,
    MaybeGrowFastElements_GenerateCode_Lambda, MigrateMapIfNeeded, MigrateMapIfNeeded_GenerateCode_Lambda, Node,
    NodeBase, PolymorphicAccessInfo, ReduceInterruptBudgetForLoop, RegisterSnapshot, RootConstant,
    StoreContextSlotWithWriteBarrier, StoreContextSlotWithWriteBarrier_GenerateCode_Lambda, ThrowIfNotCallable,
    ThrowIfNotCallable_GenerateCode_Lambda, ThrowIfNotSuperConstructor, ThrowIfNotSuperConstructor_GenerateCode_Lambda,
    ThrowReferenceErrorIfTdzHole, ThrowReferenceErrorIfTdzHole_GenerateCode_Lambda,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole_GenerateCode_Lambda,
    ThrowSuperNotCalledIfTdzHole, ThrowSuperNotCalledIfTdzHole_GenerateCode_Lambda, ToNumberOrNumeric,
    ToNumberOrNumeric_GenerateCode_Lambda, TransitionElementsKindOrCheckMap, TruncateCheckedNumberOrOddballToInt32,
    Uint32Constant, Uint32ToNumber, Uint32ToNumber_GenerateCode_Lambda, ValueNode, assert_condition, check_type,
    opcode, value_representation,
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
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::{ContextCell, ContextCell_State};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    BIGINT_TYPE, FIRST_JS_RECEIVER_TYPE, FIRST_STRING_TYPE, FIXED_ARRAY_TYPE, InstanceType, LAST_STRING_TYPE,
    SYMBOL_TYPE, WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE,
};
use crate::src::objects::instance_type_checker::kStringMapUpperBound;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, root_index};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use std::mem::offset_of;

// Helper for copies by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_optional_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Builtin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_DeoptimizeReason {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_FeedbackSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Conversion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_TrustedPointerTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_XMMRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ReduceInterruptBudgetType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Mode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_CheckDerivedConstructResult_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_CheckMapsWithMigration_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_0539 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_CheckValueEqualsString_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_CheckedInternalizedString_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_CheckedObjectToIndex_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_FunctionEntryStackCheck_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_HandleNoHeapWritesInterrupt_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_HasInPrototypeChain_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Int32DivideWithOverflow_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Int32ModulusWithOverflow_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Int32ToNumber_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_IntPtrToNumber_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_LoadContextSlot_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_LoadDictionaryField_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ValueIsCompressed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_MapCompare {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_MaybeGrowFastElements_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_MigrateMapIfNeeded_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ReduceInterruptBudgetForLoop_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_RegisterSnapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_345c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ThrowIfNotCallable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ThrowIfNotSuperConstructor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ThrowReferenceErrorIfTdzHole_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_1683 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ThrowSuperNotCalledIfTdzHole_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ToNumberOrNumeric_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_Uint32ToNumber_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue_ZoneLabelRef {
    pub _empty: u8,
}

impl CopyForDeferredByValue_bool {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: bool) -> bool { node }
}

impl CopyForDeferredByValue_i32 {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: i32) -> i32 { node }
}

impl CopyForDeferredByValue_optional_Register {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: optional_Register) -> optional_Register {
        node
    }
}

impl CopyForDeferredByValue_Builtin {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: Builtin) -> Builtin { node }
}

impl CopyForDeferredByValue_DeoptimizeReason {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: DeoptimizeReason) -> DeoptimizeReason {
        node
    }
}

impl CopyForDeferredByValue_FeedbackSlot {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: FeedbackSlot) -> FeedbackSlot { node }
}

impl CopyForDeferredByValue_Conversion {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: Object_Conversion) -> Object_Conversion {
        node
    }
}

impl CopyForDeferredByValue_Register {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: Register) -> Register { node }
}

impl CopyForDeferredByValue_TrustedPointerTag {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: TrustedPointerTag) -> TrustedPointerTag {
        node
    }
}

impl CopyForDeferredByValue_XMMRegister {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: XMMRegister) -> XMMRegister { node }
}

impl CopyForDeferredByValue_MapRef {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: MapRef) -> MapRef { node }
}

impl CopyForDeferredByValue_ReduceInterruptBudgetType {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: ReduceInterruptBudgetType,
    ) -> ReduceInterruptBudgetType {
        node
    }
}

impl CopyForDeferredByValue_Mode {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    ) -> BuiltinStringPrototypeCharCodeOrCodePointAt_Mode {
        node
    }
}

impl CopyForDeferredByValue_CheckDerivedConstructResult_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut CheckDerivedConstructResult,
    ) -> *mut CheckDerivedConstructResult {
        node
    }
}

impl CopyForDeferredByValue_CheckMapsWithMigration_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut CheckMapsWithMigration,
    ) -> *mut CheckMapsWithMigration {
        node
    }
}

impl CopyForDeferredByValue_0539 {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> *mut CheckMapsWithMigrationAndDeopt {
        node
    }
}

impl CopyForDeferredByValue_CheckValueEqualsString_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut CheckValueEqualsString,
    ) -> *mut CheckValueEqualsString {
        node
    }
}

impl CopyForDeferredByValue_CheckedInternalizedString_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut CheckedInternalizedString,
    ) -> *mut CheckedInternalizedString {
        node
    }
}

impl CopyForDeferredByValue_CheckedObjectToIndex_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut CheckedObjectToIndex,
    ) -> *mut CheckedObjectToIndex {
        node
    }
}

impl CopyForDeferredByValue_FunctionEntryStackCheck_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut FunctionEntryStackCheck,
    ) -> *mut FunctionEntryStackCheck {
        node
    }
}

impl CopyForDeferredByValue_HandleNoHeapWritesInterrupt_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut HandleNoHeapWritesInterrupt,
    ) -> *mut HandleNoHeapWritesInterrupt {
        node
    }
}

impl CopyForDeferredByValue_HasInPrototypeChain_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut HasInPrototypeChain,
    ) -> *mut HasInPrototypeChain {
        node
    }
}

impl CopyForDeferredByValue_Int32DivideWithOverflow_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut Int32DivideWithOverflow,
    ) -> *mut Int32DivideWithOverflow {
        node
    }
}

impl CopyForDeferredByValue_Int32ModulusWithOverflow_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut Int32ModulusWithOverflow,
    ) -> *mut Int32ModulusWithOverflow {
        node
    }
}

impl CopyForDeferredByValue_Int32ToNumber_ptr {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: *mut Int32ToNumber) -> *mut Int32ToNumber {
        node
    }
}

impl CopyForDeferredByValue_IntPtrToNumber_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut IntPtrToNumber,
    ) -> *mut IntPtrToNumber {
        node
    }
}

impl CopyForDeferredByValue_LoadContextSlot_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut LoadContextSlot,
    ) -> *mut LoadContextSlot {
        node
    }
}

impl CopyForDeferredByValue_LoadDictionaryField_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut LoadDictionaryField,
    ) -> *mut LoadDictionaryField {
        node
    }
}

impl CopyForDeferredByValue_ValueIsCompressed {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: MaglevAssembler_ValueIsCompressed,
    ) -> MaglevAssembler_ValueIsCompressed {
        node
    }
}

impl CopyForDeferredByValue_MapCompare {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: MapCompare) -> MapCompare { node }
}

impl CopyForDeferredByValue_MaybeGrowFastElements_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut MaybeGrowFastElements,
    ) -> *mut MaybeGrowFastElements {
        node
    }
}

impl CopyForDeferredByValue_MigrateMapIfNeeded_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut MigrateMapIfNeeded,
    ) -> *mut MigrateMapIfNeeded {
        node
    }
}

impl CopyForDeferredByValue_Node_ptr {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: *mut Node) -> *mut Node { node }
}

impl CopyForDeferredByValue_ReduceInterruptBudgetForLoop_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> *mut ReduceInterruptBudgetForLoop {
        node
    }
}

impl CopyForDeferredByValue_RegisterSnapshot {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: RegisterSnapshot) -> RegisterSnapshot {
        node
    }
}

impl CopyForDeferredByValue_345c {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> *mut StoreContextSlotWithWriteBarrier {
        node
    }
}

impl CopyForDeferredByValue_ThrowIfNotCallable_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ThrowIfNotCallable,
    ) -> *mut ThrowIfNotCallable {
        node
    }
}

impl CopyForDeferredByValue_ThrowIfNotSuperConstructor_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ThrowIfNotSuperConstructor,
    ) -> *mut ThrowIfNotSuperConstructor {
        node
    }
}

impl CopyForDeferredByValue_ThrowReferenceErrorIfTdzHole_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> *mut ThrowReferenceErrorIfTdzHole {
        node
    }
}

impl CopyForDeferredByValue_1683 {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> *mut ThrowSuperAlreadyCalledIfNotTdzHole {
        node
    }
}

impl CopyForDeferredByValue_ThrowSuperNotCalledIfTdzHole_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> *mut ThrowSuperNotCalledIfTdzHole {
        node
    }
}

impl CopyForDeferredByValue_ToNumberOrNumeric_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut ToNumberOrNumeric,
    ) -> *mut ToNumberOrNumeric {
        node
    }
}

impl CopyForDeferredByValue_Uint32ToNumber_ptr {
    #[inline]
    pub unsafe fn Copy_(
        compilation_info: *mut MaglevCompilationInfo,
        node: *mut Uint32ToNumber,
    ) -> *mut Uint32ToNumber {
        node
    }
}

impl CopyForDeferredByValue_ZoneLabelRef {
    #[inline]
    pub unsafe fn Copy_(compilation_info: *mut MaglevCompilationInfo, node: ZoneLabelRef) -> ZoneLabelRef { node }
}

pub unsafe fn CopyForDeferred_Builtin(compilation_info: *mut MaglevCompilationInfo, value: Builtin) -> Builtin {
    CopyForDeferredByValue_Builtin::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_DeoptimizeReason(
    compilation_info: *mut MaglevCompilationInfo,
    value: DeoptimizeReason,
) -> DeoptimizeReason {
    CopyForDeferredByValue_DeoptimizeReason::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Conversion(
    compilation_info: *mut MaglevCompilationInfo,
    value: Object_Conversion,
) -> Object_Conversion {
    CopyForDeferredByValue_Conversion::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Register(compilation_info: *mut MaglevCompilationInfo, value: Register) -> Register {
    CopyForDeferredByValue_Register::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_CheckDerivedConstructResult_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut CheckDerivedConstructResult,
) -> *mut CheckDerivedConstructResult {
    CopyForDeferredByValue_CheckDerivedConstructResult_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_CheckMapsWithMigration_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut CheckMapsWithMigration,
) -> *mut CheckMapsWithMigration {
    CopyForDeferredByValue_CheckMapsWithMigration_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_13a1(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut CheckMapsWithMigrationAndDeopt,
) -> *mut CheckMapsWithMigrationAndDeopt {
    CopyForDeferredByValue_0539::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_CheckValueEqualsString_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut CheckValueEqualsString,
) -> *mut CheckValueEqualsString {
    CopyForDeferredByValue_CheckValueEqualsString_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_CheckedInternalizedString_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut CheckedInternalizedString,
) -> *mut CheckedInternalizedString {
    CopyForDeferredByValue_CheckedInternalizedString_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_CheckedObjectToIndex_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut CheckedObjectToIndex,
) -> *mut CheckedObjectToIndex {
    CopyForDeferredByValue_CheckedObjectToIndex_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_FunctionEntryStackCheck_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut FunctionEntryStackCheck,
) -> *mut FunctionEntryStackCheck {
    CopyForDeferredByValue_FunctionEntryStackCheck_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_HandleNoHeapWritesInterrupt_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut HandleNoHeapWritesInterrupt,
) -> *mut HandleNoHeapWritesInterrupt {
    CopyForDeferredByValue_HandleNoHeapWritesInterrupt_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_HasInPrototypeChain_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut HasInPrototypeChain,
) -> *mut HasInPrototypeChain {
    CopyForDeferredByValue_HasInPrototypeChain_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Int32DivideWithOverflow_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut Int32DivideWithOverflow,
) -> *mut Int32DivideWithOverflow {
    CopyForDeferredByValue_Int32DivideWithOverflow_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Int32ModulusWithOverflow_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut Int32ModulusWithOverflow,
) -> *mut Int32ModulusWithOverflow {
    CopyForDeferredByValue_Int32ModulusWithOverflow_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Int32ToNumber_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut Int32ToNumber,
) -> *mut Int32ToNumber {
    CopyForDeferredByValue_Int32ToNumber_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_IntPtrToNumber_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut IntPtrToNumber,
) -> *mut IntPtrToNumber {
    CopyForDeferredByValue_IntPtrToNumber_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_LoadContextSlot_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut LoadContextSlot,
) -> *mut LoadContextSlot {
    CopyForDeferredByValue_LoadContextSlot_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_LoadDictionaryField_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut LoadDictionaryField,
) -> *mut LoadDictionaryField {
    CopyForDeferredByValue_LoadDictionaryField_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_MaybeGrowFastElements_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut MaybeGrowFastElements,
) -> *mut MaybeGrowFastElements {
    CopyForDeferredByValue_MaybeGrowFastElements_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_MigrateMapIfNeeded_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut MigrateMapIfNeeded,
) -> *mut MigrateMapIfNeeded {
    CopyForDeferredByValue_MigrateMapIfNeeded_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_fe3e(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut StoreContextSlotWithWriteBarrier,
) -> *mut StoreContextSlotWithWriteBarrier {
    CopyForDeferredByValue_345c::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ThrowIfNotCallable_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ThrowIfNotCallable,
) -> *mut ThrowIfNotCallable {
    CopyForDeferredByValue_ThrowIfNotCallable_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ThrowIfNotSuperConstructor_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ThrowIfNotSuperConstructor,
) -> *mut ThrowIfNotSuperConstructor {
    CopyForDeferredByValue_ThrowIfNotSuperConstructor_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ThrowReferenceErrorIfTdzHole_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ThrowReferenceErrorIfTdzHole,
) -> *mut ThrowReferenceErrorIfTdzHole {
    CopyForDeferredByValue_ThrowReferenceErrorIfTdzHole_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_c0b2(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
) -> *mut ThrowSuperAlreadyCalledIfNotTdzHole {
    CopyForDeferredByValue_1683::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ThrowSuperNotCalledIfTdzHole_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ThrowSuperNotCalledIfTdzHole,
) -> *mut ThrowSuperNotCalledIfTdzHole {
    CopyForDeferredByValue_ThrowSuperNotCalledIfTdzHole_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ToNumberOrNumeric_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ToNumberOrNumeric,
) -> *mut ToNumberOrNumeric {
    CopyForDeferredByValue_ToNumberOrNumeric_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Uint32ToNumber_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut Uint32ToNumber,
) -> *mut Uint32ToNumber {
    CopyForDeferredByValue_Uint32ToNumber_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_bool(compilation_info: *mut MaglevCompilationInfo, value: bool) -> bool {
    CopyForDeferredByValue_bool::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_i32(compilation_info: *mut MaglevCompilationInfo, value: i32) -> i32 {
    CopyForDeferredByValue_i32::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_optional_Register(
    compilation_info: *mut MaglevCompilationInfo,
    value: optional_Register,
) -> optional_Register {
    CopyForDeferredByValue_optional_Register::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Builtin_134(compilation_info: *mut MaglevCompilationInfo, value: Builtin) -> Builtin {
    CopyForDeferredByValue_Builtin::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_FeedbackSlot(
    compilation_info: *mut MaglevCompilationInfo,
    value: FeedbackSlot,
) -> FeedbackSlot {
    CopyForDeferredByValue_FeedbackSlot::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Register_134(compilation_info: *mut MaglevCompilationInfo, value: Register) -> Register {
    CopyForDeferredByValue_Register::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_TrustedPointerTag(
    compilation_info: *mut MaglevCompilationInfo,
    value: TrustedPointerTag,
) -> TrustedPointerTag {
    CopyForDeferredByValue_TrustedPointerTag::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_XMMRegister(
    compilation_info: *mut MaglevCompilationInfo,
    value: XMMRegister,
) -> XMMRegister {
    CopyForDeferredByValue_XMMRegister::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ReduceInterruptBudgetType(
    compilation_info: *mut MaglevCompilationInfo,
    value: ReduceInterruptBudgetType,
) -> ReduceInterruptBudgetType {
    CopyForDeferredByValue_ReduceInterruptBudgetType::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_Mode(
    compilation_info: *mut MaglevCompilationInfo,
    value: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
) -> BuiltinStringPrototypeCharCodeOrCodePointAt_Mode {
    CopyForDeferredByValue_Mode::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ValueIsCompressed(
    compilation_info: *mut MaglevCompilationInfo,
    value: MaglevAssembler_ValueIsCompressed,
) -> MaglevAssembler_ValueIsCompressed {
    CopyForDeferredByValue_ValueIsCompressed::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_MapCompare(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut MapCompare,
) -> MapCompare {
    CopyForDeferredByValue_MapCompare::Copy_(compilation_info, *value)
}

pub unsafe fn CopyForDeferred_Node_ptr(compilation_info: *mut MaglevCompilationInfo, value: *mut Node) -> *mut Node {
    CopyForDeferredByValue_Node_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ReduceInterruptBudgetForLoop_ptr(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut ReduceInterruptBudgetForLoop,
) -> *mut ReduceInterruptBudgetForLoop {
    CopyForDeferredByValue_ReduceInterruptBudgetForLoop_ptr::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_RegisterSnapshot(
    compilation_info: *mut MaglevCompilationInfo,
    value: RegisterSnapshot,
) -> RegisterSnapshot {
    CopyForDeferredByValue_RegisterSnapshot::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_ZoneLabelRef(
    compilation_info: *mut MaglevCompilationInfo,
    value: ZoneLabelRef,
) -> ZoneLabelRef {
    CopyForDeferredByValue_ZoneLabelRef::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_i32_139(compilation_info: *mut MaglevCompilationInfo, value: i32) -> i32 {
    CopyForDeferredByValue_i32::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_MapRef(compilation_info: *mut MaglevCompilationInfo, value: MapRef) -> MapRef {
    CopyForDeferredByValue_MapRef::Copy_(compilation_info, value)
}

pub unsafe fn CopyForDeferred_RegisterSnapshot_139(
    compilation_info: *mut MaglevCompilationInfo,
    value: RegisterSnapshot,
) -> RegisterSnapshot {
    CopyForDeferredByValue_RegisterSnapshot::Copy_(compilation_info, value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_9b42a {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_d2518, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_d2518 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    pub args: tuple_ZoneLabelRef_d467,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_32a1b: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_9b42a>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_9b42a {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d2518::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_b861d {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_b95f9, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_b95f9 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    pub args: tuple_Register_6a49,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_577a1: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_b861d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_b861d {
        Generate: detail_DeferredCodeInfoImpl_Lambda_b95f9::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_bc91c {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_baf0c, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_baf0c {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    pub args: tuple_Register_6a49,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_e54bf: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_bc91c>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_bc91c {
        Generate: detail_DeferredCodeInfoImpl_Lambda_baf0c::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_3b645 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_6cb66, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_6cb66 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    pub args: tuple_Register_40e2,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_80e1a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_3b645>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_3b645 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_6cb66::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_12e5e {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_a9bde, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_c4346 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_3ef32, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_a9bde {
    pub base: DeferredCodeInfo,
    pub function: Option<
        unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    >,
    pub args: tuple_ZoneLabelRef_5dcb,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_3ef32 {
    pub base: DeferredCodeInfo,
    pub function:
        Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed)>,
    pub args: tuple_ZoneLabelRef_9e85,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_ce552: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_12e5e>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_12e5e {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a9bde::Generate,
    },
},));

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_ba639: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c4346>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c4346 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_3ef32::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_a3b96 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_21f23, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_21f23 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    pub args: tuple_ZoneLabelRef_2566,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_02f43: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_a3b96>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_a3b96 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_21f23::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_6084a {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_82fe9, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_82fe9 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    pub args: tuple_ZoneLabelRef_fbed,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_b6afe: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_6084a>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_6084a {
        Generate: detail_DeferredCodeInfoImpl_Lambda_82fe9::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_d9846 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_351d2, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_351d2 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
    pub args: tuple_Register_c151,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_e329b: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_d9846>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_d9846 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_351d2::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_84299 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_3496c, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_3496c {
    pub base: DeferredCodeInfo,
    pub function:
        Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    pub args: tuple_RegisterSnapshot_043c,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_4587a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_84299>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_84299 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_3496c::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_c6dd8 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_19b27, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_19b27 {
    pub base: DeferredCodeInfo,
    pub function:
        Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    pub args: tuple_RegisterSnapshot_a153,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_d5192: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c6dd8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c6dd8 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_19b27::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_1b9d9 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_69740, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_69740 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    pub args: tuple_RegisterSnapshot_5d7d,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_1eab0: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_1b9d9>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_1b9d9 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_69740::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_4ba28 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_f50a8, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_f50a8 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    pub args: tuple_Register_cf59,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_7fb15: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_4ba28>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_4ba28 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_f50a8::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_82e76 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_1e757, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_1e757 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    pub args: tuple_Register_b27f,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_f7871: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_82e76>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_82e76 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_1e757::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_9a352 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_8eb36, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_8eb36 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, DeoptimizeReason)>,
    pub args: tuple_7b02,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_236a3: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_9a352>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_9a352 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_8eb36::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_ed646 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_feee7, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_feee7 {
    pub base: DeferredCodeInfo,
    pub function:
        Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>,
    pub args: tuple_Register_2717,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_6972a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_ed646>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_ed646 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_feee7::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_e0808 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_d3db8, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_d3db8 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
    pub args: tuple_CheckDerivedConstructResult_ptr,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_a0f89: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e0808>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e0808 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d3db8::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_1ce6c {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_896d3, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_896d3 {
    pub base: DeferredCodeInfo,
    pub function: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    pub args: tuple_RegisterSnapshot_0973,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_09109: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_1ce6c>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_1ce6c {
        Generate: detail_DeferredCodeInfoImpl_Lambda_896d3::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_435f2 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_14c67, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_14c67 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
    pub args: tuple_ZoneLabelRef_f195,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_f0277: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_435f2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_435f2 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_14c67::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_e58e0 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_a5e8c, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_a5e8c {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
    pub args: tuple_Register_73a2,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_53da8: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e58e0>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e58e0 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a5e8c::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_f2fe6 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_04300, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_04300 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
    pub args: tuple_Register_1cd8,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_ea275: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f2fe6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f2fe6 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_04300::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_f77f1 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_7fbc9, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_7fbc9 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
    pub args: tuple_Register_3245,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_d03c0: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f77f1>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f77f1 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_7fbc9::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_48008 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_e36f5, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_e36f5 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
    pub args: tuple_Register_ZoneLabelRef,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_1d826: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_48008>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_48008 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_e36f5::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_f4159 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_b916e, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_b916e {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, Object_Conversion, u8, u8, *mut ToNumberOrNumeric, usize)>,
    pub args: tuple_Conversion_3164,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_0c023: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f4159>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f4159 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_b916e::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_d66b4 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_2eff9, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_2eff9 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
    pub args: tuple_ThrowReferenceErrorIfTdzHole_ptr,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_aeb52: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_d66b4>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_d66b4 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_2eff9::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_747fe {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_0b099, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_0b099 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
    pub args: tuple_ThrowSuperNotCalledIfTdzHole_ptr,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_9c779: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_747fe>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_747fe {
        Generate: detail_DeferredCodeInfoImpl_Lambda_0b099::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_71b8b {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_a3ffe, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_a3ffe {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
    pub args: tuple_9e1e,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_02230: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_71b8b>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_71b8b {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a3ffe::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_e4d87 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_97260, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_97260 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
    pub args: tuple_ThrowIfNotCallable_ptr,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_9d980: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e4d87>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e4d87 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_97260::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_e067f {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_fcd64, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_fcd64 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
    pub args: tuple_ThrowIfNotSuperConstructor_ptr,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_5cab3: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e067f>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e067f {
        Generate: detail_DeferredCodeInfoImpl_Lambda_fcd64::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_05fc3 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_a0a88, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_a0a88 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    pub args: tuple_ZoneLabelRef_fd46,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_de08b: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_05fc3>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_05fc3 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_a0a88::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_0491d {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_3535b, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_17e8b {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_b787d, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_3535b {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    pub args: tuple_Register_311b,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_b787d {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    pub args: tuple_Register_311b,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_880f6: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_0491d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_0491d {
        Generate: detail_DeferredCodeInfoImpl_Lambda_3535b::Generate,
    },
},));

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_d6d04: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_17e8b>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_17e8b {
        Generate: detail_DeferredCodeInfoImpl_Lambda_b787d::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_c74f6 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_4f35e, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_4f35e {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
    pub args: tuple_ZoneLabelRef_Node_ptr,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_a3e78: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c74f6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c74f6 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_4f35e::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_97e38 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_0bf56, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_0bf56 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    pub args: tuple_XMMRegister_c68c,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_3809a: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_97e38>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_97e38 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_0bf56::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_e0b76 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_e9484, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_e9484 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    pub args: tuple_XMMRegister_c68c,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_5ab6f: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_e0b76>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_e0b76 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_e9484::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_275ff {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_ab1a9, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_ab1a9 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    pub args: tuple_RegisterSnapshot_4c92,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_385a5: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_275ff>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_275ff {
        Generate: detail_DeferredCodeInfoImpl_Lambda_ab1a9::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_268d8 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_dabb1, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_dabb1 {
    pub base: DeferredCodeInfo,
    pub function: Option<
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
    pub args: tuple_Mode_3a5f,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_c1b12: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_268d8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_268d8 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_dabb1::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_4e1fa {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_63de3, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_63de3 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
    pub args: tuple_XMMRegister_e29d,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_a8827: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_4e1fa>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_4e1fa {
        Generate: detail_DeferredCodeInfoImpl_Lambda_63de3::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_5d618 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_cb3aa, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_cb3aa {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
    pub args: tuple_ZoneLabelRef_6cb9,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_7cb7d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_5d618>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_5d618 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_cb3aa::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_c4da1 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_d6650, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_d6650 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
    pub args: tuple_ZoneLabelRef_5582,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_7a92d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_c4da1>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_c4da1 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d6650::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_1badc {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_d8f4b, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_d8f4b {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
    pub args: tuple_ZoneLabelRef_e230,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_2f684: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_1badc>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_1badc {
        Generate: detail_DeferredCodeInfoImpl_Lambda_d8f4b::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_50800 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_38333, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_38333 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
    pub args: tuple_ZoneLabelRef_9e23,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_0f09d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_50800>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_50800 {
        Generate: detail_DeferredCodeInfoImpl_Lambda_38333::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_vtable_f40fd {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_Lambda_89e1b, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_Lambda_89e1b {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
    pub args: tuple_ZoneLabelRef_67f5,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_Lambda_VTABLE_40b83: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_Lambda_vtable_f40fd>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_Lambda_vtable_f40fd {
        Generate: detail_DeferredCodeInfoImpl_Lambda_89e1b::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_vtable_12794 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_fn_ref_ee403, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_ee403 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    pub args: tuple_RegisterSnapshot_52f3,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_1b914: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_12794>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_12794 {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_ee403::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_vtable_7d680 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_fn_ref_f5983, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_f5983 {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    pub args: tuple_RegisterSnapshot_2c8f,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_ed1ce: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_7d680>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_7d680 {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_f5983::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_vtable_479ca {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_fn_ref_1674b, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_1674b {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, ReduceInterruptBudgetType)>,
    pub args: tuple_ZoneLabelRef_f8d4,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_e176d: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_479ca>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_479ca {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_1674b::Generate,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_vtable_fde73 {
    pub Generate: unsafe fn(*mut detail_DeferredCodeInfoImpl_fn_ref_8622a, *mut MaglevAssembler),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_DeferredCodeInfoImpl_fn_ref_8622a {
    pub base: DeferredCodeInfo,
    pub function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    pub args: tuple_ZoneLabelRef_6440,
    pub deferred_scratch_: MaglevAssembler_TemporaryRegisterScope_SavedData,
}

pub static detail_DeferredCodeInfoImpl_fn_ref_VTABLE_cfa90: rt::Const<(
    rt::VTable<detail_DeferredCodeInfoImpl_fn_ref_vtable_fde73>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: detail_DeferredCodeInfoImpl_fn_ref_vtable_fde73 {
        Generate: detail_DeferredCodeInfoImpl_fn_ref_8622a::Generate,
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_RegisterSnapshot(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_32a1b.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_577a1.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_e54bf.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_80e1a.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_i32(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_RegisterSnapshot(compilation_info, args_8),
                CopyForDeferred_ValueIsCompressed(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_ce552.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_RegisterSnapshot(compilation_info, args_8),
                CopyForDeferred_ValueIsCompressed(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_ba639.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_i32(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_RegisterSnapshot(compilation_info, args_8),
                CopyForDeferred_TrustedPointerTag(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_02f43.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_FunctionEntryStackCheck_ptr(compilation_info, args_5),
                CopyForDeferred_Builtin_134(compilation_info, args_6),
                CopyForDeferred_i32_139(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_b6afe.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_CheckedObjectToIndex_ptr(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_e329b.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot_139(compilation_info, args),
                &mut CopyForDeferred_MapCompare(compilation_info, args_5),
                CopyForDeferred_13a1(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_4587a.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                &mut CopyForDeferred_MapCompare(compilation_info, args_6),
                CopyForDeferred_CheckMapsWithMigration_ptr(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_d5192.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_MigrateMapIfNeeded_ptr(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_1eab0.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_LoadContextSlot_ptr(compilation_info, args_6),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_7fb15.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_RegisterSnapshot_139(compilation_info, args_7),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_f7871.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_CheckValueEqualsString_ptr(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                CopyForDeferred_DeoptimizeReason(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_236a3.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_fe3e(compilation_info, args_8),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_9),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_10),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_6972a.0.0.slots as *const rt::Table;
        this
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
            args: tuple_CheckDerivedConstructResult_ptr::new_76ff(CopyForDeferred_CheckDerivedConstructResult_ptr(
                compilation_info,
                args,
            )),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_a0f89.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot_139(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_Register_134(compilation_info, args_8),
                CopyForDeferred_Register_134(compilation_info, args_9),
                CopyForDeferred_HasInPrototypeChain_ptr(compilation_info, args_10),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_11),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_12),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_09109.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_MaybeGrowFastElements_ptr(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_f0277.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register(compilation_info, args_6),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_7),
                CopyForDeferred_Int32ToNumber_ptr(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_53da8.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_Uint32ToNumber_ptr(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_ea275.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_IntPtrToNumber_ptr(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_d03c0.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_1d826.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Conversion(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_ToNumberOrNumeric_ptr(compilation_info, args_7),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_0c023.0.0.slots as *const rt::Table;
        this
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
            args: tuple_ThrowReferenceErrorIfTdzHole_ptr::new_3346(CopyForDeferred_ThrowReferenceErrorIfTdzHole_ptr(
                compilation_info,
                args,
            )),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_aeb52.0.0.slots as *const rt::Table;
        this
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
            args: tuple_ThrowSuperNotCalledIfTdzHole_ptr::new_c266(CopyForDeferred_ThrowSuperNotCalledIfTdzHole_ptr(
                compilation_info,
                args,
            )),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_9c779.0.0.slots as *const rt::Table;
        this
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
            args: tuple_9e1e::new_19d4(CopyForDeferred_c0b2(compilation_info, args)),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_02230.0.0.slots as *const rt::Table;
        this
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
            args: tuple_ThrowIfNotCallable_ptr::new_ThrowIfNotCallable_ptr_0(CopyForDeferred_ThrowIfNotCallable_ptr(
                compilation_info,
                args,
            )),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_9d980.0.0.slots as *const rt::Table;
        this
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
            args: tuple_ThrowIfNotSuperConstructor_ptr::new_ThrowIfNotSuperConstructor_ptr_0(
                CopyForDeferred_ThrowIfNotSuperConstructor_ptr(compilation_info, args),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_5cab3.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_CheckedInternalizedString_ptr(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_de08b.0.0.slots as *const rt::Table;
        this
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
        args_10: optional_Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_311b::new_Register_25ea(
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_RegisterSnapshot_139(compilation_info, args_6),
                CopyForDeferred_MapRef(compilation_info, args_7),
                CopyForDeferred_bool(compilation_info, args_8),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_9),
                CopyForDeferred_optional_Register(compilation_info, args_10),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_880f6.0.0.slots as *const rt::Table;
        this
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
        args_10: optional_Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_Register_311b::new_Register_25ea(
                CopyForDeferred_Register_134(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_RegisterSnapshot_139(compilation_info, args_6),
                CopyForDeferred_MapRef(compilation_info, args_7),
                CopyForDeferred_bool(compilation_info, args_8),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_9),
                CopyForDeferred_optional_Register(compilation_info, args_10),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_d6d04.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_HandleNoHeapWritesInterrupt_ptr(compilation_info, args_5),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_a3e78.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_XMMRegister(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_3809a.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_XMMRegister(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_5ab6f.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_Register_134(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_385a5.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_Mode(compilation_info, args),
                CopyForDeferred_RegisterSnapshot(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_Register_134(compilation_info, args_8),
                CopyForDeferred_Register_134(compilation_info, args_9),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_c1b12.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_XMMRegister(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_a8827.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_LoadDictionaryField_ptr(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_Register_134(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_7cb7d.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_7a92d.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Int32ModulusWithOverflow_ptr(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_2f684.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Int32ModulusWithOverflow_ptr(compilation_info, args_7),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_0f09d.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Int32DivideWithOverflow_ptr(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_Lambda_VTABLE_40b83.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Builtin(compilation_info, args_6),
                CopyForDeferred_i32(compilation_info, args_7),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_1b914.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_RegisterSnapshot(compilation_info, args),
                CopyForDeferred_Register_134(compilation_info, args_5),
                CopyForDeferred_Builtin(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_ZoneLabelRef(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_ed1ce.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_Node_ptr(compilation_info, args_5),
                CopyForDeferred_ReduceInterruptBudgetType(compilation_info, args_6),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_e176d.0.0.slots as *const rt::Table;
        this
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
                CopyForDeferred_ZoneLabelRef(compilation_info, args),
                CopyForDeferred_ReduceInterruptBudgetForLoop_ptr(compilation_info, args_5),
                CopyForDeferred_Register_134(compilation_info, args_6),
                CopyForDeferred_Register_134(compilation_info, args_7),
                CopyForDeferred_FeedbackSlot(compilation_info, args_8),
            ),
            deferred_scratch_: deferred_scratch,
        };
        this.base.vptr = &raw const detail_DeferredCodeInfoImpl_fn_ref_VTABLE_cfa90.0.0.slots as *const rt::Table;
        this
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d2518 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_17f9(
            (*this).function,
            &mut tuple_cat_a92e(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_b95f9 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_49ca(
            (*this).function,
            &mut tuple_cat_7115(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_baf0c {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_49ca(
            (*this).function,
            &mut tuple_cat_7115(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_6cb66 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_9bc7(
            (*this).function,
            &mut tuple_cat_3e7a(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a9bde {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_f029(
            (*this).function,
            &mut tuple_cat_d1a2(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_3ef32 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_7b0f(
            (*this).function,
            &mut tuple_cat_8003(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_21f23 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_2673(
            (*this).function,
            &mut tuple_cat_8d37(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_82fe9 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3b12(
            (*this).function,
            &mut tuple_cat_46bd(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_351d2 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_81c7(
            (*this).function,
            &mut tuple_cat_6c96(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_3496c {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_791c(
            (*this).function,
            &mut tuple_cat_fe2d(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_19b27 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_a1e5(
            (*this).function,
            &mut tuple_cat_041e(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_69740 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_08a3(
            (*this).function,
            &mut tuple_cat_9f5a(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_f50a8 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_aca8(
            (*this).function,
            &mut tuple_cat_88e2(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_1e757 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_0669(
            (*this).function,
            &mut tuple_cat_e458(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_8eb36 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_0e0a(
            (*this).function,
            &mut tuple_cat_3974(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_feee7 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_fde0(
            (*this).function,
            &mut tuple_cat_206b(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d3db8 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_a0b6(
            (*this).function,
            &mut tuple_cat_fbcf(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_896d3 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_320b(
            (*this).function,
            &mut tuple_cat_3f6f(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_14c67 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3798(
            (*this).function,
            &mut tuple_cat_56c7(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a5e8c {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_e15e(
            (*this).function,
            &mut tuple_cat_6770(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_04300 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_2e09(
            (*this).function,
            &mut tuple_cat_1cb2(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_7fbc9 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_769f(
            (*this).function,
            &mut tuple_cat_018e(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_e36f5 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_6db6(
            (*this).function,
            &mut tuple_cat_5e25(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_b916e {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_5b89(
            (*this).function,
            &mut tuple_cat_3590(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_2eff9 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_46ec(
            (*this).function,
            &mut tuple_cat_ecc6(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_0b099 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_aeb6(
            (*this).function,
            &mut tuple_cat_2178(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a3ffe {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_e4f3(
            (*this).function,
            &mut tuple_cat_7a46(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_97260 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3cab(
            (*this).function,
            &mut tuple_cat_3c01(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_fcd64 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_4f01(
            (*this).function,
            &mut tuple_cat_7d3c(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_a0a88 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_7c50(
            (*this).function,
            &mut tuple_cat_0509(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_3535b {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3768(
            (*this).function,
            &mut tuple_cat_52e4(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_b787d {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3768(
            (*this).function,
            &mut tuple_cat_52e4(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_4f35e {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_f75b(
            (*this).function,
            &mut tuple_cat_5ed1(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_0bf56 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_0e7c(
            (*this).function,
            &mut tuple_cat_73d3(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_e9484 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_0e7c(
            (*this).function,
            &mut tuple_cat_73d3(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_ab1a9 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_b933(
            (*this).function,
            &mut tuple_cat_9fca(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_dabb1 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_dd1c(
            (*this).function,
            &mut tuple_cat_1d31(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_63de3 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_d761(
            (*this).function,
            &mut tuple_cat_92a6(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_cb3aa {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3379(
            (*this).function,
            &mut tuple_cat_a789(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d6650 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_b0ed(
            (*this).function,
            &mut tuple_cat_61d2(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_d8f4b {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_6be5(
            (*this).function,
            &mut tuple_cat_5ce1(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_38333 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_6888(
            (*this).function,
            &mut tuple_cat_ab67(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_Lambda_89e1b {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_8b20(
            (*this).function,
            &mut tuple_cat_0345(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_ee403 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_181d(
            (*this).function,
            &mut tuple_cat_4b72(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_f5983 {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_0cb2(
            (*this).function,
            &mut tuple_cat_e434(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_1674b {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_9f15(
            (*this).function,
            &mut tuple_cat_4532(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
        );
    }
}

impl detail_DeferredCodeInfoImpl_fn_ref_8622a {
    #[inline]
    pub unsafe fn Generate(this: *mut Self, masm: *mut MaglevAssembler) {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor_SavedData_ref(
            &raw mut scratch_scope,
            masm,
            &raw const (*this).deferred_scratch_,
        );
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        apply_fn_ref_3cd4(
            (*this).function,
            &mut tuple_cat_5e72(&mut make_tuple_MaglevAssembler_ptr_ref(masm), &raw mut (*this).args),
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_a67a(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_8aff(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_cdba(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_8f94(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_d98e(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_0_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut i32,
        args_5: *mut Register,
        args_6: *mut RegisterSnapshot,
        args_7: *mut MaglevAssembler_ValueIsCompressed,
    ) -> *mut Label {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_b760(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_69b8(
        this: *mut Self,
        deferred_code_gen: *mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_1_Lambda,
        args: *mut ZoneLabelRef,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut RegisterSnapshot,
        args_7: *mut MaglevAssembler_ValueIsCompressed,
    ) -> *mut Label {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_b61b(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_9bc3(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_e319(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_be83(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_8a8e(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_1c33(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_e249(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_d754(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_609e(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_5c2a(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_b845(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_a088(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_e120(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_8108(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_747a(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_eb47(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_6232(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_d8c8(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_37cc(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_76e8(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_75dd(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_10bd(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_594a(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_08e4(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_3879(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_c27b(
        this: *mut Self,
        deferred_code_gen: *mut GenerateTransitionElementsKind_TransitionElementsKindOrCheckMap_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *const RegisterSnapshot,
        args_5: *const MapRef,
        args_6: *mut bool,
        args_7: *mut ZoneLabelRef,
        args_8: *mut optional_Register,
    ) -> *mut Label {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_bf37(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn MakeDeferredCode_Lambda_7675(
        this: *mut Self,
        deferred_code_gen: *mut GenerateTransitionElementsKind_TransitionElementsKind_Lambda,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *const RegisterSnapshot,
        args_5: *const MapRef,
        args_6: *mut bool,
        args_7: *mut ZoneLabelRef,
        args_8: *mut optional_Register,
    ) -> *mut Label {
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_947a(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_5205(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_924a(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_e9a2(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_5e04(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_253d(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_1683(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_3249(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_45a7(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_b87c(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_104f(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_f10e(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_6053(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_d1fd(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_72ba(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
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
        let mut scratch_scope = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let deferred_code = Zone::New_90a7(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            &mut Self::compilation_info(this),
            &mut MaglevAssembler_TemporaryRegisterScope::CopyForDefer(&raw mut scratch_scope),
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        MaglevCodeGenState::PushDeferredCode(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    // Note this doesn't take capturing lambdas by design, since state may
    // change until `deferred_code_gen` is actually executed. Use either a
    // non-capturing lambda, or a plain function pointer.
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
                string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
    RegListBase_Register::clear(&raw mut register_snapshot.live_registers, object);
    RegListBase_Register::clear(&raw mut register_snapshot.live_tagged_registers, object);
    {
        let mut save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot);
        let _save_register_state = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Move(
            masm,
            StaticCallInterfaceDescriptor_AllocateDescriptor::GetRegisterParameter(AllocateDescriptor::kRequestedSize),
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
    RegListBase_Register::clear(&raw mut register_snapshot.live_registers, object);
    RegListBase_Register::clear(&raw mut register_snapshot.live_tagged_registers, object);
    {
        let mut save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot);
        let _save_register_state = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Move_Register(
            masm,
            StaticCallInterfaceDescriptor_AllocateDescriptor::GetRegisterParameter(AllocateDescriptor::kRequestedSize),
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
        let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
        Self::LoadContextCellState(this, scratch, cell);
        Self::CompareInt32AndAssert(this, scratch, state, condition, abort_reason::kUnexpectedValue);
    }

    #[inline]
    pub unsafe fn LoadContextCellTaggedValue(this: *mut Self, value: Register, cell: Register) {
        Self::AssertContextCellState(this, cell, ContextCell::kSmi, kLessThanEqual);
        Self::LoadTaggedField_Register(this, value, cell, offset_of!(ContextCell, tagged_value_) as i32);
    }

    // static
    #[inline]
    pub unsafe fn CanStoreTaggedConstant(value: *mut ValueNode) -> bool {
        if !Self::kSupportsStoreTaggedConstant {
            return false;
        }
        match NodeBase::opcode(&raw const (*value).base.base) {
            opcode::kSmiConstant | opcode::kHeapConstant => true,
            opcode::kRootConstant => MacroAssemblerBase::CanBeImmediate(RootConstant::index(
                NodeBase::Cast_RootConstant(&raw mut (*value).base.base),
            )),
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
        Self::LoadHeapNumberValue(this, result, object);
    }
}

pub unsafe fn PushArgumentsForBuiltin_41fe(mut masm: *mut MaglevAssembler, mut args: tuple_9ccf) {
    apply_Lambda_234f(&mut PushArgumentsForBuiltin_41fe_Lambda { masm: &raw mut masm }, &raw mut args);
}

pub unsafe fn PushArgumentsForBuiltin_8678(mut masm: *mut MaglevAssembler, mut args: tuple_7bad) {
    apply_Lambda_016f(&mut PushArgumentsForBuiltin_8678_Lambda { masm: &raw mut masm }, &raw mut args);
}

pub unsafe fn PushArgumentsForBuiltin_a8a4(mut masm: *mut MaglevAssembler, mut args: tuple_Handle_FeedbackVector) {
    apply_Lambda_047b(&mut PushArgumentsForBuiltin_a8a4_Lambda { masm: &raw mut masm }, &raw mut args);
}

pub unsafe fn PushArgumentsForBuiltin_c05e(mut masm: *mut MaglevAssembler, mut args: tuple_bb99) {
    apply_Lambda_e73c(&mut PushArgumentsForBuiltin_c05e_Lambda { masm: &raw mut masm }, &raw mut args);
}

pub unsafe fn PushArgumentsForBuiltin_ae4c(mut masm: *mut MaglevAssembler, mut args: tuple_Handle_FeedbackVector) {
    apply_Lambda_8a23(&mut PushArgumentsForBuiltin_ae4c_Lambda { masm: &raw mut masm }, &raw mut args);
}

pub unsafe fn PushArgumentsForBuiltin_ede6(mut masm: *mut MaglevAssembler, mut args: tuple_Handle_FeedbackVector) {
    apply_Lambda_c686(&mut PushArgumentsForBuiltin_ede6_Lambda { masm: &raw mut masm }, &raw mut args);
}

pub unsafe fn PushArgumentsForBuiltin_f8fd(mut masm: *mut MaglevAssembler, mut args: tuple_Handle_FeedbackVector) {
    apply_Lambda_7af2(&mut PushArgumentsForBuiltin_f8fd_Lambda { masm: &raw mut masm }, &raw mut args);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_ae4c_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_f8fd_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_ede6_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_a8a4_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_41fe_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_8678_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltin_c05e_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

impl PushArgumentsForBuiltin_41fe_Lambda {
    #[inline]
    pub unsafe fn call_ec21(this: *const Self, stack_args: ranges_transform_view_iota_view_i32_i32_Lambda_9a615) {
        if CallWithSpreadDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_7490(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_32ab(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_8678_Lambda {
    #[inline]
    pub unsafe fn call_b67d(this: *const Self, stack_args: ranges_transform_view_iota_view_i32_i32_Lambda_5fc42) {
        if ConstructWithSpread_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_4a04(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_9676(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_c05e_Lambda {
    #[inline]
    pub unsafe fn call_9a46(this: *const Self, stack_args: ranges_transform_view_iota_view_i32_i32_Lambda_7d220) {
        if Construct_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_2234(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_9e70(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_ae4c_Lambda {
    #[inline]
    pub unsafe fn call_Handle_FeedbackVector_ref(this: *const Self, stack_args: Handle_FeedbackVector) {
        if Construct_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_Handle_FeedbackVector(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_Handle_FeedbackVector(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_f8fd_Lambda {
    #[inline]
    pub unsafe fn call_Handle_FeedbackVector_ref(this: *const Self, stack_args: Handle_FeedbackVector) {
        if StaticCallInterfaceDescriptor_ForInNextDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_Handle_FeedbackVector(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_Handle_FeedbackVector(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_ede6_Lambda {
    #[inline]
    pub unsafe fn call_Handle_FeedbackVector_ref(this: *const Self, stack_args: Handle_FeedbackVector) {
        if StaticCallInterfaceDescriptor_b358::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_Handle_FeedbackVector(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_Handle_FeedbackVector(*(*this).masm, stack_args);
        }
    }
}

impl PushArgumentsForBuiltin_a8a4_Lambda {
    #[inline]
    pub unsafe fn call_Handle_FeedbackVector_ref(this: *const Self, stack_args: Handle_FeedbackVector) {
        if ConstructWithSpread_WithFeedbackDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            MaglevAssembler::Push_Handle_FeedbackVector(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::PushReverse_Handle_FeedbackVector(*(*this).masm, stack_args);
        }
    }
}

pub unsafe fn MoveArgumentsForBuiltin_620_6773(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_6c38(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_620_6773_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1025_daf0(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntAddNoThrowDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
    }
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_fcfc7(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1025_daf0_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1035_f733(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ea08::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_e1489(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1035_f733_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1037_55b4(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntBitwiseOrNoThrowDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_8e70b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1037_55b4_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1039_3778(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_b8d8::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_40a8a(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1039_3778_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1031_abb6(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntDivideNoThrowDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_005bf(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1031_abb6_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1045_45fe(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntEqualDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_12319(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1045_45fe_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1046_eb5e(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntLessThanDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_674ed(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1046_eb5e_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1048_6103(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntLessThanOrEqualDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_20c2e(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1048_6103_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1033_9e13(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntModulusNoThrowDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_46809(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1033_9e13_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1029_39c0(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntMultiplyNoThrowDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_ffb4c(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1029_39c0_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1041_4391(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntShiftLeftNoThrowDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_c86c0(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1041_4391_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1043_7f1d(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_eba0::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_c33e8(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1043_7f1d_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1027_b743(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntSubtractNoThrowDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_8519b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1027_b743_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_BigIntUnaryMinusDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
    }
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_bb3ea(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_c6c8(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_626_9142(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_eb0b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_626_9142_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_698_3add(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_3_4498(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_fc6f::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_d7bf(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_698_3add_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_ce39(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_627_5216(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_ec98(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_627_5216_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_628_790b(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_080f(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_628_790b_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_121_e687(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut ExternalReference,
    args_4: *mut i32,
    args_5: *mut Handle_FunctionTemplateInfo,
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
    let stack_args = tuple_drop_3_4070(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallApiCallbackOptimizedDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_3308(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_121_e687_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_241f(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_120_000a(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut ExternalReference,
    args_4: *mut i32,
    args_5: *mut Handle_FunctionTemplateInfo,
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
    let stack_args = tuple_drop_3_4070(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallApiCallbackOptimizedDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_0095(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_120_000a_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_241f(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_39_Input_Input_i32_i32(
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
    let stack_args = tuple_drop_3_tuple_Input_i32_i32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallForwardVarargsDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_i32_i32_ref_Lambda_tuple_Input_i32_i32_ref_Lambda_ref_159_21aa9(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_40_Input_Input_i32_i32(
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
    let stack_args = tuple_drop_3_tuple_Input_i32_i32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallForwardVarargsDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_i32_i32_ref_Lambda_tuple_Input_i32_i32_ref_Lambda_ref_159_d8e50(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_17_Input_Input_u32_ref(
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
    let stack_args = tuple_drop_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_250de(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_16_Input_Input_u32_ref(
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
    let stack_args = tuple_drop_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_03941(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_15_Input_Input_u32_ref(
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
    let stack_args = tuple_drop_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_d9ea7(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda { masm: &raw mut masm },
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_CallWithArrayLikeDescriptor::kStackArgumentOrder == stack_argument_order::kDefault
    {
    }
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_2a07b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_34_Input_Input_530a(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Input,
    args_6: *mut ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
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
    let fixed_stack_args = tuple_head_0_c5b1(&raw mut stack_args);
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
        &mut MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_22_Input_Input_u32_ref(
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
    let stack_args = tuple_drop_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_4fc8b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_21_Input_Input_u32_ref(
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
    let stack_args = tuple_drop_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_946f4(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_20_Input_Input_u32_ref(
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
    let stack_args = tuple_drop_2_tuple_Input_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_c0753(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda { masm: &raw mut masm },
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
    let stack_args = tuple_drop_2_tuple_Input_Tagged_Smi_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_CheckMaglevTypeDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_4fed(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32(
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
    let stack_args = tuple_drop_4_tuple_Input_Input_i32_i32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if ConstructForwardVarargsDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_e283(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32(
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
    let stack_args = tuple_drop_4_tuple_Input_Input_i32_i32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if ConstructForwardVarargsDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_1dd1(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda { masm: &raw mut masm },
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
    args_8: *mut Handle_FeedbackVector,
    args_9: *mut ranges_transform_view_iota_view_i32_i32_Lambda_5fc42,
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
        PushArgumentsForBuiltin_a8a4(masm, fixed_stack_args);
        PushArgumentsForBuiltin_8678(masm, vararg_stack_args);
    } else {
        PushArgumentsForBuiltin_8678(masm, vararg_stack_args);
        PushArgumentsForBuiltin_a8a4(masm, fixed_stack_args);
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
    args_7: *mut Handle_FeedbackVector,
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
        PushArgumentsForBuiltin_ae4c(masm, fixed_stack_args);
        PushArgumentsForBuiltin_c05e(masm, vararg_stack_args);
    } else {
        PushArgumentsForBuiltin_c05e(masm, vararg_stack_args);
        PushArgumentsForBuiltin_ae4c(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_758d(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_135_Register_ref(mut masm: *mut MaglevAssembler, args: *mut Register) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Register_ref::new__And_0(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_tuple_Register_ref_ref(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_1_tuple_Register_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_e506::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_34fa9(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_135_Register_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_255_f7de(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Handle_FeedbackVector,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_HeapObject,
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
    let stack_args = tuple_drop_4_ff6e(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_e559::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_3e49(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_255_f7de_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_b891(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_256_393c(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Handle_FeedbackVector,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_ObjectBoilerplateDescription,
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
    let stack_args = tuple_drop_4_3483(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ffb2::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_e352(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_256_393c_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_6f04(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1069_df53(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Handle_FeedbackVector,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_String_,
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
    let stack_args = tuple_drop_4_bdaa(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    tuple_for_each_with_index_c00c(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1069_df53_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4084(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1070_ff3f(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Handle_FeedbackVector,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_HeapObject,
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
    let stack_args = tuple_drop_4_ff6e(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_796c::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_8cfc(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1070_ff3f_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_b891(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1072_c097(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Handle_FeedbackVector,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_ObjectBoilerplateDescription,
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
    let stack_args = tuple_drop_4_3483(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_3c23::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_14ef(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1072_c097_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_6f04(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_699_24be(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_3_4498(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_fc6f::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_ff11(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_699_24be_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_ce39(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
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
    args_8: *mut Handle_FeedbackVector,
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
    let fixed_stack_args = tuple_head_1_55d6(&raw mut stack_args);
    let vararg_stack_args = tuple_drop_1_82d4(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_b358::kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin_ede6(masm, fixed_stack_args);
    } else {
        PushArgumentsForBuiltin_ede6(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_8288(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_478_Input_Input_8464(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Handle_Name,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_65be(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_f050(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_481_Input_Input_4490(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Handle_Name,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_65be(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_7e71(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda { masm: &raw mut masm },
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
    let stack_args = tuple_drop_3_3ca3(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_DeletePropertyDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_1ad9(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda { masm: &raw mut masm },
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
    let stack_args = tuple_drop_3_9a9e(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_DetachContextCellDescriptor::kStackArgumentOrder == stack_argument_order::kDefault
    {
    }
    tuple_for_each_with_index_a677(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1421_8557_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_623_4090(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_9e50(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_623_4090_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_675_1fe8(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_49b3::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_a8f2(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_675_1fe8_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_625_b72e(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_3884(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_625_b72e_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_64_Input_bb0c(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_SharedFunctionInfo,
    args_4: *mut Handle_FeedbackCell,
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
    let stack_args = tuple_drop_2_b393(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_FastNewClosureDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_54e6(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_64_Input_bb0c_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_ScopeInfo,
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
    let stack_args = tuple_drop_2_tuple_Handle_ScopeInfo_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_d8d1::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_bb9a(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_ScopeInfo,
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
    let stack_args = tuple_drop_2_tuple_Handle_ScopeInfo_u32_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_2533::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_80e7(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda { masm: &raw mut masm },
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
    args_8: *mut Handle_FeedbackVector,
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
    let fixed_stack_args = tuple_head_1_55d6(&raw mut stack_args);
    let vararg_stack_args = tuple_drop_1_82d4(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ForInNextDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
        PushArgumentsForBuiltin_f8fd(masm, fixed_stack_args);
    } else {
        PushArgumentsForBuiltin_f8fd(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_fd02(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_734_Input_Input_5af2(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_3_efba(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ForInPrepareDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_9fb2(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1131_Input_Input_21bf(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_1ed1(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_c82f::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_5f95(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1128_2bf5(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Handle_SharedFunctionInfo,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_f687(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::kStackArgumentOrder == stack_argument_order::kDefault
    {
    }
    tuple_for_each_with_index_16fd(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1128_2bf5_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_5b29(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_680_cf45(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_49b3::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_1086(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_680_cf45_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_678_572a(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_49b3::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_30e4(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_678_572a_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_136_Register_ref_Register_ref(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = __Cr_tuple_Register_ref_Register_ref_8ec84::new__And_0(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_203f(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Register_Register_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_2_tuple_Register_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor::kStackArgumentOrder == stack_argument_order::kDefault
    {
    }
    tuple_for_each_with_index_8732(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_137_Register_ref_Register_ref(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = __Cr_tuple_Register_ref_Register_ref_8ec84::new__And_0(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_203f(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2_tuple_Register_Register_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_2_tuple_Register_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor::kStackArgumentOrder == stack_argument_order::kDefault
    {
    }
    tuple_for_each_with_index_de10(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_700_329d(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_3_4498(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_fc6f::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_22c1(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_700_329d_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_ce39(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_731_Input_Input_a353(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *const Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_3925(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_Compare_WithFeedbackDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    tuple_for_each_with_index_0989(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1083_Input(mut masm: *mut MaglevAssembler, args: *mut Input) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref::new_Input_0(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_tuple_Input_ref_ref(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_Int32ToStringDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_5b06c(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1083_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_463_Input_Input_881b(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_479c(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_KeyedLoadWithVectorDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    tuple_for_each_with_index_5236(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_484_Input_Input_3df6(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_c2e9(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_93b2(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_679_d491(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_49b3::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_0fe2(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_679_d491_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_677_33ac(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_49b3::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_e355(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_677_33ac_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_501_Input_e1c2(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_Name,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_3_16ff(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    tuple_for_each_with_index_3776(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_501_Input_e1c2_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_502_Input_9d6e(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_Name,
    args_4: *mut Tagged_TaggedIndex,
    args_5: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_3_16ff(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    tuple_for_each_with_index_7f22(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_502_Input_9d6e_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_437_Input_800b(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Register,
    args_4: *mut Handle_Name,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_7c5c(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_2417(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_437_Input_800b_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_437_Input_Input_f979(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Handle_Name,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_3bcd(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_8e88(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_461_Input_b4fe(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Register,
    args_4: *mut Register,
    args_5: *mut Handle_Name,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_5a39(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_b490::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_ff7b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_461_Input_b4fe_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_461_Input_Input_d9ce(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Handle_Name,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_721a(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_b490::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_7beb(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_624_5975(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_cf69(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_624_5975_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_622_0eee(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_ca4d(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_622_0eee_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_701_6d2f(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_3_4498(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_fc6f::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_1d38(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_701_6d2f_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_ce39(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_134_XMMRegister_ref(mut masm: *mut MaglevAssembler, args: *mut XMMRegister) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_XMMRegister_ref::new__And_0(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_tuple_XMMRegister_ref_ref(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_1_tuple_XMMRegister_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_XMMRegister_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_NewHeapNumberDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_tuple_XMMRegister_ref_Lambda(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1414_Register_i32_Register_ref(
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
    let stack_args = tuple_drop_3_1faf(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_4725::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_9646(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1412_Register_i32_Register_ref(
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
    let stack_args = tuple_drop_3_1faf(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_2c53::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_e0a8(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1413_Register_i32_Register_ref(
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
    let stack_args = tuple_drop_3_1faf(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_f523::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_6d1a(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1081_Input(mut masm: *mut MaglevAssembler, args: *mut Input) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref::new_Input_0(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_tuple_Input_ref_ref(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_NumberToStringDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_f2381(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1081_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_629_4024(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_50bd(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_629_4024_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_631_9e3a(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_5aa7(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_631_9e3a_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_630_f633(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_d5a5(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_630_f633_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1082_Input(mut masm: *mut MaglevAssembler, args: *mut Input) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_Input_ref::new_Input_0(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_tuple_Input_ref_ref(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_SmiToStringDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_7b787(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1082_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_470_Input_80a2(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_Name,
    args_4: *mut Input,
    args_5: *mut Tagged_TaggedIndex,
    args_6: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_4_9b79(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StoreGlobalWithVectorDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    tuple_for_each_with_index_e92a(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_470_Input_80a2_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_473_Input_Input_dfcc(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Handle_Name,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_65be(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_31b0(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_491_Input_Input_5f1c(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Tagged_TaggedIndex,
    args_7: *mut Handle_FeedbackVector,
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
    let stack_args = tuple_drop_5_c2e9(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_df14(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_676_e778(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_49b3::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_a131(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_676_e778_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_906_d3a8(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_2_tuple_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StringAdd_NoMapCheckDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_b033b(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_906_d3a8_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_3a95(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_74_Input_842f(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Handle_InternalizedString,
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
    let stack_args = tuple_drop_3_cccb(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StringEqualDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_7396(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_74_Input_842f_Lambda { masm: &raw mut masm },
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
    let stack_args = tuple_drop_3_tuple_Input_Input_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StringEqualDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_eefe(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1460_8a90(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let stack_args = tuple_drop_4_d41c(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_5528::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_aa12(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1460_8a90_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_dfb6(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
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
    let stack_args = tuple_drop_3_tuple_Input_Input_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StringIndexOfDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_2b94(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda { masm: &raw mut masm },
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
    let mut args_tuple = tuple_Register_ref_551a::new__And_0(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_87fd(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_d109(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_3_42d4(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_StringSubstringDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_34b0(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_621_f912(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Handle_BytecodeArray,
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
    let stack_args = tuple_drop_4_0c13(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ce39::kStackArgumentOrder == stack_argument_order::kDefault {}
    tuple_for_each_with_index_3ea8(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_621_f912_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_4f56(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1088_Input_Input(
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
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ToNameDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_dcdf7(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1088_Input_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_140_dd20(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let mut register_args = tuple_head_1_tuple_Register_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_TypeConversionDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_c16ac(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_140_dd20_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_2310(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1080_e5da(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let mut register_args = tuple_head_1_tuple_Register_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Register_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ToNumericDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_e0d80(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1080_e5da_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_2310(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle_NativeContext,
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
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ToObjectDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_e82c9(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
    let context: *mut Handle_NativeContext = get_0_c6c8(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::Move_Handle_HeapObject(
        masm,
        CallInterfaceDescriptor::ContextRegister(),
        Handle_HeapObject::new_NativeContext(*context),
    );
}

pub unsafe fn MoveArgumentsForBuiltin_1089_Input_Input(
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
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ToObjectDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_a8272(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1089_Input_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1051_Input_Input(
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
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ToStringDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_5754f(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1051_Input_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn MoveArgumentsForBuiltin_1052_Input_Input(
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
    let mut register_args = tuple_head_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    let stack_args = tuple_drop_1_tuple_Input_ref(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_0_tuple_ref(stack_args);
    let vararg_stack_args = tuple_drop_0_tuple_ref(stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if StaticCallInterfaceDescriptor_ToStringConvertSymbolDescriptor::kStackArgumentOrder
        == stack_argument_order::kDefault
    {}
    base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_68ed4(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltin_1052_Input_Input_Lambda { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_461_Input_b4fe_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_437_Input_800b_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_135_Register_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1039_3778_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1037_55b4_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_700_329d_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_623_4090_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_64_Input_bb0c_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_678_572a_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_625_b72e_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_140_dd20_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1035_f733_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1421_8557_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_624_5975_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_501_Input_e1c2_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1045_45fe_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1051_Input_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1128_2bf5_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_630_f633_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_121_e687_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1089_Input_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_622_0eee_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1043_7f1d_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_699_24be_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1048_6103_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1072_c097_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1029_39c0_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_676_e778_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1033_9e13_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_680_cf45_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1070_ff3f_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_621_f912_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1082_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_906_d3a8_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1088_Input_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_502_Input_9d6e_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_698_3add_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_120_000a_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1069_df53_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1081_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_470_Input_80a2_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_679_d491_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1080_e5da_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1041_4391_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1031_abb6_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_675_1fe8_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_701_6d2f_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_256_393c_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1027_b743_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1025_daf0_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_628_790b_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1046_eb5e_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_631_9e3a_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1052_Input_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_677_33ac_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_620_6773_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_629_4024_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_255_f7de_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1083_Input_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_1460_8a90_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_627_5216_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_74_Input_842f_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_626_9142_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda {
    pub masm: *mut *mut MaglevAssembler,
}

impl MoveArgumentsForBuiltin_121_e687_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_543b(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_2431::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_120_000a_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_ee89(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_2431::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_121_e687_Lambda {
    #[inline]
    pub unsafe fn call_7046(this: *const Self, arg: ExternalReference, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_2431::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register_ExternalReference(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_120_000a_Lambda {
    #[inline]
    pub unsafe fn call_b5ae(this: *const Self, arg: ExternalReference, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_2431::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register_ExternalReference(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_121_e687_Lambda {
    #[inline]
    pub unsafe fn call_83f1(this: *const Self, arg: Handle_FunctionTemplateInfo, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_2431::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(
            *(*this).masm,
            target,
            Handle_HeapObject::new_FunctionTemplateInfo(arg),
        );
    }
}

impl MoveArgumentsForBuiltin_120_000a_Lambda {
    #[inline]
    pub unsafe fn call_fe94(this: *const Self, arg: Handle_FunctionTemplateInfo, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_2431::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(
            *(*this).masm,
            target,
            Handle_HeapObject::new_FunctionTemplateInfo(arg),
        );
    }
}

impl MoveArgumentsForBuiltin_1070_ff3f_Lambda {
    #[inline]
    pub unsafe fn call_3dd7(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_255_f7de_Lambda {
    #[inline]
    pub unsafe fn call_df77(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_1070_ff3f_Lambda {
    #[inline]
    pub unsafe fn call_ea71(this: *const Self, arg: Handle_HeapObject, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_255_f7de_Lambda {
    #[inline]
    pub unsafe fn call_6feb(this: *const Self, arg: Handle_HeapObject, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1070_ff3f_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_9a0a(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_255_f7de_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_ed1b(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1070_ff3f_Lambda {
    #[inline]
    pub unsafe fn call_a4c8(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_255_f7de_Lambda {
    #[inline]
    pub unsafe fn call_4f2a(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1072_c097_Lambda {
    #[inline]
    pub unsafe fn call_12b8(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_256_393c_Lambda {
    #[inline]
    pub unsafe fn call_798e(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_1072_c097_Lambda {
    #[inline]
    pub unsafe fn call_f0d1(
        this: *const Self,
        arg: Handle_ObjectBoilerplateDescription,
        index: integral_constant_usize_2,
    ) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(
            *(*this).masm,
            target,
            Handle_HeapObject::new_ObjectBoilerplateDescription(arg),
        );
    }
}

impl MoveArgumentsForBuiltin_256_393c_Lambda {
    #[inline]
    pub unsafe fn call_b29c(
        this: *const Self,
        arg: Handle_ObjectBoilerplateDescription,
        index: integral_constant_usize_2,
    ) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(
            *(*this).masm,
            target,
            Handle_HeapObject::new_ObjectBoilerplateDescription(arg),
        );
    }
}

impl MoveArgumentsForBuiltin_1072_c097_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_c734(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_256_393c_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_2e29(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1072_c097_Lambda {
    #[inline]
    pub unsafe fn call_b6e0(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_256_393c_Lambda {
    #[inline]
    pub unsafe fn call_3455(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1069_df53_Lambda {
    #[inline]
    pub unsafe fn call_f807(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_fa8e(this: *const Self, arg: Handle_String_, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_String_(arg));
    }

    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_8b98(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_d1af(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1128_2bf5_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_6a39(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_633e(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_f169(this: *const Self, arg: Handle_SharedFunctionInfo, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_SharedFunctionInfo(arg));
    }

    #[inline]
    pub unsafe fn call_Input_ref_fbd0(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_140_dd20_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_1a85(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_TypeConversionDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1080_e5da_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_384a(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ToNumericDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_693e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_BigIntUnaryMinusDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_9641(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ToObjectDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_700_329d_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_bb0c(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_699_24be_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_bc02(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_698_3add_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_6155(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_701_6d2f_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_cbe0(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_700_329d_Lambda {
    #[inline]
    pub unsafe fn call_a042(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_699_24be_Lambda {
    #[inline]
    pub unsafe fn call_7539(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_698_3add_Lambda {
    #[inline]
    pub unsafe fn call_b6a8(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_701_6d2f_Lambda {
    #[inline]
    pub unsafe fn call_1518(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_700_329d_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_fdfc(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_699_24be_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_8d0b(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_698_3add_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_d840(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_701_6d2f_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_5be8(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_fc6f::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1039_3778_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_c876(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_b8d8::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1037_55b4_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e7c2(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_BigIntBitwiseOrNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1035_f733_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_63aa(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ea08::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1045_45fe_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_ed8b(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_BigIntEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1043_7f1d_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_fb31(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_eba0::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1048_6103_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_0a56(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_BigIntLessThanOrEqualDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1029_39c0_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e7cb(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_BigIntMultiplyNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1033_9e13_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e316(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_BigIntModulusNoThrowDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_906_d3a8_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_759a(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StringAdd_NoMapCheckDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1041_4391_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e72b(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_BigIntShiftLeftNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1031_abb6_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_aa0e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_BigIntDivideNoThrowDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1027_b743_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_a71d(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_BigIntSubtractNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1025_daf0_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_ee6e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_BigIntAddNoThrowDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1046_eb5e_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_2d6d(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_BigIntLessThanDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1039_3778_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_134e(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_b8d8::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1037_55b4_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_3a8b(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_BigIntBitwiseOrNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1035_f733_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_6d6c(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ea08::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1045_45fe_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_c039(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_BigIntEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1043_7f1d_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e4e5(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_eba0::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1048_6103_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_ca26(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_BigIntLessThanOrEqualDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1029_39c0_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_09ed(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_BigIntMultiplyNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1033_9e13_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e517(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_BigIntModulusNoThrowDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_906_d3a8_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_6556(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StringAdd_NoMapCheckDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1041_4391_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_f73f(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_BigIntShiftLeftNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1031_abb6_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_57d2(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_BigIntDivideNoThrowDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1027_b743_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_56da(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_BigIntSubtractNoThrowDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1025_daf0_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_d55f(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_BigIntAddNoThrowDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1046_eb5e_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_de00(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_BigIntLessThanDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_623_4090_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_97bb(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_678_572a_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_ab95(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_625_b72e_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_97e9(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_624_5975_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_48fc(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_630_f633_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_9998(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_622_0eee_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_8643(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_676_e778_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_83d8(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_680_cf45_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_98c4(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_621_f912_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_4887(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_679_d491_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_5c4a(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_675_1fe8_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_6cf1(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_628_790b_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_2b85(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_631_9e3a_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_c431(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_677_33ac_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_438a(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_620_6773_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_fefb(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_629_4024_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_b086(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_627_5216_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_22c6(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_626_9142_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_fcf5(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_623_4090_Lambda {
    #[inline]
    pub unsafe fn call_01f1(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_678_572a_Lambda {
    #[inline]
    pub unsafe fn call_cfdc(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_625_b72e_Lambda {
    #[inline]
    pub unsafe fn call_4610(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_624_5975_Lambda {
    #[inline]
    pub unsafe fn call_844b(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_630_f633_Lambda {
    #[inline]
    pub unsafe fn call_b6d3(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_622_0eee_Lambda {
    #[inline]
    pub unsafe fn call_4a20(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_676_e778_Lambda {
    #[inline]
    pub unsafe fn call_f720(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_680_cf45_Lambda {
    #[inline]
    pub unsafe fn call_d28c(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_621_f912_Lambda {
    #[inline]
    pub unsafe fn call_2813(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_679_d491_Lambda {
    #[inline]
    pub unsafe fn call_6677(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_675_1fe8_Lambda {
    #[inline]
    pub unsafe fn call_3069(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_628_790b_Lambda {
    #[inline]
    pub unsafe fn call_1992(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_631_9e3a_Lambda {
    #[inline]
    pub unsafe fn call_7865(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_677_33ac_Lambda {
    #[inline]
    pub unsafe fn call_e0e6(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_620_6773_Lambda {
    #[inline]
    pub unsafe fn call_414f(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_629_4024_Lambda {
    #[inline]
    pub unsafe fn call_d3ac(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_627_5216_Lambda {
    #[inline]
    pub unsafe fn call_f395(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_626_9142_Lambda {
    #[inline]
    pub unsafe fn call_2d73(this: *const Self, arg: Handle_BytecodeArray, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl MoveArgumentsForBuiltin_623_4090_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_ef7d(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_678_572a_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_881e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_625_b72e_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_73e1(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_624_5975_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_a48e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_630_f633_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_7ab1(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_622_0eee_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_fe8b(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_676_e778_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_4fb5(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_680_cf45_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_71d5(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_621_f912_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_162d(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_679_d491_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_0982(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_675_1fe8_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_da96(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_628_790b_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_4285(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_631_9e3a_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_2d87(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_677_33ac_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_1e6d(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_620_6773_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_b8d6(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_629_4024_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_4dcc(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_627_5216_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_885d(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_626_9142_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_f185(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_623_4090_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_f067(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_678_572a_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_565b(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_625_b72e_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_df99(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_624_5975_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_0784(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_630_f633_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_a92f(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_622_0eee_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_0069(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_676_e778_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_00fe(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_680_cf45_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_7c09(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_621_f912_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_5152(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_679_d491_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_5cb7(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_675_1fe8_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_8218(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_628_790b_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_ed09(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_631_9e3a_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_36eb(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_677_33ac_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_5abe(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_49b3::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_620_6773_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_f467(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_629_4024_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_990f(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_627_5216_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_b5d2(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_626_9142_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_fb2b(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ce39::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1460_8a90_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_aab4(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_5528::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_3599(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_5528::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_29b8(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_5528::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_a6f4(this: *const Self, arg: *const Input, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_5528::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_c5fa(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_2c53::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_00ca(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_4725::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_08e8(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_f523::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_3434(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_2c53::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_35e0(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_4725::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_71f3(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_f523::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_ad82(this: *const Self, arg: Register, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_2c53::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_841e(this: *const Self, arg: Register, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_4725::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_66c3(this: *const Self, arg: Register, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_f523::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_135_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_546b(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_e506::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_85fc(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_7be9(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_b049(this: *const Self, arg: Register, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_b949(this: *const Self, arg: Register, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_GrowArrayElementsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1421_8557_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_16e7(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_DetachContextCellDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Register_ref_0112(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_DetachContextCellDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Register_ref_7861(this: *const Self, arg: Register, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_DetachContextCellDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_e836(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StringSubstringDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Register_ref_5c80(this: *const Self, arg: Register, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StringSubstringDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Register_ref_8944(this: *const Self, arg: Register, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StringSubstringDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda {
    #[inline]
    pub unsafe fn call_XMMRegister_ref_7ce5(this: *const Self, arg: XMMRegister, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_NewHeapNumberDescriptor::GetDoubleRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_XMMRegister_XMMRegister(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1082_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_7613(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_SmiToStringDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1081_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_4ab7(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_NumberToStringDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1083_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_d25c(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_Int32ToStringDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_023f(this: *const Self, arg: i32, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_5c68(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_6fe8(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_0492(this: *const Self, arg: *const Input, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_139d(this: *const Self, arg: *const Input, index: integral_constant_usize_4) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_74_Input_842f_Lambda {
    #[inline]
    pub unsafe fn call_bfdc(this: *const Self, arg: Handle_InternalizedString, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_StringEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_InternalizedString(arg));
    }

    #[inline]
    pub unsafe fn call_Register_ref_d7c3(this: *const Self, arg: Register, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_StringEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_461c(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_StringEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_501_Input_e1c2_Lambda {
    #[inline]
    pub unsafe fn call_0996(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_502_Input_9d6e_Lambda {
    #[inline]
    pub unsafe fn call_4308(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_501_Input_e1c2_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Name_ref_9579(this: *const Self, arg: Handle_Name, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }
}

impl MoveArgumentsForBuiltin_502_Input_9d6e_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Name_ref_ed6c(this: *const Self, arg: Handle_Name, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }
}

impl MoveArgumentsForBuiltin_501_Input_e1c2_Lambda {
    #[inline]
    pub unsafe fn call_751b(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_502_Input_9d6e_Lambda {
    #[inline]
    pub unsafe fn call_998f(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_LoadGlobalWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_470_Input_80a2_Lambda {
    #[inline]
    pub unsafe fn call_71ec(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalWithVectorDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_Handle_Name_ref_6a81(this: *const Self, arg: Handle_Name, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalWithVectorDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }

    #[inline]
    pub unsafe fn call_9cfc(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalWithVectorDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_96fe(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalWithVectorDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_45de(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_d8d1::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_c4ce(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_2533::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda {
    #[inline]
    pub unsafe fn call_1d5e(this: *const Self, arg: Handle_ScopeInfo, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_d8d1::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_ScopeInfo(arg));
    }
}

impl MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda {
    #[inline]
    pub unsafe fn call_d36c(this: *const Self, arg: Handle_ScopeInfo, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_2533::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_ScopeInfo(arg));
    }
}

impl MoveArgumentsForBuiltin_64_Input_bb0c_Lambda {
    #[inline]
    pub unsafe fn call_3704(this: *const Self, arg: Handle_FeedbackCell, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_FastNewClosureDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackCell(arg));
    }

    #[inline]
    pub unsafe fn call_dc22(this: *const Self, arg: Handle_SharedFunctionInfo, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_FastNewClosureDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_SharedFunctionInfo(arg));
    }
}

impl MoveArgumentsForBuiltin_437_Input_800b_Lambda {
    #[inline]
    pub unsafe fn call_a448(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_Handle_Name_ref_7974(this: *const Self, arg: Handle_Name, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }

    #[inline]
    pub unsafe fn call_Register_ref_36bc(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_05e7(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_461_Input_b4fe_Lambda {
    #[inline]
    pub unsafe fn call_a684(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_Handle_Name_ref_6c47(this: *const Self, arg: Handle_Name, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }

    #[inline]
    pub unsafe fn call_Register_ref_b381(this: *const Self, arg: Register, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Register_ref_d180(this: *const Self, arg: Register, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_14d4(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_54b7(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CheckMaglevTypeDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_7efb(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CheckMaglevTypeDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1051_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_cb82(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ToStringDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1089_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_5c15(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ToObjectDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1088_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_91d9(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ToNameDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1052_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_4ae3(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_ToStringConvertSymbolDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_632d(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_93dc(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_dcdb(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_7d75(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_04e5(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_3d45(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallForwardVarargsDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_ebbf(this: *const Self, arg: i32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallWithSpreadDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_a49e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallWithSpreadDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_e7a9(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_CallWithSpreadDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_3056(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_4d39(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_dc0c(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_a9cd(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_a724(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_u32_ref_3446(this: *const Self, arg: u32, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_u32(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_7c41(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_5340(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_1004(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_887f(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_50a9(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_9a1a(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda {
    #[inline]
    pub unsafe fn call_9fed(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_Handle_Name_ref_054c(this: *const Self, arg: Handle_Name, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }

    #[inline]
    pub unsafe fn call_7740(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_6fe1(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_LoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda {
    #[inline]
    pub unsafe fn call_a009(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda {
    #[inline]
    pub unsafe fn call_7efc(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda {
    #[inline]
    pub unsafe fn call_f54e(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Name_ref_432a(this: *const Self, arg: Handle_Name, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }
}

impl MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Name_ref_1c21(this: *const Self, arg: Handle_Name, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }
}

impl MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda {
    #[inline]
    pub unsafe fn call_Handle_Name_ref_a656(this: *const Self, arg: Handle_Name, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }
}

impl MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda {
    #[inline]
    pub unsafe fn call_f2d8(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda {
    #[inline]
    pub unsafe fn call_fd6b(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda {
    #[inline]
    pub unsafe fn call_b6be(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_69ac(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_3a5f(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_6fc5(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_d051(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e2a1(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_a84d(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda {
    #[inline]
    pub unsafe fn call_Register_ref_c26b(this: *const Self, arg: Register, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_StringEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Register(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_d0bf(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_StringEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_5e80(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_StringEqualDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda {
    #[inline]
    pub unsafe fn call_b51c(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_ForInPrepareDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_5dda(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_ForInPrepareDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_c2a9(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_ForInPrepareDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda {
    #[inline]
    pub unsafe fn call_50b2(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_c82f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_a4ae(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_c82f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_8380(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_c82f::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_9d9a(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_c82f::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_4aa0(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StringIndexOfDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_c461(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_CallWithArrayLikeDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_08c5(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StringIndexOfDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_cc85(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_CallWithArrayLikeDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e388(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StringIndexOfDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_b246(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_Compare_WithFeedbackDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_6441(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_Compare_WithFeedbackDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_Input_ref_e2de(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_Compare_WithFeedbackDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_c265(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_Compare_WithFeedbackDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_dcb5(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_ccc3(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_b330(this: *const Self, arg: i32, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_6bdf(this: *const Self, arg: i32, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_e1ee(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_497e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_91b8(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_2653(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_7cbf::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_ca3b(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_Construct_WithFeedbackDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_i32_ref_bcb8(this: *const Self, arg: i32, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_Construct_WithFeedbackDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_c82e(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_Construct_WithFeedbackDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }

    #[inline]
    pub unsafe fn call_Input_ref_f7ff(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_Construct_WithFeedbackDescriptor::GetRegisterParameter(
            index.to_usize() as i32,
        );
    }
}

impl MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_4084(this: *const Self, arg: i32, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_f102::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_aee5(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_4) {
        let target = StaticCallInterfaceDescriptor_f102::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_bc37(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_f102::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_253a(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_f102::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_bd0e(this: *const Self, arg: *const Input, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_f102::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda {
    #[inline]
    pub unsafe fn call_cfec(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_Handle_Name_ref_4900(this: *const Self, arg: Handle_Name, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_Name(arg));
    }

    #[inline]
    pub unsafe fn call_3630(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_13c0(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_1c32(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_b490::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_fe5b(this: *const Self, arg: Tagged_Smi, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_DeletePropertyDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_Smi(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_830a(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_DeletePropertyDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_49b9(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_DeletePropertyDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda {
    #[inline]
    pub unsafe fn call_2b39(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_KeyedLoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }

    #[inline]
    pub unsafe fn call_32c9(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_KeyedLoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_dc49(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_KeyedLoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_625f(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_KeyedLoadWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda {
    #[inline]
    pub unsafe fn call_eb01(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda {
    #[inline]
    pub unsafe fn call_994b(this: *const Self, arg: Handle_FeedbackVector, index: integral_constant_usize_4) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Handle_HeapObject(*(*this).masm, target, Handle_HeapObject::new_FeedbackVector(arg));
    }
}

impl MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda {
    #[inline]
    pub unsafe fn call_6f99(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda {
    #[inline]
    pub unsafe fn call_cbd3(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_3) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }
}

impl MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_8501(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_9814(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_d020(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_aad9(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_ea3d(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda {
    #[inline]
    pub unsafe fn call_Input_ref_1552(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target =
            StaticCallInterfaceDescriptor_StoreWithVectorDescriptor::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda {
    #[inline]
    pub unsafe fn call_329d(this: *const Self, arg: Tagged_TaggedIndex, index: integral_constant_usize_4) {
        let target = StaticCallInterfaceDescriptor_b358::GetRegisterParameter(index.to_usize() as i32);
        MaglevAssembler::Move_Tagged_TaggedIndex(*(*this).masm, target, arg);
    }

    #[inline]
    pub unsafe fn call_Input_ref_84d6(this: *const Self, arg: *const Input, index: integral_constant_usize_0) {
        let target = StaticCallInterfaceDescriptor_b358::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_fd79(this: *const Self, arg: *const Input, index: integral_constant_usize_1) {
        let target = StaticCallInterfaceDescriptor_b358::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_061e(this: *const Self, arg: *const Input, index: integral_constant_usize_2) {
        let target = StaticCallInterfaceDescriptor_b358::GetRegisterParameter(index.to_usize() as i32);
    }

    #[inline]
    pub unsafe fn call_Input_ref_5745(this: *const Self, arg: *const Input, index: integral_constant_usize_3) {
        let target = StaticCallInterfaceDescriptor_b358::GetRegisterParameter(index.to_usize() as i32);
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn CallJSBuiltin(this: *mut Self, builtin: Builtin, parameter_count: u16) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            Builtins::IsCompatibleJSBuiltin(builtin, parameter_count),
            V8_Fatal,
            c"Builtins::IsCompatibleJSBuiltin(builtin, parameter_count)"
        );
        Self::CallBuiltinImpl(this, builtin);
    }

    #[inline]
    pub unsafe fn CallBuiltin(this: *mut Self, builtin: Builtin) { Self::CallBuiltinImpl(this, builtin); }

    #[inline]
    pub unsafe fn CallBuiltinImpl(this: *mut Self, builtin: Builtin) {
        // Temporaries have to be reset before calling CallBuiltin, in case it uses
        // temporaries that alias register parameters.
        let mut reset_temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut reset_temps, this);
        let _reset_temps = rt::guard(&raw mut reset_temps);
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ResetToDefault(
            &raw mut reset_temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        MacroAssembler::CallBuiltin(this as *mut MacroAssembler, builtin);
    }

    #[inline]
    pub unsafe fn CallBuiltin_620_5c2d(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_620_6773(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 620);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1025_7cd0(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1025_daf0(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1025);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1035_610c(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1035_f733(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1035);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1037_52cc(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1037_55b4(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1037);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1039_1e61(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1039_3778(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1039);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1031_4a8f(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1031_abb6(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1031);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1045_b76a(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1045_45fe(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1045);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1046_a211(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1046_eb5e(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1046);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1048_4d1e(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1048_6103(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1048);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1033_9c9e(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1033_9e13(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1033);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1029_19eb(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1029_39c0(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1029);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1041_619a(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1041_4391(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1041);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1043_71ac(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1043_7f1d(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1043);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1027_d1a7(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1027_b743(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1027);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1050_Handle_NativeContext_Input(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input(this, args, args_2);
        Self::CallBuiltin(this, 1050);
    }

    #[inline]
    pub unsafe fn CallBuiltin_626_d2d0(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_626_9142(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 626);
    }

    #[inline]
    pub unsafe fn CallBuiltin_698_ad96(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_698_3add(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 698);
    }

    #[inline]
    pub unsafe fn CallBuiltin_627_9627(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_627_5216(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 627);
    }

    #[inline]
    pub unsafe fn CallBuiltin_628_eb23(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_628_790b(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 628);
    }

    #[inline]
    pub unsafe fn CallBuiltin_121_c3fd(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut ExternalReference,
        args_3: *mut i32,
        args_4: *mut Handle_FunctionTemplateInfo,
    ) {
        MoveArgumentsForBuiltin_121_e687(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 121);
    }

    #[inline]
    pub unsafe fn CallBuiltin_120_96a1(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut ExternalReference,
        args_3: *mut i32,
        args_4: *mut Handle_FunctionTemplateInfo,
    ) {
        MoveArgumentsForBuiltin_120_000a(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 120);
    }

    #[inline]
    pub unsafe fn CallBuiltin_39_Input_Input_i32_i32(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut i32,
    ) {
        MoveArgumentsForBuiltin_39_Input_Input_i32_i32(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 39);
    }

    #[inline]
    pub unsafe fn CallBuiltin_40_Input_Input_i32_i32(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut i32,
    ) {
        MoveArgumentsForBuiltin_40_Input_Input_i32_i32(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 40);
    }

    #[inline]
    pub unsafe fn CallBuiltin_17_Input_Input_u32_ref(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_17_Input_Input_u32_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 17);
    }

    #[inline]
    pub unsafe fn CallBuiltin_16_Input_Input_u32_ref(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_16_Input_Input_u32_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 16);
    }

    #[inline]
    pub unsafe fn CallBuiltin_15_Input_Input_u32_ref(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_15_Input_Input_u32_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 15);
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
        args_5: *mut ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
    ) {
        MoveArgumentsForBuiltin_34_Input_Input_530a(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 34);
    }

    #[inline]
    pub unsafe fn CallBuiltin_22_Input_Input_u32_ref(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_22_Input_Input_u32_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 22);
    }

    #[inline]
    pub unsafe fn CallBuiltin_21_Input_Input_u32_ref(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_21_Input_Input_u32_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 21);
    }

    #[inline]
    pub unsafe fn CallBuiltin_20_Input_Input_u32_ref(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_20_Input_Input_u32_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 20);
    }

    #[inline]
    pub unsafe fn CallBuiltin_917_Input_Tagged_Smi(this: *mut Self, args: *mut Input, args_2: *mut Tagged_Smi) {
        MoveArgumentsForBuiltin_917_Input_Tagged_Smi(this, args, args_2);
        Self::CallBuiltin(this, 917);
    }

    #[inline]
    pub unsafe fn CallBuiltin_54_Input_Input_Input_i32_i32(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut i32,
    ) {
        MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 54);
    }

    #[inline]
    pub unsafe fn CallBuiltin_58_Input_Input_Input_i32_i32(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut i32,
    ) {
        MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 58);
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
        args_7: *mut Handle_FeedbackVector,
        args_8: *mut ranges_transform_view_iota_view_i32_i32_Lambda_5fc42,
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
        args_6: *mut Handle_FeedbackVector,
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
    pub unsafe fn CallBuiltin_255_8b14(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Handle_FeedbackVector,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_HeapObject,
        args_5: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_255_f7de(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 255);
    }

    #[inline]
    pub unsafe fn CallBuiltin_256_0002(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Handle_FeedbackVector,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_ObjectBoilerplateDescription,
        args_5: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_256_393c(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 256);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1069_42ab(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Handle_FeedbackVector,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_String_,
        args_5: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1069_df53(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1069);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1070_419c(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Handle_FeedbackVector,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_HeapObject,
        args_5: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1070_ff3f(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1070);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1072_fd3f(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Handle_FeedbackVector,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_ObjectBoilerplateDescription,
        args_5: *mut Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1072_c097(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1072);
    }

    #[inline]
    pub unsafe fn CallBuiltin_699_e58d(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_699_24be(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 699);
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
        args_7: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_488_Input_Input_9682(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::CallBuiltin(this, 488);
    }

    #[inline]
    pub unsafe fn CallBuiltin_478_Input_Input_4756(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Handle_Name,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_478_Input_Input_8464(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 478);
    }

    #[inline]
    pub unsafe fn CallBuiltin_481_Input_Input_fbc3(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Handle_Name,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_481_Input_Input_4490(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 481);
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
    pub unsafe fn CallBuiltin_623_b9d6(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_623_4090(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 623);
    }

    #[inline]
    pub unsafe fn CallBuiltin_675_2525(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_675_1fe8(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 675);
    }

    #[inline]
    pub unsafe fn CallBuiltin_625_cd96(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_625_b72e(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 625);
    }

    #[inline]
    pub unsafe fn CallBuiltin_64_Input_d10d(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_SharedFunctionInfo,
        args_3: *mut Handle_FeedbackCell,
    ) {
        MoveArgumentsForBuiltin_64_Input_bb0c(this, args, args_2, args_3);
        Self::CallBuiltin(this, 64);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1066_Input_Handle_ScopeInfo_u32(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_ScopeInfo,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1066);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1067_Input_Handle_ScopeInfo_u32(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_ScopeInfo,
        args_3: *mut u32,
    ) {
        MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1067);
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
        args_7: *mut Handle_FeedbackVector,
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
        args_4: *mut Handle_FeedbackVector,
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
        args_5: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_1131_Input_Input_21bf(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1131);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1128_a9b3(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Handle_SharedFunctionInfo,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_1128_2bf5(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 1128);
    }

    #[inline]
    pub unsafe fn CallBuiltin_680_4075(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_680_cf45(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 680);
    }

    #[inline]
    pub unsafe fn CallBuiltin_678_d514(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_678_572a(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 678);
    }

    #[inline]
    pub unsafe fn CallBuiltin_136_Register_ref_Register_ref(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut Register,
    ) {
        MoveArgumentsForBuiltin_136_Register_ref_Register_ref(this, args, args_2);
        Self::CallBuiltin(this, 136);
    }

    #[inline]
    pub unsafe fn CallBuiltin_137_Register_ref_Register_ref(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut Register,
    ) {
        MoveArgumentsForBuiltin_137_Register_ref_Register_ref(this, args, args_2);
        Self::CallBuiltin(this, 137);
    }

    #[inline]
    pub unsafe fn CallBuiltin_700_69cd(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_700_329d(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 700);
    }

    #[inline]
    pub unsafe fn CallBuiltin_731_Input_Input_b529(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *const Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_731_Input_Input_a353(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 731);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1083_Input(this: *mut Self, args: *mut Input) {
        MoveArgumentsForBuiltin_1083_Input(this, args);
        Self::CallBuiltin(this, 1083);
    }

    #[inline]
    pub unsafe fn CallBuiltin_463_Input_Input_dda6(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_463_Input_Input_881b(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 463);
    }

    #[inline]
    pub unsafe fn CallBuiltin_484_Input_Input_2709(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_484_Input_Input_3df6(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 484);
    }

    #[inline]
    pub unsafe fn CallBuiltin_679_fb9b(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_679_d491(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 679);
    }

    #[inline]
    pub unsafe fn CallBuiltin_677_1c08(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_677_33ac(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 677);
    }

    #[inline]
    pub unsafe fn CallBuiltin_501_Input_c9c7(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_Name,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_501_Input_e1c2(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 501);
    }

    #[inline]
    pub unsafe fn CallBuiltin_502_Input_ecfd(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_Name,
        args_3: *mut Tagged_TaggedIndex,
        args_4: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_502_Input_9d6e(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 502);
    }

    #[inline]
    pub unsafe fn CallBuiltin_437_Input_5ced(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Register,
        args_3: *mut Handle_Name,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_437_Input_800b(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 437);
    }

    #[inline]
    pub unsafe fn CallBuiltin_437_Input_Input_e219(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Handle_Name,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle_FeedbackVector,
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
        args_4: *mut Handle_Name,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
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
        args_4: *mut Handle_Name,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_461_Input_Input_d9ce(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 461);
    }

    #[inline]
    pub unsafe fn CallBuiltin_624_8135(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_624_5975(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 624);
    }

    #[inline]
    pub unsafe fn CallBuiltin_622_77ff(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_622_0eee(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 622);
    }

    #[inline]
    pub unsafe fn CallBuiltin_701_5fff(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut i32,
        args_4: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_701_6d2f(this, args, args_2, args_3, args_4);
        Self::CallBuiltin(this, 701);
    }

    #[inline]
    pub unsafe fn CallBuiltin_134_XMMRegister_ref(this: *mut Self, args: *mut XMMRegister) {
        MoveArgumentsForBuiltin_134_XMMRegister_ref(this, args);
        Self::CallBuiltin(this, 134);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1414_Register_i32_Register_ref(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut i32,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_1414_Register_i32_Register_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1414);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1412_Register_i32_Register_ref(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut i32,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_1412_Register_i32_Register_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1412);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1413_Register_i32_Register_ref(
        this: *mut Self,
        args: *mut Register,
        args_2: *mut i32,
        args_3: *mut Register,
    ) {
        MoveArgumentsForBuiltin_1413_Register_i32_Register_ref(this, args, args_2, args_3);
        Self::CallBuiltin(this, 1413);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1081_Input(this: *mut Self, args: *mut Input) {
        MoveArgumentsForBuiltin_1081_Input(this, args);
        Self::CallBuiltin(this, 1081);
    }

    #[inline]
    pub unsafe fn CallBuiltin_629_435c(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_629_4024(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 629);
    }

    #[inline]
    pub unsafe fn CallBuiltin_631_ab66(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_631_9e3a(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 631);
    }

    #[inline]
    pub unsafe fn CallBuiltin_630_46a5(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_630_f633(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 630);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1082_Input(this: *mut Self, args: *mut Input) {
        MoveArgumentsForBuiltin_1082_Input(this, args);
        Self::CallBuiltin(this, 1082);
    }

    #[inline]
    pub unsafe fn CallBuiltin_470_Input_9d55(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_Name,
        args_3: *mut Input,
        args_4: *mut Tagged_TaggedIndex,
        args_5: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_470_Input_80a2(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 470);
    }

    #[inline]
    pub unsafe fn CallBuiltin_473_Input_Input_550d(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Handle_Name,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_473_Input_Input_dfcc(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 473);
    }

    #[inline]
    pub unsafe fn CallBuiltin_491_Input_Input_3b11(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Tagged_TaggedIndex,
        args_6: *mut Handle_FeedbackVector,
    ) {
        MoveArgumentsForBuiltin_491_Input_Input_5f1c(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::CallBuiltin(this, 491);
    }

    #[inline]
    pub unsafe fn CallBuiltin_676_ed4f(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_676_e778(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 676);
    }

    #[inline]
    pub unsafe fn CallBuiltin_906_759f(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        MoveArgumentsForBuiltin_906_d3a8(this, args, args_2, args_3);
        Self::CallBuiltin(this, 906);
    }

    #[inline]
    pub unsafe fn CallBuiltin_74_Input_14f8(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Handle_InternalizedString,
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
        args: *mut Handle_NativeContext,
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
    pub unsafe fn CallBuiltin_621_54c8(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_621_f912(this, args, args_2, args_3, args_4, args_5);
        Self::CallBuiltin(this, 621);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1088_Input_Input(this: *mut Self, args: *mut Input, args_2: *mut Input) {
        MoveArgumentsForBuiltin_1088_Input_Input(this, args, args_2);
        Self::CallBuiltin(this, 1088);
    }

    #[inline]
    pub unsafe fn CallBuiltin_140_c0bf(this: *mut Self, args: *mut Handle_NativeContext, args_2: *mut Register) {
        MoveArgumentsForBuiltin_140_dd20(this, args, args_2);
        Self::CallBuiltin(this, 140);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1080_fc8a(this: *mut Self, args: *mut Handle_NativeContext, args_2: *mut Register) {
        MoveArgumentsForBuiltin_1080_e5da(this, args, args_2);
        Self::CallBuiltin(this, 1080);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1089_Handle_NativeContext_Input(
        this: *mut Self,
        args: *mut Handle_NativeContext,
        args_2: *mut Input,
    ) {
        MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input(this, args, args_2);
        Self::CallBuiltin(this, 1089);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1089_Input_Input(this: *mut Self, args: *mut Input, args_2: *mut Input) {
        MoveArgumentsForBuiltin_1089_Input_Input(this, args, args_2);
        Self::CallBuiltin(this, 1089);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1051_Input_Input(this: *mut Self, args: *mut Input, args_2: *mut Input) {
        MoveArgumentsForBuiltin_1051_Input_Input(this, args, args_2);
        Self::CallBuiltin(this, 1051);
    }

    #[inline]
    pub unsafe fn CallBuiltin_1052_Input_Input(this: *mut Self, args: *mut Input, args_2: *mut Input) {
        MoveArgumentsForBuiltin_1052_Input_Input(this, args, args_2);
        Self::CallBuiltin(this, 1052);
    }

    #[inline]
    pub unsafe fn CallRuntime(this: *mut Self, fid: Runtime_FunctionId) {
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        let mut reset_temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut reset_temps, this);
        let _reset_temps = rt::guard(&raw mut reset_temps);
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ResetToDefault(
            &raw mut reset_temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        MacroAssembler::CallRuntime(this as *mut MacroAssembler, fid);
    }

    #[inline]
    pub unsafe fn CallRuntime_i32(this: *mut Self, fid: Runtime_FunctionId, num_args: i32) {
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        let mut reset_temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut reset_temps, this);
        let _reset_temps = rt::guard(&raw mut reset_temps);
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ResetToDefault(
            &raw mut reset_temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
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
        let cond = Self::TrySmiTagInt32(this, dst, src);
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
        let cond = Self::TrySmiTagInt32(this, dst, src);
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
        let cond = Self::TrySmiTagInt32(this, dst, src);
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
        let cond = Self::TrySmiTagInt32(this, dst, src);
    }

    #[inline]
    pub unsafe fn UncheckedSmiTagUint32(this: *mut Self, reg: Register) {
        Self::UncheckedSmiTagUint32_Register(this, reg, reg);
    }

    #[inline]
    pub unsafe fn CheckIntPtrIsSmi(this: *mut Self, obj: Register, fail: *mut Label, distance: Label_Distance) {
        // TODO(388844115): Optimize this per platform.
        let kSmiMaxValueInt32: i32 = Smi::kMaxValue;
        let kSmiMinValueInt32: i32 = Smi::kMinValue;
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
        let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
        let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
            FIRST_STRING_TYPE,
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
                FIRST_STRING_TYPE,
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
            t_1.live()
        };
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
        RegListBase_XMMRegister::set(&raw mut register_snapshot.live_double_registers, value);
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
                Handle_HeapObject::new_JSObject(JSObjectRef::object(
                    &PolymorphicAccessInfo::holder(access_info).value(),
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
        } else if FlagValues::debug_code.to_bool() {
        }
        // For heap objects, check the map's undetectable bit.
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        Self::TestUint8AndJumpIfAllClear(
            this,
            FieldMemOperand(scratch, offset_of!(Map, bit_field_) as i32),
            BitField_bool_1_1_u8::kMask,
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
        } else if FlagValues::debug_code.to_bool() {
        }
        // For heap objects, check the map's undetectable bit.
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        Self::TestUint8AndJumpIfAnySet(
            this,
            FieldMemOperand(scratch, offset_of!(Map, bit_field_) as i32),
            BitField_bool_1_1_u8::kMask,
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
        } else if FlagValues::debug_code.to_bool() {
        }
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        Self::TestUint8AndJumpIfAllClear(
            this,
            FieldMemOperand(scratch, offset_of!(Map, bit_field_) as i32),
            BitField_bool_0_1_u8::kMask,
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
            RegListBase_Register::clear(&raw mut snapshot.live_registers, result_reg);
            RegListBase_Register::clear(&raw mut snapshot.live_tagged_registers, result_reg);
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
        let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        if check_type == check_type::kCheckHeapObject {
            // Check if {{value}} is Smi. Going through JumpIfSmi rather than a
            // CheckSmi condition lets arm64 use tbz instead of tst+b.eq.
            if FlagValues::code_comments.to_bool() {
                AssemblerBase::RecordComment(
                    this as *mut AssemblerBase,
                    string_view { __data_: c"-- Jump to deferred code".as_ptr(), __size_: 24 },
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
        } else if FlagValues::debug_code.to_bool() {
        }
        // Check if {{value}} is a falsey root or the true value.
        // Undefined is the first root, so it's the smallest possible pointer
        // value, which means we don't have to subtract it for the range check.
        let roots = ReadOnlyRoots::new_Isolate_ptr((*(this as *mut MacroAssemblerBase)).isolate_);
        Self::CompareInt32AndJumpIf(
            this,
            value,
            StaticReadOnlyRoot::kTrueValue as i32,
            kUnsignedLessThan,
            ZoneLabelRef::op_deref(&raw mut is_false),
            Label::kFar,
        );
        // Reuse the condition flags from the above int32 compare to also check for
        // the true value itself.
        Self::JumpIf(this, kEqual, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
        let mut map = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
        MacroAssembler::LoadMap(this as *mut MacroAssembler, map, value);
        if !CompilationDependencies::DependOnNoUndetectableObjectsProtector(JSHeapBroker::dependencies(
            MaglevCompilationInfo::broker(Self::compilation_info(this)),
        )) {
            // Check if {{value}} is undetectable.
            Self::TestUint8AndJumpIfAnySet(
                this,
                FieldMemOperand(map, offset_of!(Map, bit_field_) as i32),
                BitField_bool_1_1_u8::kMask,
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
        let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, masm);
        let _temps = rt::guard(&raw mut temps);
        MaglevAssembler_TemporaryRegisterScope::IncludeScratch(&raw mut temps, map);
        MaglevAssembler::TestInt32AndJumpIfAllClear(
            masm,
            FieldMemOperand(value, offset_of!(BigInt, base.bitfield_) as i32),
            BitField_u32_8_24::kMask as i32,
            ZoneLabelRef::op_deref(&raw mut is_false),
            Label::kFar,
        );
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut is_true), Label::kFar);
    }
}

impl MaglevAssembler {
    pub unsafe fn TryLoadRoot(this: *mut Self, dst: Register, obj: Handle_HeapObject) -> bool {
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
                let int_value = Int32Constant::value(NodeBase::Cast_Int32Constant(&raw mut (*value).base.base));
                if Smi::IsValid_i32(int_value) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(int_value));
                } else {
                    Self::MoveHeapNumber(this, dst, int_value as f64);
                }
                return;
            }
            opcode::kIntPtrConstant => {
                let intptr_value = IntPtrConstant::value(NodeBase::Cast_IntPtrConstant(&raw mut (*value).base.base));
                if intptr_value <= i32::MAX as isize && Smi::IsValid_i32(intptr_value as i32) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(intptr_value as i32));
                } else {
                    Self::MoveHeapNumber(this, dst, intptr_value as f64);
                }
                return;
            }
            opcode::kUint32Constant => {
                let uint_value = Uint32Constant::value(NodeBase::Cast_Uint32Constant(&raw mut (*value).base.base));
                if Smi::IsValid_u32(uint_value) {
                    Self::Move_Tagged_Smi(this, dst, Smi::FromInt(uint_value as i32));
                } else {
                    Self::MoveHeapNumber(this, dst, uint_value as f64);
                }
                return;
            }
            opcode::kFloat64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::Cast_Float64Constant(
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
                    HoleyFloat64Constant::value(NodeBase::Cast_HoleyFloat64Constant(&raw mut (*value).base.base));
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
        let mut builtin_input_value = StaticCallInterfaceDescriptor_NewHeapNumberDescriptor::GetDoubleRegisterParameter(
            NewHeapNumberDescriptor::kValue,
        );
        let src = Self::ToMemOperand(this, &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(value)));
        match NodeBase::properties(&raw const (*value).base.base).value_representation() {
            value_representation::kInt32 => {
                let mut done = Label::new();
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps = rt::guard(&raw mut temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps_2 = rt::guard(&raw mut temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps_3 = rt::guard(&raw mut temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps = rt::guard(&raw mut temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
                    SYMBOL_TYPE,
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
                    BIGINT_TYPE,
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
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps_2 = rt::guard(&raw mut temps);
                let map = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
                Self::JumpIfSmi(this, object, is_false, false_distance);
                // Check it has the undetectable bit set and it is not null.
                MacroAssembler::LoadMap(this as *mut MacroAssembler, map, object);
                Self::TestUint8AndJumpIfAllClear(
                    this,
                    FieldMemOperand(map, offset_of!(Map, bit_field_) as i32),
                    BitField_bool_1_1_u8::kMask,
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
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps_3 = rt::guard(&raw mut temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
                let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
                MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
                let _temps_4 = rt::guard(&raw mut temps);
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
                Self::JumpIfSmi(this, object, is_false, false_distance);
                // If the object is null then return true.
                Self::JumpIfRoot(this, object, root_index::kNullValue, is_true, true_distance);
                // Check if the object is a receiver type,
                MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
                Self::CompareInstanceTypeAndJumpIf(
                    this,
                    scratch,
                    FIRST_JS_RECEIVER_TYPE,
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
            &mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_0_Lambda { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut value_is_compressed,
        );
        if value_can_be_smi == 0 {}
        MacroAssembler::MaybeJumpIfReadOnlyOrSmallSmi(
            this as *mut MacroAssembler,
            value,
            ZoneLabelRef::op_deref(&raw mut done),
        );
        if value_can_be_smi != 0 {
            Self::JumpIfSmi(this, value, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        }
        let mut temp = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temp, this);
        let _temp = rt::guard(&raw mut temp);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temp);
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
            &mut MaglevAssembler_CheckAndEmitDeferredWriteBarrier_1_Lambda { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut value_is_compressed,
        );
        if value_can_be_smi == 0 {}
        MacroAssembler::MaybeJumpIfReadOnlyOrSmallSmi(
            this as *mut MacroAssembler,
            value,
            ZoneLabelRef::op_deref(&raw mut done),
        );
        if value_can_be_smi != 0 {
            Self::JumpIfSmi(this, value, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        }
        let mut temp = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temp, this);
        let _temp = rt::guard(&raw mut temp);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temp);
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
pub struct MaglevAssembler_CheckAndEmitDeferredWriteBarrier_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_CheckAndEmitDeferredWriteBarrier_1_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_CheckAndEmitDeferredWriteBarrier_0_Lambda {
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
    pub unsafe fn to_fn(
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
        if PointerCompressionIsEnabled() && value_type as i32 == MaglevAssembler::kValueIsCompressed as i32 {
            MacroAssembler::DecompressTagged_Register(masm as *mut MacroAssembler, value, value);
        }
        {
            // Use the value as the scratch register if possible, since
            // CheckPageFlag emits slightly better code when value == scratch.
            let mut temp = rt::room!(MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temp, masm);
            let _temp = rt::guard(&raw mut temp);
            let mut scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temp);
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
        let mut saved = RegListBase_Register::new();
        rt::check!(
            register_snapshot.live_registers.op_sub_RegListBase_Register(kAllocatableGeneralRegisters).is_empty(),
            V8_Fatal,
            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
        );
        if object.base.op_ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase_Register::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase_Register::set(&raw mut saved, slot_reg);
        }
        MacroAssembler::PushAll(masm as *mut MacroAssembler, saved);
        {
            let mut temp = rt::room!(MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temp, masm);
            let _temp_2 = rt::guard(&raw mut temp);
            if object.base.op_ne(stub_object_reg.base) {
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

impl MaglevAssembler_CheckAndEmitDeferredWriteBarrier_1_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: Register,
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
        p3: u8,
        p4: u8,
        p5: RegisterSnapshot,
        p6: MaglevAssembler_ValueIsCompressed,
    ) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4), p5, p6)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed)>
    {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        mut offset: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: MaglevAssembler_ValueIsCompressed,
    ) {
        if PointerCompressionIsEnabled() && value_type as i32 == MaglevAssembler::kValueIsCompressed as i32 {
            MacroAssembler::DecompressTagged_Register(masm as *mut MacroAssembler, value, value);
        }
        {
            // Use the value as the scratch register if possible, since
            // CheckPageFlag emits slightly better code when value == scratch.
            let mut temp = rt::room!(MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temp, masm);
            let _temp = rt::guard(&raw mut temp);
            let mut scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temp);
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
        let mut saved = RegListBase_Register::new();
        rt::check!(
            register_snapshot.live_registers.op_sub_RegListBase_Register(kAllocatableGeneralRegisters).is_empty(),
            V8_Fatal,
            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
        );
        if object.base.op_ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase_Register::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase_Register::set(&raw mut saved, slot_reg);
        }
        MacroAssembler::PushAll(masm as *mut MacroAssembler, saved);
        {
            let mut temp = rt::room!(MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temp, masm);
            let _temp_2 = rt::guard(&raw mut temp);
            if offset.base.op_eq(stub_object_reg.base) || offset.base.op_eq(slot_reg.base) {
                // Move the offset into a scratch register before setting up
                // stub_object_reg or slot_reg, in case it aliases one of them and
                // is clobbered by the write to them.
                // TODO(leszeks): We could instead be smarter in
                // SetSlotAddressForFixedArrayElement and allow the slot_reg to
                // alias either object or offset.
                let mut scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temp);
                MaglevAssembler::Move_Register(masm, scratch, offset);
                offset = scratch;
            }
            if object.base.op_ne(stub_object_reg.base) {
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
        let mut saved = RegListBase_Register::new();
        if object.base.op_ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase_Register::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase_Register::set(&raw mut saved, slot_reg);
        }
        if register_snapshot.live_registers.has(tag_reg) {
            RegListBase_Register::set(&raw mut saved, tag_reg);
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
            Self::JumpIfObjectType(this, array, WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE, &raw mut ok, Label::kNear);
            Self::AssertObjectType(this, array, FIXED_ARRAY_TYPE, abort_reason::kUnexpectedInstanceType);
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
        let mut return_val = RegisterBase_Register_16::no_reg();
        {
            let mut save_register_state = SaveRegisterStateForCall::new(this, *register_snapshot);
            let _save_register_state = rt::guard(&raw mut save_register_state);
            Self::Push_Register(this, object);
            Self::Move_Handle_HeapObject(
                this,
                kContextRegister,
                Handle_HeapObject::new_NativeContext(NativeContextRef::object(&Self::native_context(this))),
            );
            Self::CallRuntime(this, Runtime::kTryMigrateInstance);
            SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
            // Make sure the return value is preserved across the live register
            // restoring pop all.
            return_val = kReturnRegister0;
            let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
            let _temps = rt::guard(&raw mut temps);
            let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(&raw mut temps);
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
            Handle_HeapObject::new_NativeContext(NativeContextRef::object(&Self::native_context(this))),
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
    MacroAssembler::DecodeField_BitField_u32_0_3_u8(masm as *mut MacroAssembler, scratch1);
    MaglevAssembler::JumpIfByte(
        masm,
        kUnsignedLessThanEqual,
        scratch1,
        ReduceInterruptBudgetForLoop::loop_depth(node),
        ZoneLabelRef::op_deref(&raw mut no_code_for_osr),
        Label::kFar,
    );
    // If tiering is already in progress wait.
    MaglevAssembler::TestUint8AndJumpIfAnySet(
        masm,
        FieldMemOperand(scratch0, offset_of!(FeedbackVector, flags_) as i32),
        BitField_bool_1_1_u16::kMask as u8,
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
            Handle_HeapObject::new_NativeContext(NativeContextRef::object(&MaglevAssembler::native_context(masm))),
        );
        MaglevAssembler::CallRuntime_i32(masm, Runtime::kCompileOptimizedOSRFromMaglev, 1);
        SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
        MaglevAssembler::Move_Register(masm, scratch1, kReturnRegister0);
    }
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
        MaglevAssembler::EmitEagerDeopt_ReduceInterruptBudgetForLoop(
            masm,
            node,
            deoptimize_reason::kPrepareForOnStackReplacement,
        );
    } else {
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
        let mut temps = rt::room!(MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let mut scratch0 = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            &raw mut temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        let mut scratch1 = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            &raw mut temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        let osr_state = scratch1;
        Self::Move_Handle_HeapObject(
            this,
            scratch0,
            Handle_HeapObject::new_FeedbackVector(FeedbackVectorRef::object(&MaglevCompilationUnit::feedback(
                MaglevCompilationInfo::toplevel_compilation_unit(Self::compilation_info(this)),
            ))),
        );
        Self::LoadByte(this, osr_state, FieldMemOperand(scratch0, offset_of!(FeedbackVector, osr_state_) as i32));
        let mut no_code_for_osr = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        if (*v8_flags.p()).maglev_osr.to_bool() {
            // In case we use maglev_osr, we need to explicitly know if there is
            // turbofan code waiting for us (i.e., ignore the
            // MaybeHasMaglevOsrCodeBit).
            MacroAssembler::DecodeField_da9e(this as *mut MacroAssembler, osr_state);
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

// Label allowed to be passed to deferred code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLabelRef {
    pub label_: *mut Label,
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { label_: Zone::New_Label(zone) } }

    #[inline]
    pub unsafe fn UnsafeFromLabelPointer(label: *mut Label) -> Self {
        // This is an unsafe operation, {label} must be zone allocated.
        Self::new_Label_ptr(label)
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Label { (*this).label_ }

    // Unsafe constructor. {label} must be zone allocated.
    #[inline]
    pub unsafe fn new_Label_ptr(label: *mut Label) -> Self { Self { label_: label } }
}

// The slot index is the offset from the frame pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSlot {
    pub index: i32,
}

// Helper for generating the platform-specific parts of map comparison
// operations.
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
            variant_Zone_ptr_AccountingAllocator_ptr::new_Zone_ptr_ref_0_0_0_Zone_ptr_0_0(zone),
            CodeObjectRequired::new(false),
            unique_ptr_AssemblerBuffer::new_default_delete_AssemblerBuffer_0(),
        );
        *(this as *mut *const rt::Table) = &raw const MaglevAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).code_gen_state_ = code_gen_state;
        (*this).scratch_register_scope_ = std::ptr::null_mut::<MaglevAssembler_TemporaryRegisterScope>();
    }

    #[inline]
    pub unsafe fn GetAllocatableRegisters() -> RegListBase_Register { kAllocatableGeneralRegisters }

    #[inline]
    pub unsafe fn GetAllocatableDoubleRegisters() -> RegListBase_XMMRegister { kAllocatableDoubleRegisters }

    #[inline]
    pub unsafe fn GetFramePointerOffsetForStackSlot_AllocatedOperand_ref(
        this: *mut Self,
        operand: AllocatedOperand,
    ) -> i32 {
        let mut index: i32 = operand.base.index();
        if operand.base.representation() != machine_representation::kTagged {
            index = index.wrapping_add(MaglevCodeGenState::tagged_slots(Self::code_gen_state(this)));
        }
        Self::GetFramePointerOffsetForStackSlot(this, index)
    }

    #[inline]
    pub unsafe fn LoadBitField_BitField_i32_0_10(this: *mut Self, result: Register, operand: Operand) {
        Self::LoadUnsignedField(this, result, operand, MaglevAssembler_LoadBitField_BitField_i32_0_10_load_size);
        MacroAssembler::DecodeField_BitField_i32_0_10(this as *mut MacroAssembler, result);
    }

    #[inline]
    pub unsafe fn LoadBitField_BitField_ElementsKind_2_6_u8(this: *mut Self, result: Register, operand: Operand) {
        Self::LoadUnsignedField(
            this,
            result,
            operand,
            MaglevAssembler_LoadBitField_BitField_ElementsKind_2_6_u8_load_size,
        );
        MacroAssembler::DecodeField_BitField_ElementsKind_2_6_u8(this as *mut MacroAssembler, result);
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

// Shared logic for per-architecture TemporaryRegisterScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope {
    pub masm_: *mut MaglevAssembler,
    pub prev_scope_: *mut MaglevAssembler_TemporaryRegisterScope,
    pub available_: RegListBase_Register,
    pub available_double_: RegListBase_XMMRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData {
    pub available_: RegListBase_Register,
    pub available_double_: RegListBase_XMMRegister,
}

impl MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, masm: *mut MaglevAssembler) {
        (*this).masm_ = masm;
        (*this).prev_scope_ = (*masm).scratch_register_scope_;
        if !(*masm).scratch_register_scope_.is_null() {
            (*this).available_ = (*((*this).prev_scope_ as *mut Self)).available_;
        } else {
            (*this).available_ = RegListBase_Register::new();
        }
        if !(*masm).scratch_register_scope_.is_null() {
            (*this).available_double_ = (*((*this).prev_scope_ as *mut Self)).available_double_;
        } else {
            (*this).available_double_ = RegListBase_XMMRegister::new();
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
    pub unsafe fn dtor(this: *mut Self) { (*(*this).masm_).scratch_register_scope_ = (*this).prev_scope_; }

    #[inline]
    pub unsafe fn ResetToDefault(this: *mut Self) {
        (*this).available_ = RegListBase_Register::new();
        (*this).available_double_ = RegListBase_XMMRegister::new();
        MaglevAssembler_TemporaryRegisterScope::ResetToDefaultImpl(this as *mut MaglevAssembler_TemporaryRegisterScope);
    }

    #[inline]
    pub unsafe fn Acquire(this: *mut Self) -> Register {
        rt::check!(!(*this).available_.is_empty(), V8_Fatal, c"!available_.is_empty()");
        RegListBase_Register::PopFirst(&raw mut (*this).available_)
    }

    #[inline]
    pub unsafe fn Include(this: *mut Self, list: RegListBase_Register) {
        (*this).available_ = (*this).available_.op_or(list);
    }

    #[inline]
    pub unsafe fn AcquireDouble(this: *mut Self) -> XMMRegister {
        rt::check!(!(*this).available_double_.is_empty(), V8_Fatal, c"!available_double_.is_empty()");
        RegListBase_XMMRegister::PopFirst(&raw mut (*this).available_double_)
    }

    #[inline]
    pub unsafe fn IncludeDouble(this: *mut Self, list: RegListBase_XMMRegister) {
        (*this).available_double_ = (*this).available_double_.op_or(list);
    }

    #[inline]
    pub unsafe fn Available(this: *mut Self) -> RegListBase_Register { (*this).available_ }

    #[inline]
    pub unsafe fn SetAvailable(this: *mut Self, list: RegListBase_Register) { (*this).available_ = list; }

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
        let mut safepoint = rt::room!(MaglevSafepointTableBuilder_Safepoint);
        MaglevSafepointTableBuilder::DefineSafepoint(
            &raw mut safepoint,
            MaglevAssembler::safepoint_table_builder((*this).masm),
            (*this).masm as *mut Assembler,
        );
        let _safepoint = rt::guard(&raw mut safepoint);
        let mut pushed_reg_index: i32 = 0;
        let mut begin_1: RegListBase_Register_Iterator_ = (*this).snapshot_.live_registers.begin();
        let end_1: RegListBase_Register_Iterator_ = (*this).snapshot_.live_registers.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            if (*this).snapshot_.live_tagged_registers.has(reg) {
                MaglevSafepointTableBuilder_Safepoint::DefineTaggedRegister(&raw mut safepoint, pushed_reg_index);
            }
            pushed_reg_index = pushed_reg_index.wrapping_add(1);
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
        let num_double_slots =
            (*this).snapshot_.live_double_registers.Count().wrapping_mul((kDoubleSize / kSystemPointerSize) as u32)
                as i32;
        MaglevSafepointTableBuilder_Safepoint::SetNumExtraSpillSlots(
            &raw mut safepoint,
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
    #[inline]
    pub unsafe fn IsDeoptLabel(this: *mut Self, label: *mut Label) -> bool {
        let range_1: *const vector_EagerDeoptInfo_ptr = MaglevCodeGenState::eager_deopts((*this).code_gen_state_);
        for deopt in rt::values(
            vector_EagerDeoptInfo_ptr::begin(range_1).__i_,
            vector_EagerDeoptInfo_ptr::end_const(range_1).__i_,
        ) {
            if DeoptInfo::deopt_entry_label(deopt as *mut DeoptInfo) == label {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(&raw mut (*node).base.base) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_19e9(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckSmi(this: *mut Self, node: *mut CheckSmi, reason: DeoptimizeReason) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_4448(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(&raw mut (*node).base.base) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_6824(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(&raw mut (*node).base.base) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_5637(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Deopt(this: *mut Self, node: *mut Deopt, reason: DeoptimizeReason) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32AddWithOverflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(&raw mut (*node).base.base) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base) as *mut DeoptInfo
        )
    }

    #[inline]
    pub unsafe fn GetDeoptLabel_4366(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(&raw mut (*node).base.base);
        if EagerDeoptInfo::reason(deopt_info) != deoptimize_reason::kUnknown {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::PushEagerDeopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(&raw mut (*node).base.base) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            string_view { __data_: c"-- jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5d84.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel_CheckValueEqualsString(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_Deopt(this: *mut Self, node: *mut Deopt, reason: DeoptimizeReason) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            string_view { __data_: c"-- jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b87c.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel_Deopt(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            string_view { __data_: c"-- jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4afe.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel_Int32DivideWithOverflow(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            string_view { __data_: c"-- jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d46f6.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel_Int32ModulusWithOverflow(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            string_view { __data_: c"-- jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9890d.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel_ReduceInterruptBudgetForLoop(this, node, reason));
    }

    #[inline]
    pub unsafe fn EmitEagerDeopt_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        reason: DeoptimizeReason,
    ) {
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            string_view { __data_: c"-- jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80cc6.p() }),
        );
        Self::JumpToDeopt(this, Self::GetDeoptLabel_TransitionElementsKindOrCheckMap(this, node, reason));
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d2c5.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckJSDataViewBounds(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e52dd.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckNotHole(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_acdac.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckNotUndefined(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27ad8.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckNumber(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_15980.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckTypedArrayValid(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89ca9.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckUint32IsSmi(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9be98.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckValueEqualsString(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_401b0.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_CheckedIntPtrToInt32(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0df48.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32AbsWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ab7d.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32AddWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a412.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32DecrementWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4442a.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32DivideWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d873a.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32IncrementWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30320.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32ModulusWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52dc8.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32MultiplyWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f08aa.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32NegateWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f6e3.p() }),
        );
        Self::JumpIf(this, cond, Self::GetDeoptLabel_Int32SubtractWithOverflow(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2039.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckHeapObject(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e732.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckInstanceType(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35b9c.p() }),
        );
        Self::JumpIfSmi(
            this,
            object,
            Self::GetDeoptLabel_CheckJSReceiverOrNullOrUndefined(this, node, reason),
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9546.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckMaps(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd1e6.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckMapsWithMigration(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99f61.p() }),
        );
        Self::JumpIfSmi(
            this,
            object,
            Self::GetDeoptLabel_CheckMapsWithMigrationAndDeopt(this, node, reason),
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41a21.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckString(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6eac5.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckStringOrOddball(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2c691.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckStringOrStringWrapper(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8dc0a.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckSymbol(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1c29.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckValueEqualsString(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ff90.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_CheckedInternalizedString(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dc416.p() }),
        );
        Self::JumpIfSmi(this, object, Self::GetDeoptLabel_MaybeGrowFastElements(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_976a7.p() }),
        );
        Self::JumpIfNotSmi(this, object, Self::GetDeoptLabel_CheckSmi(this, node, reason), Label::kFar);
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
            string_view { __data_: c"-- Jump to eager deopt".as_ptr(), __size_: 22 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23f1c.p() }),
        );
        Self::JumpIfNotSmi(this, object, Self::GetDeoptLabel_CheckedSmiUntag(this, node, reason), Label::kFar);
    }
}

// Helpers for pushing arguments.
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

pub unsafe fn RepeatValue_Register(val: Register, count: i32) -> iterator_range_RepeatIterator_Register {
    make_iterator_range_RepeatIterator_Register(
        RepeatIterator_Register::new(val, 0),
        RepeatIterator_Register::new(val, count),
    )
}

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
