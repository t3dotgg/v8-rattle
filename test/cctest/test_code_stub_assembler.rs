// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::imports::nan;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, backing_store_initialization_mode};
use crate::include::v8_data::Data;
use crate::include::v8_internal::{
    GB, MB, PlatformSmiTagging, SmiValuesAre32Bits, kSmiMaxValue, kSmiMinValue, kSmiTagSize, kSmiValueSize,
};
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_Promise, Local_Value};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_promise::{Promise, PromiseHookType};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitField_u32_8_23;
use crate::src::base::bits::{SignedMulHigh32, SignedMulHigh64, UnsignedMulHigh32, UnsignedMulHigh64};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpGEImpl_usize_usize,
    CmpLTImpl_i32_i32, CmpLTImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal,
};
use crate::src::base::macros::bit_cast_f64_usize;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    ArrayVector_u8_5, base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::__functional::function::{__Cr_function_fn_12ddf, __Cr_function_fn_dc6de};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_FixedArray, optional_TNode_HeapObject, optional_TNode_Int32T, optional_TNode_IntPtrT,
    optional_TNode_Map, optional_TNode_NativeContext, optional_TNode_Smi,
};
use crate::src::builtins::copies::lib::__utility::pair::make_pair_MachineType_0d3f;
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::src::base::flags::{Flags_AllocationFlag_u8, Flags_ExtractFixedArrayFlag_i32};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_NameDictionary, TNode_OrderedHashMap, TNode_OrderedHashSet, TNode_OrderedNameDictionary,
    TNode_Union_JSFunction_Undefined, TNode_Union_JSReceiver_Undefined,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_BoolT,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_Name, TypedCodeAssemblerVariable_Smi,
};
use crate::src::builtins::copies::src::zone::zone_containers::ZoneVector_CodeAssemblerVariable_ptr;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, builtin_call_jump_mode};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag,
    code_stub_assembler_extract_fixed_array_flag, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::JSTrampolineDescriptor;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny,
    TNode_MaybeObject, TNode_Object, TNode_Smi, TNode_True, TNode_Uint32T, TNode_Word32T, TNode_Word64T, TNode_WordT,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, CallJumpMode, JSParameterCount, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, branch_hint,
    call_jump_mode, goto_hint, kAcquireLoad, kDontThrow, kExternalInt32Array, kJSArgcReceiverSlots, kMaxInt,
    kMaxSafeInteger, kShortBuiltinCallsOldSpaceSizeThreshold, kTaggedSize, language_mode, new_js_object_type,
    save_fp_regs_mode,
};
use crate::src::common::operation::operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, TypedCodeAssemblerVariable_Object,
    check_bounds,
};
use crate::src::compiler::node::Node;
use crate::src::copies::base::logging::{
    CmpEQImpl_0648, CmpEQImpl_5af9, CmpEQImpl_7a1b, CmpEQImpl_ElementsKind_ElementsKind,
    CmpEQImpl_InstanceType_InstanceType, CmpEQImpl_PromiseState_PromiseState, CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref,
    CmpEQImpl_i32_isize, CmpEQImpl_i32_u32, CmpEQImpl_isize_isize, CmpEQImpl_u16_u16, CmpEQImpl_u32_u32,
    CmpEQImpl_u8_u8, CmpEQImpl_usize_i32, CmpLEImpl_u32_i32, CmpLEImpl_u32_u32, CmpLTImpl_i32_u32, CmpLTImpl_u32_u32,
};
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::copies::lib::__optional::optional::optional_MachineType;
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::copies::lib::__vector::vector::vector_Handle_JSObject;
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::FlattenIntoArrayWithMapFnDescriptor;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_Context, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_HeapNumber, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSArray,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NameDictionary, DirectHandle_Object, DirectHandle_OrderedHashMap, DirectHandle_OrderedHashSet,
    DirectHandle_OrderedNameDictionary, DirectHandle_PropertyArray, DirectHandle_Smi, DirectHandle_String_,
    HandleScope, Handle_AccessorPair, Handle_HeapNumber, Handle_HeapObject, Handle_JSAny, Handle_JSFunction,
    Handle_JSObject, Handle_Map, Handle_Name, Handle_NameDictionary, Handle_Object, Handle_OrderedHashMap,
    Handle_OrderedHashSet, Handle_OrderedNameDictionary, Handle_Smi, Handle_String_, Handle_TransitionArray,
    direct_handle_JSAny, handle_FixedArrayBase, handle_JSFunction, handle_Map, handle_NameDictionary, handle_Smi,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_AllocationSite, MaybeDirectHandle_Object, kNullMaybeHandle};
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::{DoubleToInt32, NumberToInt64, NumberToUint32};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{
    Cast_0543, Cast_AccessorPair_Object_DirectHandle, Cast_ByteArray_Object_Tagged, Cast_Context_Context_Tagged,
    Cast_Context_Object_DirectHandle, Cast_FixedArray_Object_DirectHandle, Cast_FixedArray_Object_Handle,
    Cast_FixedArray_Object_Tagged, Cast_FixedDoubleArray_19de, Cast_HeapNumber_Object_Tagged,
    Cast_HeapObject_Object_Handle, Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Handle,
    Cast_JSObject_Object_DirectHandle, Cast_JSObject_Object_Handle, Cast_JSPromise_Object_DirectHandle,
    Cast_SeqOneByteString_String__Handle, Cast_SeqTwoByteString_String__Handle, Cast_Smi_Object_Handle,
    Cast_Smi_Object_Tagged, Cast_String__Object_DirectHandle, Cast_String__Object_Handle, Cast_String__Object_Tagged,
    Cast_TransitionArray_76be,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseNameDictionary_GlobalDictionary_1cb1, BaseNameDictionary_NameDictionary_b017, Dictionary_NumberDictionary_34b2,
    NameDictionary,
};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, FAST_STRING_WRAPPER_ELEMENTS, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS,
    HOLEY_SMI_ELEMENTS, INT32_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::hash_table::{
    HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9, HashTable_NumberDictionary_b611,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsContext, IsFixedArray, IsHeapNumber, IsHeapNumber_Tagged_HeapObject,
    IsInternalizedString_Tagged_HeapObject, IsJSFunction, IsJSObject_Tagged_HeapObject, IsJSPromise,
    IsJSPromise_Tagged_HeapObject, IsPromiseCapability, IsString, IsTransitionArray,
};
use crate::src::objects::instance_type::{
    JS_GLOBAL_OBJECT_TYPE, JS_GLOBAL_PROXY_TYPE, JS_OBJECT_TYPE, JS_PROXY_TYPE, ODDBALL_TYPE,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, INSERT_TRANSITION, KEEP_INOBJECT_PROPERTIES, Object, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball_predicates::{IsFalse, IsTheHole, IsTrue, IsUndefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedHashTable_OrderedHashMap_2, OrderedHashTable_OrderedHashSet_1,
    OrderedNameDictionary,
};
use crate::src::objects::promise::PromiseCapability;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, PropertyAttributesFromInt, PropertyDetails, READ_ONLY,
    Representation, property_cell_type, property_constness,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_ByteArray, Tagged_JSAny, Tagged_Map, Tagged_Object, Tagged_Smi};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::char_predicates::IsWhiteSpaceOrLineTerminator;
use crate::src::utils::utils::ComputeSeededHash;
use crate::test_::cctest::cctest::{CcTest, CompileRun};
use crate::test_::cctest::cctest_utils::GetStackPointer;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::__functional::function::{
    __Cr_function_fn_01326, __Cr_function_fn_42d1d, __Cr_function_fn_54b69, __Cr_function_fn_66bd4,
    __Cr_function_fn_9cf59, __Cr_function_fn_9d78a, __Cr_function_fn_f4560, __Cr_function_fn_f97b0,
};
use crate::test_::cctest::copies::lib::__utility::pair::{
    make_pair_MachineType_TNode_Smi, make_pair_MachineType_ref_TNode_IntPtrT,
};
use crate::test_::cctest::copies::lib::__vector::vector::vector_pair_u32_i32;
use crate::test_::cctest::copies::lib::initializer_list::initializer_list_pair_u32_i32;
use crate::test_::cctest::copies::lib::source_location::{
    __Cr_source_location___impl_value_0146f, __Cr_source_location___impl_value_0491c,
    __Cr_source_location___impl_value_0806a, __Cr_source_location___impl_value_0eb4d,
    __Cr_source_location___impl_value_11a08, __Cr_source_location___impl_value_14407,
    __Cr_source_location___impl_value_1638e, __Cr_source_location___impl_value_18657,
    __Cr_source_location___impl_value_1ac70, __Cr_source_location___impl_value_1bee6,
    __Cr_source_location___impl_value_1c26f, __Cr_source_location___impl_value_1defc,
    __Cr_source_location___impl_value_1f5d4, __Cr_source_location___impl_value_227a3,
    __Cr_source_location___impl_value_229a6, __Cr_source_location___impl_value_22abf,
    __Cr_source_location___impl_value_23146, __Cr_source_location___impl_value_23d9a,
    __Cr_source_location___impl_value_247a9, __Cr_source_location___impl_value_24ab2,
    __Cr_source_location___impl_value_273ac, __Cr_source_location___impl_value_27baa,
    __Cr_source_location___impl_value_28c60, __Cr_source_location___impl_value_29480,
    __Cr_source_location___impl_value_2c20a, __Cr_source_location___impl_value_2dded,
    __Cr_source_location___impl_value_2e839, __Cr_source_location___impl_value_2fb26,
    __Cr_source_location___impl_value_2fb9d, __Cr_source_location___impl_value_30cb5,
    __Cr_source_location___impl_value_317e2, __Cr_source_location___impl_value_321d2,
    __Cr_source_location___impl_value_34d3e, __Cr_source_location___impl_value_36458,
    __Cr_source_location___impl_value_3aa8d, __Cr_source_location___impl_value_3f54b,
    __Cr_source_location___impl_value_412b7, __Cr_source_location___impl_value_41452,
    __Cr_source_location___impl_value_42f2a, __Cr_source_location___impl_value_44574,
    __Cr_source_location___impl_value_4502a, __Cr_source_location___impl_value_45bee,
    __Cr_source_location___impl_value_467ea, __Cr_source_location___impl_value_493b5,
    __Cr_source_location___impl_value_4965a, __Cr_source_location___impl_value_4a8a0,
    __Cr_source_location___impl_value_4bff5, __Cr_source_location___impl_value_4e848,
    __Cr_source_location___impl_value_53ad7, __Cr_source_location___impl_value_53d6c,
    __Cr_source_location___impl_value_5416e, __Cr_source_location___impl_value_543b9,
    __Cr_source_location___impl_value_55ddc, __Cr_source_location___impl_value_55deb,
    __Cr_source_location___impl_value_56caa, __Cr_source_location___impl_value_5a291,
    __Cr_source_location___impl_value_5a35a, __Cr_source_location___impl_value_5b654,
    __Cr_source_location___impl_value_5c60c, __Cr_source_location___impl_value_5d609,
    __Cr_source_location___impl_value_5e742, __Cr_source_location___impl_value_5e84b,
    __Cr_source_location___impl_value_60785, __Cr_source_location___impl_value_6082e,
    __Cr_source_location___impl_value_65fb0, __Cr_source_location___impl_value_665db,
    __Cr_source_location___impl_value_67a0f, __Cr_source_location___impl_value_6add1,
    __Cr_source_location___impl_value_6dba0, __Cr_source_location___impl_value_6edd6,
    __Cr_source_location___impl_value_70ad3, __Cr_source_location___impl_value_70c1c,
    __Cr_source_location___impl_value_73018, __Cr_source_location___impl_value_7d878,
    __Cr_source_location___impl_value_7ed77, __Cr_source_location___impl_value_80bd9,
    __Cr_source_location___impl_value_837e0, __Cr_source_location___impl_value_8482b,
    __Cr_source_location___impl_value_84d1e, __Cr_source_location___impl_value_8a4f1,
    __Cr_source_location___impl_value_8be56, __Cr_source_location___impl_value_8d3d0,
    __Cr_source_location___impl_value_8f367, __Cr_source_location___impl_value_9184e,
    __Cr_source_location___impl_value_94c2b, __Cr_source_location___impl_value_9ccba,
    __Cr_source_location___impl_value_9f1fa, __Cr_source_location___impl_value_a14ae,
    __Cr_source_location___impl_value_a4b67, __Cr_source_location___impl_value_a6153,
    __Cr_source_location___impl_value_a7feb, __Cr_source_location___impl_value_a80d0,
    __Cr_source_location___impl_value_a854c, __Cr_source_location___impl_value_aae39,
    __Cr_source_location___impl_value_ace26, __Cr_source_location___impl_value_afb2a,
    __Cr_source_location___impl_value_afd8b, __Cr_source_location___impl_value_b1883,
    __Cr_source_location___impl_value_b3487, __Cr_source_location___impl_value_b5f2b,
    __Cr_source_location___impl_value_b6baf, __Cr_source_location___impl_value_b8d4c,
    __Cr_source_location___impl_value_ba70d, __Cr_source_location___impl_value_bf77c,
    __Cr_source_location___impl_value_c0c46, __Cr_source_location___impl_value_c1c07,
    __Cr_source_location___impl_value_c1ead, __Cr_source_location___impl_value_c6180,
    __Cr_source_location___impl_value_cdf5c, __Cr_source_location___impl_value_ce5b6,
    __Cr_source_location___impl_value_cea29, __Cr_source_location___impl_value_d83c6,
    __Cr_source_location___impl_value_d8c06, __Cr_source_location___impl_value_d9e40,
    __Cr_source_location___impl_value_db616, __Cr_source_location___impl_value_dde95,
    __Cr_source_location___impl_value_e3664, __Cr_source_location___impl_value_e4885,
    __Cr_source_location___impl_value_e6954, __Cr_source_location___impl_value_e848a,
    __Cr_source_location___impl_value_ed4b4, __Cr_source_location___impl_value_ee50e,
    __Cr_source_location___impl_value_ee624, __Cr_source_location___impl_value_f132a,
    __Cr_source_location___impl_value_f1b13, __Cr_source_location___impl_value_f6d35,
    __Cr_source_location___impl_value_f758b, __Cr_source_location___impl_value_faac2,
    __Cr_source_location___impl_value_fb4dd,
};
use crate::test_::cctest::copies::src::base::logging::{
    CmpEQImpl_55b2, CmpEQImpl_57fd, CmpEQImpl_62bd, CmpEQImpl_6649, CmpEQImpl_66f6, CmpEQImpl_79a0, CmpEQImpl_968a,
    CmpEQImpl_FunctionContextSlot_i32, CmpEQImpl_InstanceType_i32, CmpEQImpl_Tagged_Code_ref_Tagged_Code_ref,
    CmpEQImpl_aa9c, CmpEQImpl_c5f2, CmpEQImpl_ca60, CmpEQImpl_cfbb, CmpEQImpl_d7ec, CmpEQImpl_db9f, CmpEQImpl_e41c,
    CmpEQImpl_u8_u16,
};
use crate::test_::cctest::copies::src::base::vector::{ArrayVector_u16_3, ArrayVector_u16_5};
use crate::test_::cctest::copies::src::codegen::interface_descriptors::StaticCallInterfaceDescriptor_a8c4;
use crate::test_::cctest::copies::src::handles::handles::{Is_Smi_JSAny, Is_Smi_Object};
use crate::test_::cctest::copies::src::objects::casting::{
    Cast_5edc, Cast_FixedDoubleArray_Object_Tagged, Cast_JSAnyNotSmi_JSAny_Handle, Cast_JSFunction_JSAny_Tagged,
    Cast_JSObject_5e9d,
};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::{
    CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref, CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpEQImpl_c160,
    CmpEQImpl_f64_f64, CmpEQImpl_f64_i32, CmpEQImpl_f7ec, CmpEQImpl_i32_u8, CmpNEImpl_0ad5,
};
use crate::test_::shared::copies::src::objects::casting::Cast_HeapNumber_Object_Handle;
use std::mem::offset_of;

pub unsafe fn sum10(
    a0: isize,
    a1: isize,
    a2: isize,
    a3: isize,
    a4: isize,
    a5: isize,
    a6: isize,
    a7: isize,
    a8: isize,
    a9: isize,
) -> isize {
    a0.wrapping_add(a1)
        .wrapping_add(a2)
        .wrapping_add(a3)
        .wrapping_add(a4)
        .wrapping_add(a5)
        .wrapping_add(a6)
        .wrapping_add(a7)
        .wrapping_add(a8)
        .wrapping_add(a9)
}

pub unsafe fn sum3(a0: i32, a1: i32, a2: i32) -> i32 { a0.wrapping_add(a1).wrapping_add(a2) }

pub unsafe fn TestCallCFunction() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let fun_constant = CodeAssembler::ExternalConstant(
        &raw mut m.base_CodeAssembler,
        ExternalReference::Create_usize(
            rt::fn_address_with(
                sum10 as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
                rt::Signature::new(10, 0, false),
            ),
            ExternalReference::BUILTIN_CALL,
        ),
    );
    let type_intptr = MachineType::IntPtr();
    let result = CodeAssembler::UncheckedCast_IntPtrT(
        &raw mut m.base_CodeAssembler,
        CodeAssembler::CallCFunction_b990(
            &raw mut m.base_CodeAssembler,
            fun_constant.to_Node_ptr(),
            optional_MachineType::new_MachineType_ref_0(type_intptr),
            {
                let a_2 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 0);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_2)
            },
            {
                let a_4 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 1);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_4)
            },
            {
                let a_6 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 2);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_6)
            },
            {
                let a_8 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 3);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_8)
            },
            {
                let a_10 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 4);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_10)
            },
            {
                let a_12 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 5);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_12)
            },
            {
                let a_14 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 6);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_14)
            },
            {
                let a_16 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 7);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_16)
            },
            {
                let a_18 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 8);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_18)
            },
            {
                let a_20 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 9);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_20)
            },
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, result)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
    let _cmp =
        CmpEQImpl_i32_i32(45, Cast_Smi_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).value());
    rt::check!(_cmp, V8_Fatal, c"45 == Cast<Smi>(*result).value()");
}

pub static register_test_CallCFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CallCFunction() {
    CcTest::ctor(
        register_test_CallCFunction.p(),
        Some(TestCallCFunction),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CallCFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CallCFunction.p());
}

pub unsafe fn TestCallCFunctionWithCallerSavedRegisters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let fun_constant = CodeAssembler::ExternalConstant(
        &raw mut m.base_CodeAssembler,
        ExternalReference::Create_usize(
            rt::fn_address(sum3 as unsafe fn(i32, i32, i32) -> i32),
            ExternalReference::BUILTIN_CALL,
        ),
    );
    let type_intptr = MachineType::IntPtr();
    let result = CodeAssembler::UncheckedCast_IntPtrT(
        &raw mut m.base_CodeAssembler,
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_6eb4(
            &raw mut m.base_CodeAssembler,
            fun_constant.to_Node_ptr(),
            type_intptr,
            save_fp_regs_mode::kSave,
            {
                let a_2 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 0);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_2)
            },
            {
                let a_4 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 1);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_4)
            },
            {
                let a_6 = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 2);
                make_pair_MachineType_ref_TNode_IntPtrT(type_intptr, a_6)
            },
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, result)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
    let _cmp =
        CmpEQImpl_i32_i32(3, Cast_Smi_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).value());
    rt::check!(_cmp, V8_Fatal, c"3 == Cast<Smi>(*result).value()");
}

pub static register_test_CallCFunctionWithCallerSavedRegisters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CallCFunctionWithCallerSavedRegisters() {
    CcTest::ctor(
        register_test_CallCFunctionWithCallerSavedRegisters.p(),
        Some(TestCallCFunctionWithCallerSavedRegisters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CallCFunctionWithCallerSavedRegisters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CallCFunctionWithCallerSavedRegisters.p());
}

pub unsafe fn TestStoreRawArgument() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let kRawArgumentsCount: u32 = 2;
    // clang-format off
    let mut inputs: [usize; 2] = [0x12345678_9abcdef1, 0xcafebaad_deadd00d];
    // clang-format on
    {
        let mode = CodeStubAssembler::SmiToInt32(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c60c.p() }),
            ),
        );
        let mut if_clear = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_clear, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_clear = rt::guard(&raw mut if_clear);
        let mut if_float64 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_float64,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float64 = rt::guard(&raw mut if_float64);
        let mut if_intptr = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_intptr,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_intptr = rt::guard(&raw mut if_intptr);
        let mut if_int32 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_int32, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_int32 = rt::guard(&raw mut if_int32);
        let mut unreachable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut unreachable,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _unreachable = rt::guard(&raw mut unreachable);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        let mut labels: [*mut CodeAssemblerLabel; 4] =
            [&raw mut if_clear, &raw mut if_float64, &raw mut if_intptr, &raw mut if_int32];
        let mut modes: [i32; 4] = [kClear as i32, kInputAsFloat64 as i32, kInputAsIntPtr as i32, kInputAsInt32 as i32];
        CodeAssembler::Switch(
            &raw mut m.base_CodeAssembler,
            mode.to_Node_ptr(),
            &raw mut unreachable,
            &raw mut modes as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            kModesCount as usize,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_clear);
        // Init with 64-bit zeros.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument_Float64T(
                &raw mut m,
                i,
                CodeAssembler::Float64Constant(&raw mut m.base_CodeAssembler, bit_cast_f64_usize(&0)),
            );
        }
        CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_float64);
        // Init with input[i] values as Float64T.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument_Float64T(
                &raw mut m,
                i,
                CodeAssembler::Float64Constant(
                    &raw mut m.base_CodeAssembler,
                    bit_cast_f64_usize((&raw mut inputs as *mut usize).offset(i as isize)),
                ),
            );
        }
        CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_intptr);
        // Init with input[i] values as IntPtrT.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument_IntPtrT(
                &raw mut m,
                i,
                CodeAssembler::IntPtrConstant(
                    &raw mut m.base_CodeAssembler,
                    *(&raw mut inputs as *mut usize).offset(i as isize) as isize,
                ),
            );
        }
        CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_int32);
        // Init with input[i] values as Int32T.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument_Int32T(
                &raw mut m,
                i,
                CodeAssembler::Int32Constant(
                    &raw mut m.base_CodeAssembler,
                    *(&raw mut inputs as *mut usize).offset(i as isize) as i32,
                ),
            );
        }
        CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut m, &raw mut unreachable);
        CodeAssembler::Unreachable(&raw mut m.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut m, &raw mut done);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpNEImpl_usize_usize(
            IsolateData::GetRawArgument_usize(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) != inputs[i]");
    }
    // Check clearing with zeros works.
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kClear as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_usize_i32(IsolateData::GetRawArgument_usize(Isolate::isolate_data(isolate), i), 0);
        rt::check!(_cmp, V8_Fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == 0");
    }
    // Clear and set values as Float64.
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kClear as f64),
    )
    .ToHandleChecked();
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kInputAsFloat64 as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_usize_usize(
            IsolateData::GetRawArgument_usize(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == inputs[i]");
        let _cmp = CmpEQImpl_f64_f64(
            IsolateData::GetRawArgument_f64(Isolate::isolate_data(isolate), i),
            bit_cast_f64_usize((&raw mut inputs as *mut usize).offset(i as isize)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"isolate->isolate_data()->GetRawArgument<double>(i) == base::bit_cast<double>(inputs[i])"
        );
    }
    // Clear and set values as IntPtrT.
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kClear as f64),
    )
    .ToHandleChecked();
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kInputAsIntPtr as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_isize_isize(
            IsolateData::GetRawArgument_isize(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize) as isize,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"isolate->isolate_data()->GetRawArgument<intptr_t>(i) == static_cast<intptr_t>(inputs[i])"
        );
    }
    // Clear and set values as Int32T.
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kClear as f64),
    )
    .ToHandleChecked();
    FunctionTester::Call_Handle_Number(
        &raw mut ft,
        FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, kInputAsInt32 as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_i32_i32(
            IsolateData::GetRawArgument_i32(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize) as i32,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"isolate->isolate_data()->GetRawArgument<int32_t>(i) == static_cast<int32_t>(inputs[i])"
        );
    }
}

pub static register_test_StoreRawArgument: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StoreRawArgument() {
    CcTest::ctor(
        register_test_StoreRawArgument.p(),
        Some(TestStoreRawArgument),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"StoreRawArgument".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_StoreRawArgument.p());
}

pub type TestStoreRawArgument_Mode = u32;
pub const kClear: TestStoreRawArgument_Mode = 0;
pub const kInputAsFloat64: TestStoreRawArgument_Mode = 1;
pub const kInputAsIntPtr: TestStoreRawArgument_Mode = 2;
pub const kInputAsInt32: TestStoreRawArgument_Mode = 3;
pub const kModesCount: TestStoreRawArgument_Mode = 4;

pub unsafe fn TestNumberToString() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let input = CodeAssembler::Parameter_Number(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0eb4d.p() }),
        );
        let mut bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut bailout, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _bailout = rt::guard(&raw mut bailout);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_String_(CodeStubAssembler::NumberToString_CodeAssemblerLabel_ptr(
                &raw mut m,
                input,
                &raw mut bailout,
            )),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut bailout);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    // clang-format off
    let mut inputs: [f64; 40] = [
        1.0,
        2.0,
        42.0,
        153.0,
        -1.0,
        -1e02,
        0.0,
        51095154.0,
        -1.24195e06,
        nan(c"-1".as_ptr()),
        nan(c"1".as_ptr()),
        nan(c"2".as_ptr()),
        -f64::INFINITY,
        f64::INFINITY,
        -0.0,
        -0.001,
        -0.5,
        -0.999,
        -1.0,
        0.0,
        0.001,
        0.5,
        0.999,
        1.0,
        -2147483647.9,
        -2147483648.0,
        -2147483648.5,
        -2147483648.9,
        2147483646.9,
        2147483647.0,
        2147483647.5,
        2147483647.9,
        -4294967295.9,
        -4294967296.0,
        -4294967296.5,
        -4294967297.0,
        4294967295.9,
        4294967296.0,
        4294967296.5,
        4294967297.0,
    ];
    let test_count = size_of::<[i8; 40]>() as i32;
    for i in 0..test_count {
        let smi_cache_length_before_addition =
            SmiStringCache::capacity(Factory::smi_string_cache(factory).op_arrow().op_arrow());
        let double_cache_length_before_addition =
            DoubleStringCache::capacity(Factory::double_string_cache(factory).op_arrow().op_arrow());
        let input = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            *(&raw mut inputs as *mut f64).offset(i as isize),
        ));
        let mut expected = DirectHandle_String_::new_String_(FactoryBase_Factory::NumberToString(
            factory as *mut FactoryBase_Factory,
            DirectHandle_Object::new_Object(input),
            number_cache_mode::kBoth,
        ));
        let mut result =
            DirectHandle_Object::new_Object(FunctionTester::Call_Handle_Object(&raw mut ft, input).ToHandleChecked());
        if IsUndefined(result.op_deref()) {
            // Query may fail if cache was resized, in which case the entry is not
            // added to the cache.
            if IsSmi_Tagged_Object(input.op_deref()) {
                let _cmp = CmpLEImpl_u32_u32(smi_cache_length_before_addition, SmiStringCache::kMaxCapacity);
                rt::check!(_cmp, V8_Fatal, c"smi_cache_length_before_addition <= SmiStringCache::kMaxCapacity");
                let _cmp = CmpLTImpl_u32_u32(
                    SmiStringCache::kInitialSize,
                    SmiStringCache::capacity(Factory::smi_string_cache(factory).op_arrow().op_arrow()),
                );
                rt::check!(_cmp, V8_Fatal, c"SmiStringCache::kInitialSize < factory->smi_string_cache()->capacity()");
            } else {
                let _cmp = CmpLEImpl_u32_i32(double_cache_length_before_addition, DoubleStringCache::kInitialSize);
                rt::check!(_cmp, V8_Fatal, c"double_cache_length_before_addition <= DoubleStringCache::kInitialSize");
                let _cmp = CmpLTImpl_i32_u32(
                    DoubleStringCache::kInitialSize,
                    DoubleStringCache::capacity(Factory::double_string_cache(factory).op_arrow().op_arrow()),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"DoubleStringCache::kInitialSize < factory->double_string_cache()->capacity()"
                );
            }
            expected = DirectHandle_String_::new_String_(FactoryBase_Factory::NumberToString(
                factory as *mut FactoryBase_Factory,
                DirectHandle_Object::new_Object(input),
                number_cache_mode::kBoth,
            ));
            result = DirectHandle_Object::new_Object(
                FunctionTester::Call_Handle_Object(&raw mut ft, input).ToHandleChecked(),
            );
        }
        rt::check!(!IsUndefined(result.op_deref()), V8_Fatal, c"!IsUndefined(*result)");
        let _cmp = CmpEQImpl_55b2(expected.op_deref(), result.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*expected == *result");
    }
}

pub static register_test_NumberToString: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NumberToString() {
    CcTest::ctor(
        register_test_NumberToString.p(),
        Some(TestNumberToString),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberToString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NumberToString.p());
}

pub unsafe fn CheckToUint32Result(expected: u32, result: DirectHandle_Object) {
    let result_int64 = NumberToInt64(result.op_deref());
    let result_uint32 = NumberToUint32(result.op_deref());
    let _cmp = CmpEQImpl_isize_isize(result_uint32 as isize, result_int64);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(result_uint32) == result_int64");
    let _cmp = CmpEQImpl_u32_u32(expected, result_uint32);
    rt::check!(_cmp, V8_Fatal, c"expected == result_uint32");
    // Ensure that the result is normalized to a Smi, i.e. a HeapNumber is only
    // returned if the result is not within Smi range.
    let expected_fits_into_intptr: bool = expected as isize <= isize::MAX;
    if expected_fits_into_intptr && Smi::IsValid_isize(expected as isize) {
        rt::check!(IsSmi_Tagged_Object(result.op_deref()), V8_Fatal, c"IsSmi(*result)");
    } else {
        rt::check!(IsHeapNumber(result.op_deref()), V8_Fatal, c"IsHeapNumber(*result)");
    }
}

pub unsafe fn TestToUint32() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler);
    let input = CodeAssembler::Parameter_Object(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2dded.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Number(CodeStubAssembler::ToUint32(&raw mut m, context, input)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    // clang-format off
    let mut inputs: [f64; 31] = [
        nan(c"-1".as_ptr()),
        nan(c"1".as_ptr()),
        nan(c"2".as_ptr()),
        -f64::INFINITY,
        f64::INFINITY,
        -0.0,
        -0.001,
        -0.5,
        -0.999,
        -1.0,
        0.0,
        0.001,
        0.5,
        0.999,
        1.0,
        -2147483647.9,
        -2147483648.0,
        -2147483648.5,
        -2147483648.9,
        2147483646.9,
        2147483647.0,
        2147483647.5,
        2147483647.9,
        -4294967295.9,
        -4294967296.0,
        -4294967296.5,
        -4294967297.0,
        4294967295.9,
        4294967296.0,
        4294967296.5,
        4294967297.0,
    ];
    let mut expectations: [u32; 31] = [
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        u32::MAX,
        0,
        0,
        0,
        0,
        1,
        2147483649,
        2147483648,
        2147483648,
        2147483648,
        2147483646,
        2147483647,
        2147483647,
        2147483647,
        1,
        0,
        0,
        u32::MAX,
        u32::MAX,
        0,
        0,
        1,
    ];
    let test_count = size_of::<[i8; 31]>() as i32;
    for i in 0..test_count {
        let input_obj = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            *(&raw mut inputs as *mut f64).offset(i as isize),
        ));
        let mut input_num = Handle_HeapNumber::new();
        // Check with Smi input.
        if IsSmi_Tagged_Object(input_obj.op_deref()) {
            let input_smi = Cast_Smi_Object_Handle(input_obj, SourceLocation::CurrentIfDebug());
            let result = DirectHandle_Object::new_Object(
                FunctionTester::Call_Handle_Smi(&raw mut ft, input_smi).ToHandleChecked(),
            );
            CheckToUint32Result(*(&raw mut expectations as *mut u32).offset(i as isize), result);
            input_num = FactoryBase_Factory::NewHeapNumber_0(
                factory as *mut FactoryBase_Factory,
                *(&raw mut inputs as *mut f64).offset(i as isize),
            );
        } else {
            input_num = Cast_HeapNumber_Object_Handle(input_obj, SourceLocation::CurrentIfDebug());
        }
        // Check with HeapNumber input.
        rt::check!(IsHeapNumber_Tagged_HeapObject(input_num.op_deref().base), V8_Fatal, c"IsHeapNumber(*input_num)");
        let result = DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_HeapNumber(&raw mut ft, input_num).ToHandleChecked(),
        );
        CheckToUint32Result(*(&raw mut expectations as *mut u32).offset(i as isize), result);
    }
    // A couple of final cases for ToNumber conversions.
    CheckToUint32Result(
        0,
        DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_Undefined(
                &raw mut ft,
                FactoryBase_Factory::undefined_value(factory as *mut FactoryBase_Factory),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        0,
        DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_Null(
                &raw mut ft,
                FactoryBase_Factory::null_value(factory as *mut FactoryBase_Factory),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        0,
        DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_False(
                &raw mut ft,
                FactoryBase_Factory::false_value(factory as *mut FactoryBase_Factory),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        1,
        DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_True(
                &raw mut ft,
                FactoryBase_Factory::true_value(factory as *mut FactoryBase_Factory),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        42,
        DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_String_(
                &raw mut ft,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    factory as *mut FactoryBase_Factory,
                    c"0x2A".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .ToHandleChecked(),
        ),
    );
    FunctionTester::CheckThrows(
        &raw mut ft,
        Handle_Object::new_Symbol(FactoryBase_Factory::match_symbol(factory as *mut FactoryBase_Factory)),
    );
}

pub static register_test_ToUint32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ToUint32() {
    CcTest::ctor(
        register_test_ToUint32.p(),
        Some(TestToUint32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ToUint32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ToUint32.p());
}

pub unsafe fn IsValidPositiveSmiCase(isolate: *mut Isolate, value: isize) {
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
            &raw mut m,
            CodeStubAssembler::IsValidPositiveSmi(
                &raw mut m,
                CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, value),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let maybe_handle = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call(&raw mut ft));
    let expected: bool = PlatformSmiTagging::IsValidSmi(value) && value >= 0;
    if expected {
        rt::check!(
            IsTrue(maybe_handle.ToHandleChecked().op_deref()),
            V8_Fatal,
            c"IsTrue(*maybe_handle.ToHandleChecked())"
        );
    } else {
        rt::check!(
            IsFalse(maybe_handle.ToHandleChecked().op_deref()),
            V8_Fatal,
            c"IsFalse(*maybe_handle.ToHandleChecked())"
        );
    }
}

pub unsafe fn TestIsValidPositiveSmi() {
    let isolate = CcTest::InitIsolateOnce();
    IsValidPositiveSmiCase(isolate, -1);
    IsValidPositiveSmiCase(isolate, 0);
    IsValidPositiveSmiCase(isolate, 1);
    IsValidPositiveSmiCase(isolate, 0x3FFFFFFF);
    IsValidPositiveSmiCase(isolate, 0xC0000000);
    IsValidPositiveSmiCase(isolate, 0x40000000);
    IsValidPositiveSmiCase(isolate, 0xBFFFFFFF);
    IsValidPositiveSmiCase(isolate, i32::MAX as isize);
    IsValidPositiveSmiCase(isolate, i32::MIN as isize);
    IsValidPositiveSmiCase(isolate, i32::MAX as isize + 1);
    IsValidPositiveSmiCase(isolate, i32::MIN as isize - 1);
}

pub static register_test_IsValidPositiveSmi: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsValidPositiveSmi() {
    CcTest::ctor(
        register_test_IsValidPositiveSmi.p(),
        Some(TestIsValidPositiveSmi),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsValidPositiveSmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsValidPositiveSmi.p());
}

pub unsafe fn TestConvertAndClampRelativeIndex() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let index = CodeAssembler::Parameter_Number(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1ead.p() }),
    );
    let length_number = CodeAssembler::Parameter_Number(
        &raw mut m.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53ad7.p() }),
    );
    let expected_relative_index = CodeAssembler::Parameter_Number(
        &raw mut m.base_CodeAssembler,
        3,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e3664.p() }),
    );
    let length = TorqueGeneratedExportedMacrosAssembler::ChangeUintPtrNumberToUintPtr(
        &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
        length_number,
    );
    let expected = TorqueGeneratedExportedMacrosAssembler::ChangeUintPtrNumberToUintPtr(
        &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
        expected_relative_index,
    );
    let result = TorqueGeneratedExportedMacrosAssembler::ConvertAndClampRelativeIndex(
        &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
        index,
        length,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
            &raw mut m,
            CodeAssembler::WordEqual(
                &raw mut m.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(result),
                TNode_WordT::new_UintPtrT(expected),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let kMaxSmi = kSmiMaxValue as f64;
    let kMaxInt32 = i32::MAX as f64;
    let kMaxUInt32 = u32::MAX as f64;
    let kMaxUIntPtr = usize::MAX as f64;
    let mut test_cases: [TestConvertAndClampRelativeIndex_Struct; 41] = [
        TestConvertAndClampRelativeIndex_Struct { index: 0.0, length: 0.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: 0.0, length: 42.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: 5.0, length: 42.0, expected_result: 5.0 },
        TestConvertAndClampRelativeIndex_Struct { index: 1e02, length: 42.0, expected_result: 42.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -1e01, length: 153.0, expected_result: (153i32 - 10) as f64 },
        TestConvertAndClampRelativeIndex_Struct { index: -2e02, length: 153.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: 0.0, length: kMaxSmi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -153.0, length: kMaxSmi, expected_result: kMaxSmi - 153.0 },
        TestConvertAndClampRelativeIndex_Struct { index: kMaxSmi + 153.0, length: kMaxSmi, expected_result: kMaxSmi },
        TestConvertAndClampRelativeIndex_Struct { index: kMaxSmi * 33.0, length: kMaxSmi, expected_result: kMaxSmi },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxSmi, length: kMaxSmi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxSmi - 1.0, length: kMaxSmi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxSmi - 153.0, length: kMaxSmi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxSmi * 33.0, length: kMaxSmi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -f64::INFINITY, length: 153.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: f64::INFINITY, length: 424242.0, expected_result: 424242.0 },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSmi + 2.0,
            length: kMaxSmi + 1.0,
            expected_result: kMaxSmi + 1.0,
        },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxSmi + 2.0, length: kMaxSmi + 1.0, expected_result: 3.0 },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxInt32 + 1.0,
            length: kMaxInt32,
            expected_result: kMaxInt32,
        },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxInt32 + 1.0, length: kMaxInt32, expected_result: 1.0 },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxUInt32 + 1.0,
            length: kMaxUInt32,
            expected_result: kMaxUInt32,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: -42.0,
            length: kMaxUInt32,
            expected_result: kMaxUInt32 - 42.0,
        },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxUInt32 - 1.0, length: kMaxUInt32, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxUInt32, length: kMaxUInt32, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxUInt32 + 1.0, length: kMaxUInt32, expected_result: 1.0 },
        TestConvertAndClampRelativeIndex_Struct { index: -kMaxUInt32 + 5.0, length: kMaxUInt32, expected_result: 5.0 },
        TestConvertAndClampRelativeIndex_Struct {
            index: -kMaxUInt32 + 5.0,
            length: kMaxUInt32 + 1.0,
            expected_result: 6.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: -kMaxSmi * 33.0,
            length: kMaxSmi * 153.0,
            expected_result: kMaxSmi * (153i32 - 33) as f64,
        },
        TestConvertAndClampRelativeIndex_Struct { index: 0.0, length: kMaxSafeInteger, expected_result: 0.0 },
        TestConvertAndClampRelativeIndex_Struct { index: kMaxSmi, length: kMaxSafeInteger, expected_result: kMaxSmi },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSmi * 153.0,
            length: kMaxSafeInteger,
            expected_result: kMaxSmi * 153.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: -1e01,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger - 1e01,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: -kMaxSafeInteger,
            length: kMaxSafeInteger,
            expected_result: 0.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: -kMaxSafeInteger + 1.0,
            length: kMaxSafeInteger,
            expected_result: 1.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: -kMaxSafeInteger + 42.0,
            length: kMaxSafeInteger,
            expected_result: 42.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSafeInteger - 153.0,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger - 153.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSafeInteger - 1.0,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger - 1.0,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSafeInteger,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSafeInteger + 1.0,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSafeInteger + 42.0,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger,
        },
        TestConvertAndClampRelativeIndex_Struct {
            index: kMaxSafeInteger * 11.0,
            length: kMaxSafeInteger,
            expected_result: kMaxSafeInteger,
        },
    ];
    let factory = Isolate::factory(isolate);
    let mut i: usize = 0;
    while i < size_of::<[i8; 41]>() {
        'next: {
            if (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).length > kMaxUIntPtr {
                // Test cases where length does not fit into uintptr are not valid, so
                // skip them instead of ifdef'ing the test cases above.
                break 'next;
            }
            let index = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).index,
            ));
            let length = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).length,
            ));
            let expected = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).expected_result,
            ));
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, index, length, expected);
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_ConvertAndClampRelativeIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ConvertAndClampRelativeIndex() {
    CcTest::ctor(
        register_test_ConvertAndClampRelativeIndex.p(),
        Some(TestConvertAndClampRelativeIndex),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ConvertAndClampRelativeIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ConvertAndClampRelativeIndex.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestConvertAndClampRelativeIndex_Struct {
    pub index: f64,
    pub length: f64,
    pub expected_result: f64,
}

pub unsafe fn TestFixedArrayAccessSmiIndex() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let array = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        4,
        Smi::FromInt(733),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        CodeStubAssembler::LoadFixedArrayElement_Smi(
            &raw mut m,
            CodeAssembler::HeapConstantNoHole_FixedArray(&raw mut m.base_CodeAssembler, array),
            CodeStubAssembler::SmiTag(&raw mut m, CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 4)),
            0,
            check_bounds::kAlways,
        ),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call(&raw mut ft));
    let _cmp = CmpEQImpl_i32_i32(
        733,
        Cast_Smi_Object_Tagged(result.ToHandleChecked().op_deref(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"733 == Cast<Smi>(*result.ToHandleChecked()).value()");
}

pub static register_test_FixedArrayAccessSmiIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FixedArrayAccessSmiIndex() {
    CcTest::ctor(
        register_test_FixedArrayAccessSmiIndex.p(),
        Some(TestFixedArrayAccessSmiIndex),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"FixedArrayAccessSmiIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_FixedArrayAccessSmiIndex.p());
}

pub unsafe fn TestLoadHeapNumberValue() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let number = FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 1234.0);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
            &raw mut m,
            CodeAssembler::Signed_TNode_Word32T(
                &raw mut m.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeAssembler::ChangeFloat64ToUint32(
                    &raw mut m.base_CodeAssembler,
                    CodeStubAssembler::LoadHeapNumberValue(
                        &raw mut m,
                        TNode_HeapObject::new_HeapNumber(CodeAssembler::HeapConstantNoHole_HeapNumber(
                            &raw mut m.base_CodeAssembler,
                            number,
                        )),
                    ),
                )),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call(&raw mut ft));
    let _cmp = CmpEQImpl_i32_i32(
        1234,
        Cast_Smi_Object_Tagged(result.ToHandleChecked().op_deref(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"1234 == Cast<Smi>(*result.ToHandleChecked()).value()");
}

pub static register_test_LoadHeapNumberValue: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LoadHeapNumberValue() {
    CcTest::ctor(
        register_test_LoadHeapNumberValue.p(),
        Some(TestLoadHeapNumberValue),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"LoadHeapNumberValue".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_LoadHeapNumberValue.p());
}

pub unsafe fn TestLoadInstanceType() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let undefined = Handle_HeapObject::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
            &raw mut m,
            TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadInstanceType(
                &raw mut m,
                CodeAssembler::HeapConstantNoHole_HeapObject(&raw mut m.base_CodeAssembler, undefined),
            )),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call(&raw mut ft));
    let _cmp = CmpEQImpl_InstanceType_i32(
        ODDBALL_TYPE,
        Cast_Smi_Object_Tagged(result.ToHandleChecked().op_deref(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"InstanceType::ODDBALL_TYPE == Cast<Smi>(*result.ToHandleChecked()).value()");
}

pub static register_test_LoadInstanceType: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LoadInstanceType() {
    CcTest::ctor(
        register_test_LoadInstanceType.p(),
        Some(TestLoadInstanceType),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"LoadInstanceType".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_LoadInstanceType.p());
}

pub unsafe fn TestDecodeWordFromWord32() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
            &raw mut m,
            CodeAssembler::Signed(
                &raw mut m.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_3_3(
                    &raw mut m,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0x2F)),
                )),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call(&raw mut ft));
    let _cmp = CmpEQImpl_i32_i32(
        5,
        Cast_Smi_Object_Tagged(result.ToHandleChecked().op_deref(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"5 == Cast<Smi>(*result.ToHandleChecked()).value()");
}

pub static register_test_DecodeWordFromWord32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DecodeWordFromWord32() {
    CcTest::ctor(
        register_test_DecodeWordFromWord32.p(),
        Some(TestDecodeWordFromWord32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DecodeWordFromWord32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DecodeWordFromWord32.p());
}

pub unsafe fn TestJSFunction() {
    let kNumParams: i32 = 2;
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
            &raw mut m,
            CodeAssembler::Int32Add(
                &raw mut m.base_CodeAssembler,
                CodeStubAssembler::SmiToInt32(
                    &raw mut m,
                    CodeAssembler::Parameter_Smi(
                        &raw mut m.base_CodeAssembler,
                        1,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_4965a.p(),
                        }),
                    ),
                ),
                CodeStubAssembler::SmiToInt32(
                    &raw mut m,
                    CodeAssembler::Parameter_Smi(
                        &raw mut m.base_CodeAssembler,
                        2,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_42f2a.p(),
                        }),
                    ),
                ),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call_Handle_Smi_Handle_Smi(
        &raw mut ft,
        handle_Smi(Smi::FromInt(23), isolate),
        handle_Smi(Smi::FromInt(34), isolate),
    ));
    let _cmp = CmpEQImpl_i32_i32(
        57,
        Cast_Smi_Object_Tagged(result.ToHandleChecked().op_deref(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"57 == Cast<Smi>(*result.ToHandleChecked()).value()");
}

pub static register_test_JSFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JSFunction() {
    CcTest::ctor(
        register_test_JSFunction.p(),
        Some(TestJSFunction),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"JSFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_JSFunction.p());
}

pub unsafe fn TestComputeIntegerHash() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
            &raw mut m,
            CodeAssembler::UncheckedCast_Int32T_Word32T(
                &raw mut m.base_CodeAssembler,
                CodeStubAssembler::ComputeSeededHash(
                    &raw mut m,
                    CodeStubAssembler::SmiUntag(
                        &raw mut m,
                        CodeAssembler::Parameter_Smi(
                            &raw mut m.base_CodeAssembler,
                            1,
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_665db.p(),
                            }),
                        ),
                    ),
                ),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut rand_gen = rt::room!(RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(&raw mut rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..1024i32 {
        let k = RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, Smi::kMaxValue);
        let key = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(k), isolate);
        let result =
            DirectHandle_Object::new_Object(FunctionTester::Call_Handle_Smi(&raw mut ft, key).ToHandleChecked());
        let hash = ComputeSeededHash(k as u32, HashSeed::new_Isolate_ptr(isolate).seed());
        let expected = Smi::FromInt(hash as i32);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            expected,
            Cast_Smi_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == Cast<Smi>(*result)");
    }
}

pub static register_test_ComputeIntegerHash: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ComputeIntegerHash() {
    CcTest::ctor(
        register_test_ComputeIntegerHash.p(),
        Some(TestComputeIntegerHash),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ComputeIntegerHash".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ComputeIntegerHash.p());
}

pub unsafe fn TestToString() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_String_(TorqueGeneratedExportedMacrosAssembler::ToStringImpl(
            &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler),
            CodeAssembler::Parameter_JSAny(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b6baf.p() }),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let test_cases = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let smi_test = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        smi_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Smi::FromInt(42),
    );
    let mut str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"42".as_ptr(), __size_: 2 },
    ));
    TaggedArrayBase_FixedArray_Object::set(
        smi_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        test_cases.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(smi_test.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    let number_test = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let num = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        3.14,
    ));
    TaggedArrayBase_FixedArray_Object::set(
        number_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(num.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"3.14".as_ptr(), __size_: 4 },
    ));
    TaggedArrayBase_FixedArray_Object::set(
        number_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        test_cases.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(number_test.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    let string_test = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"test".as_ptr(), __size_: 4 },
    ));
    TaggedArrayBase_FixedArray_Object::set(
        string_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        string_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        test_cases.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        2,
        Tagged_Object::new_TaggedImpl_1_usize(string_test.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    let oddball_test = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    TaggedArrayBase_FixedArray_Object::set(
        oddball_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"undefined".as_ptr(), __size_: 9 },
    ));
    TaggedArrayBase_FixedArray_Object::set(
        oddball_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        test_cases.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        3,
        Tagged_Object::new_TaggedImpl_1_usize(oddball_test.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    let tostring_test = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let js_array_storage = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        js_array_storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Smi::FromInt(1),
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        js_array_storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(2),
    );
    let js_array = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
        Isolate::factory(isolate),
        2,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    JSArray::SetContent(
        isolate,
        js_array,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(js_array_storage),
    );
    TaggedArrayBase_FixedArray_Object::set(
        tostring_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(js_array.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"1,2".as_ptr(), __size_: 3 },
    ));
    TaggedArrayBase_FixedArray_Object::set(
        tostring_test.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        test_cases.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        4,
        Tagged_Object::new_TaggedImpl_1_usize(tostring_test.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    for i in 0..5i32 {
        let test = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Cast_FixedArray_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    test_cases.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let obj = Handle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                test.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            isolate,
        );
        let expected = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    test.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    1,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let result =
            DirectHandle_Object::new_Object(FunctionTester::Call_Handle_Object(&raw mut ft, obj).ToHandleChecked());
        rt::check!(IsString(result.op_deref()), V8_Fatal, c"IsString(*result)");
        rt::check!(
            String_::Equals_Isolate_ptr(
                isolate,
                Cast_String__Object_DirectHandle(result, SourceLocation::CurrentIfDebug()),
                expected
            ),
            V8_Fatal,
            c"String::Equals(isolate, Cast<String>(result), expected)"
        );
    }
}

pub static register_test_ToString: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ToString() {
    CcTest::ctor(
        register_test_ToString.p(),
        Some(TestToString),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ToString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ToString.p());
}

pub unsafe fn TestTryToName() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let key = CodeAssembler::Parameter_Object(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3f54b.p() }),
        );
        let expected_result = CodeAssembler::UncheckedParameter_MaybeObject(&raw mut m.base_CodeAssembler, 2);
        let expected_arg = CodeAssembler::Parameter_Object(
            &raw mut m.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53d6c.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_keyisindex = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_keyisindex,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyisindex = rt::guard(&raw mut if_keyisindex);
        let mut if_keyisunique = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_keyisunique,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyisunique = rt::guard(&raw mut if_keyisunique);
        let mut if_bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bailout,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bailout = rt::guard(&raw mut if_bailout);
        {
            let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut m as *mut CodeAssembler);
            let _var_index = rt::guard(&raw mut var_index);
            let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
            TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut m as *mut CodeAssembler);
            let _var_unique = rt::guard(&raw mut var_unique);
            let mut var_expected = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_expected, &raw mut m as *mut CodeAssembler);
            let _var_expected = rt::guard(&raw mut var_expected);
            CodeStubAssembler::TryToName(
                &raw mut m,
                key,
                &raw mut if_keyisindex,
                &raw mut var_index,
                &raw mut if_keyisunique,
                &raw mut var_unique,
                &raw mut if_bailout,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            );
            CodeStubAssembler::Bind(&raw mut m, &raw mut if_keyisindex);
            CodeAssembler::GotoIfNot(
                &raw mut m.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut m,
                    TNode_0ae0::new_MaybeObject(expected_result),
                    TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                        &raw mut m.base_CodeAssembler,
                        Smi::FromInt(kKeyIsIndex as i32),
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80bd9.p() }),
                )),
                &raw mut failed,
                goto_hint::kNone,
            );
            let mut if_expectedissmi = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_expectedissmi,
                &raw mut m as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_expectedissmi = rt::guard(&raw mut if_expectedissmi);
            let mut if_expectedisheapnumber = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_expectedisheapnumber,
                &raw mut m as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_expectedisheapnumber = rt::guard(&raw mut if_expectedisheapnumber);
            let mut check_result = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_result,
                &raw mut m as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_result = rt::guard(&raw mut check_result);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut m.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut m,
                    TNode_MaybeObject::new_Object(expected_arg),
                )),
                &raw mut if_expectedissmi,
                &raw mut if_expectedisheapnumber,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut m, &raw mut if_expectedissmi);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_expected,
                CodeStubAssembler::SmiUntag(
                    &raw mut m,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                        &raw mut m.base_CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut check_result);
            CodeStubAssembler::Bind(&raw mut m, &raw mut if_expectedisheapnumber);
            let value = CodeStubAssembler::LoadHeapNumberValue(
                &raw mut m,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut m.base_CodeAssembler,
                    expected_arg,
                    rt::EMPTY.as_ptr(),
                )),
            );
            // We know this to be safe as all expected values are in intptr
            // range.
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_expected,
                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                    &raw mut m.base_CodeAssembler,
                    CodeAssembler::ChangeFloat64ToUintPtr(&raw mut m.base_CodeAssembler, value),
                ),
            );
            CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut check_result);
            CodeStubAssembler::Bind(&raw mut m, &raw mut check_result);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut m.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut m.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_expected)),
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index)),
                )),
                &raw mut passed,
                &raw mut failed,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut m, &raw mut if_keyisunique);
            CodeAssembler::GotoIfNot(
                &raw mut m.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut m,
                    TNode_0ae0::new_MaybeObject(expected_result),
                    TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                        &raw mut m.base_CodeAssembler,
                        Smi::FromInt(kKeyIsUnique as i32),
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6dba0.p() }),
                )),
                &raw mut failed,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut m.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut m,
                    TNode_0ae0::new_Object(expected_arg),
                    TNode_0ae0::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_unique)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ccba.p() }),
                )),
                &raw mut passed,
                &raw mut failed,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_bailout);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryToName_Result__kBailout as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3aa8d.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let expect_index = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kKeyIsIndex as i32).base),
        isolate,
    );
    let expect_unique = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kKeyIsUnique as i32).base),
        isolate,
    );
    let expect_bailout = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryToName_Result__kBailout as i32).base),
        isolate,
    );
    // TryToName(<zero smi>) => if_keyisindex: smi value.
    let key =
        Handle_Object::new_Tagged_Object_Isolate_ptr(Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base), isolate);
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_index, key);
    // TryToName(<positive smi>) => if_keyisindex: smi value.
    let key = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_index, key);
    // TryToName(<negative smi>) => if_keyisindex: smi value.
    // A subsequent bounds check needs to take care of this case.
    let key = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_index, key);
    // TryToName(<heap number with int value>) => if_keyisindex: number.
    let key = Handle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        153.0,
    ));
    let index = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_index, index);
    // TryToName(<true>) => if_keyisunique: "true".
    let key =
        Handle_Object::new_True(FactoryBase_Factory::true_value(Isolate::factory(isolate) as *mut FactoryBase_Factory));
    let unique = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"true".as_ptr(), __size_: 4 },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_unique, unique);
    // TryToName(<false>) => if_keyisunique: "false".
    let key = Handle_Object::new_False(FactoryBase_Factory::false_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let unique = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"false".as_ptr(), __size_: 5 },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_unique, unique);
    // TryToName(<null>) => if_keyisunique: "null".
    let key =
        Handle_Object::new_Null(FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory));
    let unique = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"null".as_ptr(), __size_: 4 },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_unique, unique);
    // TryToName(<undefined>) => if_keyisunique: "undefined".
    let key = Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let unique = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"undefined".as_ptr(), __size_: 9 },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_unique, unique);
    // TryToName(<symbol>) => if_keyisunique: <symbol>.
    let key = Handle_Object::new_Symbol(Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_unique, key);
    // TryToName(<internalized string>) => if_keyisunique: <internalized string>
    let key = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"test".as_ptr(), __size_: 4 },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_unique, key);
    // TryToName(<internalized number string>) => if_keyisindex: number.
    let key = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"153".as_ptr(), __size_: 3 },
    ));
    let index = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(&raw mut ft, key, expect_index, index);
    // TryToName(<internalized uncacheable number string greater than
    // array index but less than MAX_SAFE_INTEGER>) => 32-bit platforms
    // take the if_keyisunique path, 64-bit platforms bail out because they
    // let the runtime handle the string-to-size_t parsing.
    let key = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"4294967296".as_ptr(), __size_: 10 },
    ));
    FunctionTester::CheckTrue(&raw mut ft, key, expect_bailout);
    // TryToName(<internalized uncacheable number string greater than
    // INT_MAX but less than array index>) => bailout.
    let key = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"4294967294".as_ptr(), __size_: 10 },
    ));
    FunctionTester::CheckTrue(&raw mut ft, key, expect_bailout);
    // TryToName(<internalized uncacheable number string less than
    // INT_MAX>) => bailout
    let key = Handle_Object::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"2147483647".as_ptr(), __size_: 10 },
    ));
    FunctionTester::CheckTrue(&raw mut ft, key, expect_bailout);
    // TryToName(<non-internalized number string>) => if_keyisindex: number.
    let key = FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        c"153".as_ptr(),
        allocation_type::kYoung,
    );
    let mut dummy: u32 = 0;
    rt::check!(
        String_::AsArrayIndex(key.op_arrow().op_arrow(), &raw mut dummy),
        V8_Fatal,
        c"key->AsArrayIndex(&dummy)"
    );
    rt::check!(Name::HasHashCode(key.op_arrow().op_arrow() as *const Name), V8_Fatal, c"key->HasHashCode()");
    rt::check!(!IsInternalizedString_Tagged_HeapObject(key.op_deref().base), V8_Fatal, c"!IsInternalizedString(*key)");
    let index = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_String_(key),
        expect_index,
        index,
    );
    // TryToName(<number string without cached index>) => is_keyisindex: number.
    let key = FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        c"153".as_ptr(),
        allocation_type::kYoung,
    );
    rt::check!(!Name::HasHashCode(key.op_arrow().op_arrow() as *const Name), V8_Fatal, c"!key->HasHashCode()");
    FunctionTester::CheckTrue(&raw mut ft, Handle_Object::new_String_(key), expect_bailout);
    // TryToName(<non-internalized string>) => bailout.
    let key = Handle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        c"test".as_ptr(),
        allocation_type::kYoung,
    ));
    FunctionTester::CheckTrue(&raw mut ft, key, expect_bailout);
    // TryToName(<thin string>) => internalized version.
    let s = FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        c"foo".as_ptr(),
        allocation_type::kYoung,
    );
    let internalized = Factory::InternalizeString_String_(Isolate::factory(isolate), s);
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_String_(s),
        expect_unique,
        Handle_Object::new_String_(internalized),
    );
    // TryToName(<thin two-byte string>) => internalized version.
    let mut array1: [u16; 3] = [2001, 2002, 2003];
    let s: Handle_String_ = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        ArrayVector_u16_3(&raw mut array1).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let internalized = Factory::InternalizeString_String_(Isolate::factory(isolate), s);
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_String_(s),
        expect_unique,
        Handle_Object::new_String_(internalized),
    );
}

pub static register_test_TryToName: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TryToName() {
    CcTest::ctor(
        register_test_TryToName.p(),
        Some(TestTryToName),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryToName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TryToName.p());
}

pub type TestTryToName_Result_ = u32;
pub const kKeyIsIndex: TestTryToName_Result_ = 0;
pub const kKeyIsUnique: TestTryToName_Result_ = 1;
pub const TestTryToName_Result__kBailout: TestTryToName_Result_ = 2;

pub unsafe fn TestEntryToIndex_GlobalDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut entry = CodeStubAssembler::SmiUntag(
        &raw mut m,
        CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2c20a.p() }),
        ),
    );
    let result = CodeStubAssembler::EntryToIndex_GlobalDictionary(&raw mut m, entry);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, result)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    // Test a wide range of entries but staying linear in the first 100 entries.
    let mut entry: u32 = 0;
    while entry < HashTable_GlobalDictionary_a754::kMaxCapacity {
        let result = DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(entry as i32), isolate))
                .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_i32_i32(
            HashTable_GlobalDictionary_a754::EntryToIndex(InternalIndex::new(entry as usize)),
            Smi::ToInt(result.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"Dictionary::EntryToIndex(InternalIndex(entry)) == Smi::ToInt(*result)");
        entry = rt::f64_to_u32(entry as f64 * 1.01 + 1.0);
    }
}

pub unsafe fn TestEntryToIndex_NameDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut entry = CodeStubAssembler::SmiUntag(
        &raw mut m,
        CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e839.p() }),
        ),
    );
    let result = CodeStubAssembler::EntryToIndex_NameDictionary(&raw mut m, entry);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, result)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    // Test a wide range of entries but staying linear in the first 100 entries.
    let mut entry: u32 = 0;
    while entry < HashTable_NameDictionary_bcd9::kMaxCapacity {
        let result = DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(entry as i32), isolate))
                .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_i32_i32(
            HashTable_NameDictionary_bcd9::EntryToIndex(InternalIndex::new(entry as usize)),
            Smi::ToInt(result.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"Dictionary::EntryToIndex(InternalIndex(entry)) == Smi::ToInt(*result)");
        entry = rt::f64_to_u32(entry as f64 * 1.01 + 1.0);
    }
}

pub unsafe fn TestNameDictionaryEntryToIndex() { TestEntryToIndex_NameDictionary(); }

pub static register_test_NameDictionaryEntryToIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NameDictionaryEntryToIndex() {
    CcTest::ctor(
        register_test_NameDictionaryEntryToIndex.p(),
        Some(TestNameDictionaryEntryToIndex),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NameDictionaryEntryToIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NameDictionaryEntryToIndex.p());
}

pub unsafe fn TestGlobalDictionaryEntryToIndex() { TestEntryToIndex_GlobalDictionary(); }

pub static register_test_GlobalDictionaryEntryToIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalDictionaryEntryToIndex() {
    CcTest::ctor(
        register_test_GlobalDictionaryEntryToIndex.p(),
        Some(TestGlobalDictionaryEntryToIndex),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"GlobalDictionaryEntryToIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GlobalDictionaryEntryToIndex.p());
}

pub unsafe fn TestNameDictionaryLookup_GlobalDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let mut dictionary = CodeAssembler::Parameter_GlobalDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a35a.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6082e.p() }),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dde95.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            &raw mut m.base_CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ace26.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut m as *mut CodeAssembler);
        let _var_name_index = rt::guard(&raw mut var_name_index);
        CodeStubAssembler::NameDictionaryLookup_GlobalDictionary(
            &raw mut m,
            dictionary,
            unique_name,
            &raw mut if_found,
            &raw mut var_name_index,
            &raw mut if_not_found,
            CodeStubAssembler::kFindExisting,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::GotoIfNot(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_GlobalDictionary_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5416e.p() }),
            )),
            &raw mut failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut m.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(
                    &raw mut m,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                        &raw mut m.base_CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index)),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_GlobalDictionary_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5f2b.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let expect_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Smi::FromInt(TestNameDictionaryLookup_GlobalDictionary_Result__kFound as i32).base,
        ),
        isolate,
    );
    let expect_not_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Smi::FromInt(TestNameDictionaryLookup_GlobalDictionary_Result__kNotFound as i32).base,
        ),
        isolate,
    );
    let mut dictionary = BaseNameDictionary_GlobalDictionary_1cb1::New_Isolate(
        isolate,
        40,
        allocation_type::kYoung,
        USE_DEFAULT_MINIMUM_CAPACITY,
    );
    let fake_details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let factory = Isolate::factory(isolate);
    let mut keys: [Handle_Name; 9] = [
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"0".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"42".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"-153".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"0.0".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"4.2".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"name".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        let value = DirectHandle_Object::new_PropertyCell(Factory::NewPropertyCell(
            factory,
            DirectHandle_Name::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            fake_details,
            DirectHandle_Object::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            allocation_type::kOld,
        ));
        dictionary = BaseNameDictionary_GlobalDictionary_1cb1::Add_Handle(
            isolate,
            dictionary,
            DirectHandle_Name::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandleChecked();
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        let entry = HashTable_GlobalDictionary_a754::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
        );
        let name_index: i32 = HashTable_GlobalDictionary_a754::EntryToIndex(entry)
            .wrapping_add(HashTable_GlobalDictionary_a754::kEntryKeyIndex);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let expected_name_index = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(name_index).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
            &raw mut ft,
            Handle_Object::new_GlobalDictionary(dictionary),
            Handle_Object::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            expect_found,
            expected_name_index,
        );
        i = i.wrapping_add(1);
    }
    let mut non_existing_keys: [Handle_Name; 9] = [
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"1".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"-42".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"153".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"-1.0".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"1.3".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"a".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"boom".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        let entry = HashTable_GlobalDictionary_a754::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_Name(*(&raw mut non_existing_keys as *mut Handle_Name).add(i)),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_GlobalDictionary(dictionary),
            Handle_Object::new_Name(*(&raw mut non_existing_keys as *mut Handle_Name).add(i)),
            expect_not_found,
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn TestNameDictionaryLookup_NameDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let mut dictionary = CodeAssembler::Parameter_NameDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24ab2.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70c1c.p() }),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afb2a.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            &raw mut m.base_CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e742.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut m as *mut CodeAssembler);
        let _var_name_index = rt::guard(&raw mut var_name_index);
        CodeStubAssembler::NameDictionaryLookup_NameDictionary(
            &raw mut m,
            dictionary,
            unique_name,
            &raw mut if_found,
            &raw mut var_name_index,
            &raw mut if_not_found,
            CodeStubAssembler::kFindExisting,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::GotoIfNot(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_NameDictionary_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94c2b.p() }),
            )),
            &raw mut failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut m.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(
                    &raw mut m,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                        &raw mut m.base_CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index)),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_NameDictionary_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55ddc.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let expect_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Smi::FromInt(TestNameDictionaryLookup_NameDictionary_Result__kFound as i32).base,
        ),
        isolate,
    );
    let expect_not_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Smi::FromInt(TestNameDictionaryLookup_NameDictionary_Result__kNotFound as i32).base,
        ),
        isolate,
    );
    let mut dictionary =
        NameDictionary::New_Isolate(isolate, 40, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
    let fake_details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let factory = Isolate::factory(isolate);
    let mut keys: [Handle_Name; 9] = [
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"0".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"42".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"-153".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"0.0".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"4.2".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"name".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        let value = DirectHandle_Object::new_PropertyCell(Factory::NewPropertyCell(
            factory,
            DirectHandle_Name::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            fake_details,
            DirectHandle_Object::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            allocation_type::kOld,
        ));
        dictionary = BaseNameDictionary_NameDictionary_b017::Add_Handle(
            isolate,
            dictionary,
            DirectHandle_Name::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandleChecked();
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
        );
        let name_index: i32 = HashTable_NameDictionary_bcd9::EntryToIndex(entry)
            .wrapping_add(HashTable_NameDictionary_bcd9::kEntryKeyIndex);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let expected_name_index = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(name_index).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
            &raw mut ft,
            Handle_Object::new_NameDictionary(dictionary),
            Handle_Object::new_Name(*(&raw mut keys as *mut Handle_Name).add(i)),
            expect_found,
            expected_name_index,
        );
        i = i.wrapping_add(1);
    }
    let mut non_existing_keys: [Handle_Name; 9] = [
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"1".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"-42".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"153".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"-1.0".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"1.3".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"a".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"boom".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_Name(*(&raw mut non_existing_keys as *mut Handle_Name).add(i)),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_NameDictionary(dictionary),
            Handle_Object::new_Name(*(&raw mut non_existing_keys as *mut Handle_Name).add(i)),
            expect_not_found,
        );
        i = i.wrapping_add(1);
    }
}

pub type TestNameDictionaryLookup_NameDictionary_Result_ = u32;
pub const TestNameDictionaryLookup_NameDictionary_Result__kFound: TestNameDictionaryLookup_NameDictionary_Result_ = 0;
pub const TestNameDictionaryLookup_NameDictionary_Result__kNotFound: TestNameDictionaryLookup_NameDictionary_Result_ =
    1;

pub type TestNameDictionaryLookup_GlobalDictionary_Result_ = u32;
pub const TestNameDictionaryLookup_GlobalDictionary_Result__kFound: TestNameDictionaryLookup_GlobalDictionary_Result_ =
    0;
pub const TestNameDictionaryLookup_GlobalDictionary_Result__kNotFound:
    TestNameDictionaryLookup_GlobalDictionary_Result_ = 1;

pub unsafe fn TestNameDictionaryLookup() { TestNameDictionaryLookup_NameDictionary(); }

pub static register_test_NameDictionaryLookup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NameDictionaryLookup() {
    CcTest::ctor(
        register_test_NameDictionaryLookup.p(),
        Some(TestNameDictionaryLookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NameDictionaryLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NameDictionaryLookup.p());
}

pub unsafe fn TestGlobalDictionaryLookup() { TestNameDictionaryLookup_GlobalDictionary(); }

pub static register_test_GlobalDictionaryLookup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalDictionaryLookup() {
    CcTest::ctor(
        register_test_GlobalDictionaryLookup.p(),
        Some(TestGlobalDictionaryLookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"GlobalDictionaryLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GlobalDictionaryLookup.p());
}

pub unsafe fn TestNumberDictionaryLookup() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let mut dictionary = CodeAssembler::Parameter_NumberDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a80d0.p() }),
        );
        let key = CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d3d0.p() }),
            ),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_227a3.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            &raw mut m.base_CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1bee6.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut var_entry = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_entry, &raw mut m as *mut CodeAssembler);
        let _var_entry = rt::guard(&raw mut var_entry);
        CodeStubAssembler::NumberDictionaryLookup(
            &raw mut m,
            dictionary,
            key,
            &raw mut if_found,
            &raw mut var_entry,
            &raw mut if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::GotoIfNot(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestNumberDictionaryLookup_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf77c.p() }),
            )),
            &raw mut failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut m.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(
                    &raw mut m,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                        &raw mut m.base_CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_entry)),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestNumberDictionaryLookup_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55deb.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let expect_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNumberDictionaryLookup_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNumberDictionaryLookup_Result__kNotFound as i32).base),
        isolate,
    );
    let kKeysCount: i32 = 1000;
    let mut dictionary = HashTable_NumberDictionary_b611::New_Isolate(
        isolate,
        kKeysCount as u32,
        allocation_type::kYoung,
        USE_DEFAULT_MINIMUM_CAPACITY,
    );
    rt::large!(keys, [u32; 1000]);
    let fake_value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
        isolate,
    );
    let fake_details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let mut rand_gen = rt::room!(RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(&raw mut rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    for i in 0..kKeysCount {
        let random_key = RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, Smi::kMaxValue);
        *(keys as *mut u32).offset(i as isize) = random_key as u32;
        if HashTable_NumberDictionary_b611::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
            isolate,
            *(keys as *mut u32).offset(i as isize),
        )
        .is_found()
        {
            continue;
        }
        dictionary = Dictionary_NumberDictionary_34b2::Add_Isolate_Handle(
            isolate,
            dictionary,
            *(keys as *mut u32).offset(i as isize),
            fake_value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        );
    }
    // Now try querying existing keys.
    for i in 0..kKeysCount {
        let entry = HashTable_NumberDictionary_b611::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
            isolate,
            *(keys as *mut u32).offset(i as isize),
        );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let key = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(*(keys as *mut u32).offset(i as isize) as i32).base),
            isolate,
        );
        let expected_entry = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(entry.as_int()).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
            &raw mut ft,
            Handle_Object::new_NumberDictionary(dictionary),
            key,
            expect_found,
            expected_entry,
        );
    }
    // Now try querying random keys which do not exist in the dictionary.
    let mut i: i32 = 0;
    while i < kKeysCount {
        let random_key = RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, Smi::kMaxValue);
        let entry = HashTable_NumberDictionary_b611::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
            isolate,
            random_key as u32,
        );
        if entry.is_found() {
            continue;
        }
        i = i.wrapping_add(1);
        let key = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(random_key).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_NumberDictionary(dictionary),
            key,
            expect_not_found,
        );
    }
}

pub static register_test_NumberDictionaryLookup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NumberDictionaryLookup() {
    CcTest::ctor(
        register_test_NumberDictionaryLookup.p(),
        Some(TestNumberDictionaryLookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberDictionaryLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NumberDictionaryLookup.p());
}

pub type TestNumberDictionaryLookup_Result_ = u32;
pub const TestNumberDictionaryLookup_Result__kFound: TestNumberDictionaryLookup_Result_ = 0;
pub const TestNumberDictionaryLookup_Result__kNotFound: TestNumberDictionaryLookup_Result_ = 1;

pub unsafe fn TestTransitionLookup() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        rt::temp!(t_1, TestTransitionLookup_TempAssembler);
        TestTransitionLookup_TempAssembler::ctor(t_1.p(), CodeAssemblerTester::state(&raw mut asm_tester));
        TestTransitionLookup_TempAssembler::Generate(t_1.live());
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let expect_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTransitionLookup_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTransitionLookup_Result__kNotFound as i32).base),
        isolate,
    );
    let ATTRS_COUNT: i32 = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
    let kKeysCount: i32 = 300;
    let root_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut keys: [Handle_Name; 300] = {
        rt::large!(v_2, [Handle_Name; 300]);
        rt::construct_array(v_2 as *mut Handle_Name, 300usize, |e_3| *e_3 = Handle_Name::new());
        *v_2
    };
    let mut rand_gen = rt::room!(RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(&raw mut rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    let factory = Isolate::factory(isolate);
    let any = FieldType::Any_Isolate_ptr(isolate);
    for i in 0..kKeysCount {
        let mut name = Handle_Name::new();
        if i % 30 == 0 {
            name = Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld));
        } else if i % 10 == 0 {
            name = Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        } else {
            let random_key = RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, Smi::kMaxValue);
            name = Handle_Name::new_String_(CcTest::MakeName(c"p".as_ptr(), random_key));
        }
        *(&raw mut keys as *mut Handle_Name).offset(i as isize) = name;
        let is_private = Name::IsAnyPrivate(name.op_arrow().op_arrow());
        let base_attributes: PropertyAttributes = if is_private { DONT_ENUM } else { NONE };
        // Ensure that all the combinations of cases are covered:
        // 1) there is a "base" attributes transition
        // 2) there are other non-base attributes transitions
        if (i & 1) == 0 {
            rt::check!(!Map::CopyWithField(isolate, root_map, DirectHandle_Name::new_Name(name), any, base_attributes, property_constness::kMutable, Representation::Tagged(), INSERT_TRANSITION).base.is_null(), V8_Fatal, c"!Map::CopyWithField(isolate, root_map, name, any, base_attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
        }
        if (i & 2) == 0 {
            for j in 0..ATTRS_COUNT {
                let attributes = PropertyAttributesFromInt(j);
                if attributes as i32 == base_attributes as i32 {
                    continue;
                }
                // Don't add private symbols with enumerable attributes.
                if is_private && (attributes as i32 & DONT_ENUM as i32) == 0 {
                    continue;
                }
                rt::check!(!Map::CopyWithField(isolate, root_map, DirectHandle_Name::new_Name(name), any, attributes, property_constness::kMutable, Representation::Tagged(), INSERT_TRANSITION).base.is_null(), V8_Fatal, c"!Map::CopyWithField(isolate, root_map, name, any, attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
            }
        }
    }
    rt::check!(
        IsTransitionArray(
            Map::raw_transitions(root_map.op_arrow().op_arrow().op_arrow()).base.GetHeapObjectAssumeStrong()
        ),
        V8_Fatal,
        c"IsTransitionArray( root_map->raw_transitions().GetHeapObjectAssumeStrong())"
    );
    let transitions = Handle_TransitionArray::new_Tagged_TransitionArray(
        Cast_TransitionArray_76be(
            Map::raw_transitions(root_map.op_arrow().op_arrow().op_arrow()).base.GetHeapObjectAssumeStrong(),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    rt::check!(
        TransitionsAccessor::CanHaveMoreTransitions(isolate, root_map),
        V8_Fatal,
        c"TransitionsAccessor::CanHaveMoreTransitions(isolate, root_map)"
    );
    // Now try querying keys.
    let mut positive_lookup_tested: bool = false;
    let mut negative_lookup_tested: bool = false;
    for i in 0..kKeysCount {
        let mut name = *(&raw mut keys as *mut Handle_Name).offset(i as isize);
        let transition_number = TransitionArray::SearchNameForTesting(
            transitions.op_arrow().op_arrow(),
            name.op_deref(),
            std::ptr::null_mut::<i32>(),
        );
        if transition_number != TransitionArray::kNotFound {
            let expected_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(TransitionArray::ToKeyIndex(transition_number)),
                isolate,
            );
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
                &raw mut ft,
                Handle_Object::new_TransitionArray(transitions),
                Handle_Object::new_Name(name),
                expect_found,
                Handle_Object::new_Smi(expected_value),
            );
            positive_lookup_tested = true;
        } else {
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
                &raw mut ft,
                Handle_Object::new_TransitionArray(transitions),
                Handle_Object::new_Name(name),
                expect_not_found,
            );
            negative_lookup_tested = true;
        }
    }
    rt::check!(positive_lookup_tested, V8_Fatal, c"positive_lookup_tested");
    rt::check!(negative_lookup_tested, V8_Fatal, c"negative_lookup_tested");
}

pub static register_test_TransitionLookup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TransitionLookup() {
    CcTest::ctor(
        register_test_TransitionLookup.p(),
        Some(TestTransitionLookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TransitionLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TransitionLookup.p());
}

pub type TestTransitionLookup_Result_ = u32;
pub const TestTransitionLookup_Result__kFound: TestTransitionLookup_Result_ = 0;
pub const TestTransitionLookup_Result__kNotFound: TestTransitionLookup_Result_ = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTransitionLookup_TempAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for TestTransitionLookup_TempAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTransitionLookup_TempAssembler) { TestTransitionLookup_TempAssembler::dtor(this) }
}

impl TestTransitionLookup_TempAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) {
        let transitions = CodeAssembler::Parameter_TransitionArray(
            &raw mut (*this).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c26f.p() }),
        );
        let name = CodeAssembler::Parameter_Name(
            &raw mut (*this).base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4e848.p() }),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_247a9.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7feb.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut passed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut failed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut var_transition_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(
            &raw mut var_transition_index,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_transition_index = rt::guard(&raw mut var_transition_index);
        CodeStubAssembler::TransitionLookup(
            this as *mut CodeStubAssembler,
            name,
            transitions,
            &raw mut if_found,
            &raw mut var_transition_index,
            &raw mut if_not_found,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_found);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::compiler_SmiConstant_Result__Result__667_7f71c(
                    &raw mut (*this).base.base_CodeAssembler,
                    TestTransitionLookup_Result__kFound,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60785.p() }),
            )),
            &raw mut failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(expected_arg),
                TNode_0ae0::new_Smi(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_transition_index),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6180.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Smi(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::compiler_SmiConstant_Result__Result__667_7f71c(
                    &raw mut (*this).base.base_CodeAssembler,
                    TestTransitionLookup_Result__kNotFound,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56caa.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut (*this).base.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut (*this).base.base_CodeAssembler, false)),
        );
    }
}

pub unsafe fn AddProperties(object: DirectHandle_JSObject, names: *mut Handle_Name, count: usize) {
    let isolate = Isolate::Current();
    for i in 0..count {
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42usize.wrapping_add(i) as i32).base),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle_Name::new_Name(*names.add(i)),
            value,
            NONE,
        );
    }
}

pub unsafe fn CreateAccessorPair(
    ft: *mut FunctionTester,
    getter_body: *const i8,
    setter_body: *const i8,
) -> Handle_AccessorPair {
    let pair = FactoryBase_Factory::NewAccessorPair(Isolate::factory((*ft).isolate) as *mut FactoryBase_Factory);
    if !getter_body.is_null() {
        AccessorPair::set_getter(
            pair.op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(FunctionTester::NewFunction(ft, getter_body).op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }
    if !setter_body.is_null() {
        AccessorPair::set_setter(
            pair.op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(FunctionTester::NewFunction(ft, setter_body).op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

pub unsafe fn AddProperties_Handle_Object_ptr(
    object: DirectHandle_JSObject,
    names: *mut Handle_Name,
    names_count: usize,
    values: *mut Handle_Object,
    values_count: usize,
    seed: i32,
) {
    let isolate = Isolate::Current();
    for i in 0..names_count {
        let value =
            DirectHandle_Object::new_Object(*values.add(rt::rem((seed as usize).wrapping_add(i), values_count)));
        if IsAccessorPair(value.op_deref()) {
            let pair = Cast_AccessorPair_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
            let getter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                AccessorPair::getter(pair.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let setter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                AccessorPair::setter(pair.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
                object,
                DirectHandle_Name::new_Name(*names.add(i)),
                getter,
                setter,
                NONE,
            )
            .Check();
        } else {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                object,
                DirectHandle_Name::new_Name(*names.add(i)),
                value,
                NONE,
            );
        }
    }
}

pub unsafe fn TestTryHasOwnProperty() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let object = CodeAssembler::Parameter_HeapObject(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0806a.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70ad3.p() }),
        );
        let expected_result = CodeAssembler::UncheckedParameter_MaybeObject(&raw mut m.base_CodeAssembler, 3);
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut if_bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bailout,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bailout = rt::guard(&raw mut if_bailout);
        let map = CodeStubAssembler::LoadMap(&raw mut m, object);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut m, map);
        CodeStubAssembler::TryHasOwnProperty(
            &raw mut m,
            object,
            map,
            TNode_Int32T::new_Uint16T(instance_type),
            unique_name,
            &raw mut if_found,
            &raw mut if_not_found,
            &raw mut if_bailout,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryHasOwnProperty_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1883.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryHasOwnProperty_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d9e40.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_bailout);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryHasOwnProperty_Result__kBailout as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65fb0.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let expect_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryHasOwnProperty_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryHasOwnProperty_Result__kNotFound as i32).base),
        isolate,
    );
    let expect_bailout = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryHasOwnProperty_Result__kBailout as i32).base),
        isolate,
    );
    let factory = Isolate::factory(isolate);
    let deleted_property_name = Handle_Name::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"deleted".as_ptr(), __size_: 7 },
    ));
    let mut names: [Handle_Name; 9] = [
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"a".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bb".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"ccc".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"dddd".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"eeeee".as_ptr(), __size_: 5 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"name".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut objects = vector_Handle_JSObject::new();
    let _objects = rt::guard(&raw mut objects);
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 9]>(),
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = CmpEQImpl_i32_i32(
        inobject_properties,
        Map::GetInObjectProperties(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Fast object, all inobject properties.
    let inobject_properties = (size_of::<[i8; 9]>() * 2) as i32;
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 9]>(),
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = CmpEQImpl_i32_i32(
        inobject_properties,
        Map::GetInObjectProperties(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Fast object, half inobject properties.
    let inobject_properties = (size_of::<[i8; 9]>() / 2) as i32;
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 9]>(),
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = CmpEQImpl_i32_i32(
        inobject_properties,
        Map::GetInObjectProperties(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Dictionary mode object.
    let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
        factory,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
    ));
    let object = Factory::NewJSObject(
        factory,
        function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 9]>(),
    );
    JSObject::NormalizeProperties(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".as_ptr(),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        DirectHandle_Name::new_Name(deleted_property_name),
        DirectHandle_Object::new_JSObject(object),
        NONE,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSObject(object),
            DirectHandle_Name::new_Name(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Global object.
    let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
        factory,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
    ));
    JSFunction::EnsureHasInitialMap(isolate, function);
    Map::set_instance_type(
        JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        JS_GLOBAL_OBJECT_TYPE,
    );
    Map::set_instance_size(
        JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        JSGlobalObject::kHeaderSize,
    );
    Map::SetInObjectUnusedPropertyFields(
        JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        0,
    );
    Map::SetInObjectPropertiesStartInWords_i32(
        JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        Map::instance_size_in_words(JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
    );
    Map::set_is_prototype_map(JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(), true);
    Map::set_is_dictionary_map(JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(), true);
    Map::set_may_have_interesting_properties(
        JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        true,
    );
    let object = Handle_JSObject::new_JSGlobalObject(Factory::NewJSGlobalObject(factory, function));
    AddProperties(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 9]>(),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        DirectHandle_Name::new_Name(deleted_property_name),
        DirectHandle_Object::new_JSObject(object),
        NONE,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSObject(object),
            DirectHandle_Name::new_Name(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    for object in rt::values(
        vector_Handle_JSObject::begin(&raw mut objects).__i_,
        vector_Handle_JSObject::end(&raw mut objects).__i_,
    ) {
        let mut name_index: usize = 0;
        while name_index < size_of::<[i8; 9]>() {
            let name = *(&raw mut names as *mut Handle_Name).add(name_index);
            rt::check!(
                Maybe_bool::FromJust(&mut JSReceiver::HasProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject(object),
                    DirectHandle_Name::new_Name(name)
                )),
                V8_Fatal,
                c"JSReceiver::HasProperty(isolate, object, name).FromJust()"
            );
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
                &raw mut ft,
                Handle_Object::new_JSObject(object),
                Handle_Object::new_Name(name),
                expect_found,
            );
            name_index = name_index.wrapping_add(1);
        }
    }
    {
        let mut non_existing_names: [Handle_Name; 7] = [
            Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_a".as_ptr(), __size_: 4 },
            )),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_bb".as_ptr(), __size_: 5 },
            )),
            Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_ccc".as_ptr(), __size_: 6 },
            )),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_dddd".as_ptr(), __size_: 7 },
            )),
            deleted_property_name,
        ];
        for object in rt::values(
            vector_Handle_JSObject::begin(&raw mut objects).__i_,
            vector_Handle_JSObject::end(&raw mut objects).__i_,
        ) {
            let mut key_index: usize = 0;
            while key_index < size_of::<[i8; 7]>() {
                let name = *(&raw mut non_existing_names as *mut Handle_Name).add(key_index);
                rt::check!(
                    !Maybe_bool::FromJust(&mut JSReceiver::HasProperty_Isolate_ptr(
                        isolate,
                        DirectHandle_JSReceiver::new_JSObject(object),
                        DirectHandle_Name::new_Name(name)
                    )),
                    V8_Fatal,
                    c"!JSReceiver::HasProperty(isolate, object, name).FromJust()"
                );
                FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
                    &raw mut ft,
                    Handle_Object::new_JSObject(object),
                    Handle_Object::new_Name(name),
                    expect_not_found,
                );
                key_index = key_index.wrapping_add(1);
            }
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
        factory,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
    ));
    let object = Factory::NewJSProxy(
        factory,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
        DirectHandle_JSReceiver::new_JSObject(*vector_Handle_JSObject::op_index(&raw mut objects, 0)),
        false,
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_PROXY_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSProxy(object),
        Handle_Object::new_Name(names[0]),
        expect_bailout,
    );
    let object = Handle_JSObject::new_JSGlobalProxy(Isolate::global_proxy(isolate));
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        Handle_Object::new_Name(names[0]),
        expect_bailout,
    );
}

pub static register_test_TryHasOwnProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TryHasOwnProperty() {
    CcTest::ctor(
        register_test_TryHasOwnProperty.p(),
        Some(TestTryHasOwnProperty),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryHasOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TryHasOwnProperty.p());
}

pub type TestTryHasOwnProperty_Result_ = u32;
pub const TestTryHasOwnProperty_Result__kFound: TestTryHasOwnProperty_Result_ = 0;
pub const TestTryHasOwnProperty_Result__kNotFound: TestTryHasOwnProperty_Result_ = 1;
pub const TestTryHasOwnProperty_Result__kBailout: TestTryHasOwnProperty_Result_ = 2;

pub unsafe fn TestTryGetOwnProperty() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let not_found_symbol = Factory::NewSymbol(factory, allocation_type::kOld);
    let bailout_symbol = Factory::NewSymbol(factory, allocation_type::kOld);
    {
        let object = CodeAssembler::Parameter_JSReceiver(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ce5b6.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23146.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler);
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut m as *mut CodeAssembler);
        let _var_value = rt::guard(&raw mut var_value);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut if_bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bailout,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bailout = rt::guard(&raw mut if_bailout);
        let map = CodeStubAssembler::LoadMap(&raw mut m, TNode_HeapObject::new_JSReceiver(object));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut m, map);
        CodeStubAssembler::TryGetOwnProperty(
            &raw mut m,
            context,
            TNode_JSAny::new_JSReceiver(object),
            object,
            map,
            TNode_Int32T::new_Uint16T(instance_type),
            unique_name,
            &raw mut if_found,
            &raw mut var_value,
            &raw mut if_not_found,
            &raw mut if_bailout,
            CodeStubAssembler::kExpectingAnyReceiver,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::UncheckedCast_Object_Object(
                &raw mut m.base_CodeAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_value),
            ),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Symbol(CodeAssembler::HeapConstantNoHole_Symbol(
                &raw mut m.base_CodeAssembler,
                not_found_symbol,
            )),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_bailout);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Symbol(CodeAssembler::HeapConstantNoHole_Symbol(
                &raw mut m.base_CodeAssembler,
                bailout_symbol,
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let deleted_property_name = Handle_Name::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"deleted".as_ptr(), __size_: 7 },
    ));
    let mut names: [Handle_Name; 17] = [
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bb".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"a".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"ccc".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"esajefe".as_ptr(), __size_: 7 },
        )),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"eeeee".as_ptr(), __size_: 5 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"p1".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"acshw23e".as_ptr(), __size_: 8 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"dddd".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"name".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"p2".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"p3".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"p4".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut values: [Handle_Object; 14] = [
        Handle_Object::new_JSFunction(Factory::NewFunctionForTesting(
            factory,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                factory as *mut FactoryBase_Factory,
            )),
        )),
        Handle_Object::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Object::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"a".as_ptr(), __size_: 1 },
        )),
        Handle_Object::new_AccessorPair(CreateAccessorPair(
            &raw mut ft,
            c"() => 188;".as_ptr(),
            c"() => 199;".as_ptr(),
        )),
        Handle_Object::new_JSFunction(Factory::NewFunctionForTesting(
            factory,
            DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"bb".as_ptr(), __size_: 2 },
            )),
        )),
        Handle_Object::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"ccc".as_ptr(), __size_: 3 },
        )),
        Handle_Object::new_AccessorPair(CreateAccessorPair(&raw mut ft, c"() => 88;".as_ptr(), std::ptr::null::<i8>())),
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(1), isolate)),
        Handle_Object::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        )),
        Handle_Object::new_AccessorPair(CreateAccessorPair(&raw mut ft, std::ptr::null::<i8>(), c"() => 99;".as_ptr())),
        Handle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(factory as *mut FactoryBase_Factory, 4.2)),
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(153), isolate)),
        Handle_Object::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
                factory,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    factory as *mut FactoryBase_Factory,
                )),
            )),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )),
        Handle_Object::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut rand_gen = rt::room!(RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(&raw mut rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    let mut objects = vector_Handle_JSObject::new();
    let _objects = rt::guard(&raw mut objects);
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 17]>(),
        &raw mut values as *mut Handle_Object,
        size_of::<[i8; 14]>(),
        RandomNumberGenerator::NextInt(&raw mut rand_gen),
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = CmpEQImpl_i32_i32(
        inobject_properties,
        Map::GetInObjectProperties(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Fast object, all inobject properties.
    let inobject_properties = (size_of::<[i8; 17]>() * 2) as i32;
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 17]>(),
        &raw mut values as *mut Handle_Object,
        size_of::<[i8; 14]>(),
        RandomNumberGenerator::NextInt(&raw mut rand_gen),
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = CmpEQImpl_i32_i32(
        inobject_properties,
        Map::GetInObjectProperties(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Fast object, half inobject properties.
    let inobject_properties = (size_of::<[i8; 17]>() / 2) as i32;
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 17]>(),
        &raw mut values as *mut Handle_Object,
        size_of::<[i8; 14]>(),
        RandomNumberGenerator::NextInt(&raw mut rand_gen),
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = CmpEQImpl_i32_i32(
        inobject_properties,
        Map::GetInObjectProperties(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Dictionary mode object.
    let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
        factory,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
    ));
    let object = Factory::NewJSObject(
        factory,
        function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle_JSObject::new_JSObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 17]>(),
        &raw mut values as *mut Handle_Object,
        size_of::<[i8; 14]>(),
        RandomNumberGenerator::NextInt(&raw mut rand_gen),
    );
    JSObject::NormalizeProperties(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".as_ptr(),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        DirectHandle_Name::new_Name(deleted_property_name),
        DirectHandle_Object::new_JSObject(object),
        NONE,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSObject(object),
            DirectHandle_Name::new_Name(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_366b1(&raw mut objects, &raw const object);
    // Global object.
    let object = Isolate::global_object(isolate);
    AddProperties_Handle_Object_ptr(
        DirectHandle_JSObject::new_JSGlobalObject(object),
        &raw mut names as *mut Handle_Name,
        size_of::<[i8; 17]>(),
        &raw mut values as *mut Handle_Object,
        size_of::<[i8; 14]>(),
        RandomNumberGenerator::NextInt(&raw mut rand_gen),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSGlobalObject(object),
        DirectHandle_Name::new_Name(deleted_property_name),
        DirectHandle_Object::new_JSGlobalObject(object),
        NONE,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSGlobalObject(object),
            DirectHandle_Name::new_Name(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base.base.base).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base.base.base).op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_b1333(
        &raw mut objects,
        &mut Handle_JSObject::new_JSGlobalObject(object),
    );
    for object in rt::values(
        vector_Handle_JSObject::begin(&raw mut objects).__i_,
        vector_Handle_JSObject::end(&raw mut objects).__i_,
    ) {
        let mut name_index: usize = 0;
        while name_index < size_of::<[i8; 17]>() {
            let name = *(&raw mut names as *mut Handle_Name).add(name_index);
            let expected_value = DirectHandle_Object::new_Object(
                JSReceiver::GetProperty_DirectHandle_Name(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject(object),
                    DirectHandle_Name::new_Name(name),
                )
                .ToHandleChecked(),
            );
            let value = DirectHandle_Object::new_Object(
                FunctionTester::Call_Handle_JSObject_Handle_Name(&raw mut ft, object, name).ToHandleChecked(),
            );
            rt::check!(
                Object::SameValue(expected_value.op_deref(), value.op_deref()),
                V8_Fatal,
                c"Object::SameValue(*expected_value, *value)"
            );
            name_index = name_index.wrapping_add(1);
        }
    }
    {
        let mut non_existing_names: [Handle_Name; 7] = [
            Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_a".as_ptr(), __size_: 4 },
            )),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_bb".as_ptr(), __size_: 5 },
            )),
            Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_ccc".as_ptr(), __size_: 6 },
            )),
            Handle_Name::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view { __data_: c"ne_dddd".as_ptr(), __size_: 7 },
            )),
            deleted_property_name,
        ];
        for object in rt::values(
            vector_Handle_JSObject::begin(&raw mut objects).__i_,
            vector_Handle_JSObject::end(&raw mut objects).__i_,
        ) {
            let mut key_index: usize = 0;
            while key_index < size_of::<[i8; 7]>() {
                let name = *(&raw mut non_existing_names as *mut Handle_Name).add(key_index);
                let expected_value = DirectHandle_Object::new_Object(
                    JSReceiver::GetProperty_DirectHandle_Name(
                        isolate,
                        DirectHandle_JSReceiver::new_JSObject(object),
                        DirectHandle_Name::new_Name(name),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(IsUndefined(expected_value.op_deref()), V8_Fatal, c"IsUndefined(*expected_value)");
                let value = DirectHandle_Object::new_Object(
                    FunctionTester::Call_Handle_JSObject_Handle_Name(&raw mut ft, object, name).ToHandleChecked(),
                );
                let _cmp = CmpEQImpl_79a0(not_found_symbol.op_deref(), value.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*not_found_symbol == *value");
                key_index = key_index.wrapping_add(1);
            }
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
        factory,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
    ));
    let object = Factory::NewJSProxy(
        factory,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
        DirectHandle_JSReceiver::new_JSObject(*vector_Handle_JSObject::op_index(&raw mut objects, 0)),
        false,
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_PROXY_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    let value = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_JSProxy_Handle_Name(&raw mut ft, object, names[0]).ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_79a0(bailout_symbol.op_deref(), value.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*bailout_symbol == *value");
    let object = Handle_JSObject::new_JSGlobalProxy(Isolate::global_proxy(isolate));
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    // Global proxies are not supported yet.
    let value = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_JSObject_Handle_Name(&raw mut ft, object, names[0]).ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_79a0(bailout_symbol.op_deref(), value.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*bailout_symbol == *value");
}

pub static register_test_TryGetOwnProperty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TryGetOwnProperty() {
    CcTest::ctor(
        register_test_TryGetOwnProperty.p(),
        Some(TestTryGetOwnProperty),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryGetOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TryGetOwnProperty.p());
}

pub unsafe fn AddElement(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    index: u32,
    value: DirectHandle_Object,
    attributes: PropertyAttributes,
) {
    JSObject::AddDataElement(isolate, object, index, value, attributes);
}

pub unsafe fn TestTryLookupElement() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let object = CodeAssembler::Parameter_HeapObject(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8a4f1.p() }),
        );
        let index = CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cea29.p() }),
            ),
        );
        let expected_result = CodeAssembler::UncheckedParameter_MaybeObject(&raw mut m.base_CodeAssembler, 3);
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut if_bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bailout,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bailout = rt::guard(&raw mut if_bailout);
        let mut if_absent = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_absent,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_absent = rt::guard(&raw mut if_absent);
        let map = CodeStubAssembler::LoadMap(&raw mut m, object);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut m, map);
        CodeStubAssembler::TryLookupElement(
            &raw mut m,
            object,
            map,
            TNode_Int32T::new_Uint16T(instance_type),
            index,
            &raw mut if_found,
            &raw mut if_absent,
            &raw mut if_not_found,
            &raw mut if_bailout,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryLookupElement_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ac70.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_absent);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(kAbsent as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44574.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryLookupElement_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28c60.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_bailout);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_MaybeObject(expected_result),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                    &raw mut m.base_CodeAssembler,
                    Smi::FromInt(TestTryLookupElement_Result__kBailout as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30cb5.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let factory = Isolate::factory(isolate);
    let smi0 =
        Handle_Object::new_Tagged_Object_Isolate_ptr(Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base), isolate);
    let smi1 = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
        isolate,
    );
    let smi7 = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(7).base),
        isolate,
    );
    let smi13 = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(13).base),
        isolate,
    );
    let smi42 = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
        isolate,
    );
    let expect_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryLookupElement_Result__kFound as i32).base),
        isolate,
    );
    let expect_absent = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kAbsent as i32).base),
        isolate,
    );
    let expect_not_found = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryLookupElement_Result__kNotFound as i32).base),
        isolate,
    );
    let expect_bailout = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryLookupElement_Result__kBailout as i32).base),
        isolate,
    );
    let object = Factory::NewJSArray(factory, 0, PACKED_SMI_ELEMENTS, allocation_type::kYoung);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 0, DirectHandle_Object::new_Object(smi0), NONE);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 1, DirectHandle_Object::new_Object(smi0), NONE);
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        PACKED_SMI_ELEMENTS,
        Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 0)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 1)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 7)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 13)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi13,
        expect_not_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 42)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi42,
        expect_not_found,
    );
    let object = Factory::NewJSArray(factory, 0, HOLEY_SMI_ELEMENTS, allocation_type::kYoung);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 0, DirectHandle_Object::new_Object(smi0), NONE);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 13, DirectHandle_Object::new_Object(smi0), NONE);
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        HOLEY_SMI_ELEMENTS,
        Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"HOLEY_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 0)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi0,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 1)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi1,
        expect_not_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 7)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 13)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 42)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi42,
        expect_not_found,
    );
    let object = Factory::NewJSArray(factory, 0, PACKED_ELEMENTS, allocation_type::kYoung);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 0, DirectHandle_Object::new_Object(smi0), NONE);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 1, DirectHandle_Object::new_Object(smi0), NONE);
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        PACKED_ELEMENTS,
        Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"PACKED_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 0)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 1)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 7)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 13)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi13,
        expect_not_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 42)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi42,
        expect_not_found,
    );
    let object = Factory::NewJSArray(factory, 0, HOLEY_ELEMENTS, allocation_type::kYoung);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 0, DirectHandle_Object::new_Object(smi0), NONE);
    AddElement(isolate, DirectHandle_JSObject::new_JSArray(object), 13, DirectHandle_Object::new_Object(smi0), NONE);
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        HOLEY_ELEMENTS,
        Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 0)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi0,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 1)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi1,
        expect_not_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 7)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 13)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSArray(object), 42)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSArray(object),
        smi42,
        expect_not_found,
    );
    let buffer = ArrayBuffer::New_usize(
        isolate as *mut crate::include::v8_isolate::Isolate,
        8,
        backing_store_initialization_mode::kZeroInitialized,
    );
    let object = Factory::NewJSTypedArray(
        factory,
        kExternalInt32Array,
        Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const buffer), false),
        0,
        2,
        false,
    );
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        INT32_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base.base.base.base).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"INT32_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle_JSReceiver::new_JSTypedArray(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSTypedArray(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle_JSReceiver::new_JSTypedArray(object),
            1
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSTypedArray(object),
        smi1,
        expect_found,
    );
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(-10), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(42), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let _backing_store = rt::scoped(ArrayBufferBase::GetBackingStore(
            Local_ArrayBuffer::op_arrow(&raw const buffer) as *mut ArrayBufferBase,
        ));
        ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const buffer), Local_Value::new()).Check();
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(0), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(-10), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(42), isolate);
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_Smi_Handle(&raw mut key, isolate, smi);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSTypedArray(object),
            key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSTypedArray(object),
            Handle_Object::new_Smi(smi),
            expect_absent,
        );
    }
    let constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::string_function(isolate));
    let object = Factory::NewJSObject(
        factory,
        constructor,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    let str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"ab".as_ptr(), __size_: 2 },
    ));
    JSPrimitiveWrapper::set_value(
        Cast_0543(object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
        Tagged_JSAny::new_String_(str_.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    AddElement(isolate, DirectHandle_JSObject::new_JSObject(object), 13, DirectHandle_Object::new_Object(smi0), NONE);
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        FAST_STRING_WRAPPER_ELEMENTS,
        Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"FAST_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 0)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 1)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 7)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 13)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 42)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi42,
        expect_not_found,
    );
    let constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::string_function(isolate));
    let object = Factory::NewJSObject(
        factory,
        constructor,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    let str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"ab".as_ptr(), __size_: 2 },
    ));
    JSPrimitiveWrapper::set_value(
        Cast_0543(object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
        Tagged_JSAny::new_String_(str_.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    AddElement(isolate, DirectHandle_JSObject::new_JSObject(object), 13, DirectHandle_Object::new_Object(smi0), NONE);
    JSObject::NormalizeElements(isolate, DirectHandle_JSObject::new_JSObject(object));
    let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
        SLOW_STRING_WRAPPER_ELEMENTS,
        Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"SLOW_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 0)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 1)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 7)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 13)),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe_bool::FromJust(&mut JSReceiver::HasElement(isolate, DirectHandle_JSReceiver::new_JSObject(object), 42)),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi42,
        expect_not_found,
    );
    let handler = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let function = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(
        factory,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
    ));
    let object = Factory::NewJSProxy(
        factory,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
        DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(handler),
        false,
    );
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_PROXY_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSProxy(object),
        smi0,
        expect_bailout,
    );
    let object = Handle_JSObject::new_JSGlobalObject(Isolate::global_object(isolate));
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi0,
        expect_bailout,
    );
    let object = Handle_JSObject::new_JSGlobalProxy(Isolate::global_proxy(isolate));
    let _cmp = CmpEQImpl_InstanceType_InstanceType(
        JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        &raw mut ft,
        Handle_Object::new_JSObject(object),
        smi0,
        expect_bailout,
    );
}

pub static register_test_TryLookupElement: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TryLookupElement() {
    CcTest::ctor(
        register_test_TryLookupElement.p(),
        Some(TestTryLookupElement),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryLookupElement".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TryLookupElement.p());
}

pub type TestTryLookupElement_Result_ = u32;
pub const TestTryLookupElement_Result__kFound: TestTryLookupElement_Result_ = 0;
pub const kAbsent: TestTryLookupElement_Result_ = 1;
pub const TestTryLookupElement_Result__kNotFound: TestTryLookupElement_Result_ = 2;
pub const TestTryLookupElement_Result__kBailout: TestTryLookupElement_Result_ = 3;

pub unsafe fn TestAllocateJSObjectFromMap() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    {
        let map = CodeAssembler::Parameter_Map(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fb9d.p() }),
        );
        let properties = CodeAssembler::Parameter_HeapObject(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29480.p() }),
        );
        let elements = CodeAssembler::Parameter_FixedArray(
            &raw mut m.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67a0f.p() }),
        );
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            &raw mut m,
            map,
            optional_TNode_HeapObject::new_TNode_HeapObject_ref_0(properties),
            optional_TNode_FixedArray::new_TNode_FixedArray_ref_0(elements),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIfNot(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSArrayMap(&raw mut m, map)),
            &raw mut done,
            goto_hint::kNone,
        );
        // JS array verification requires the length field to be set.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut m,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSArray, length_) as i32,
            CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0),
        );
        CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut m, &raw mut done);
        CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_JSObject(result));
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut maps: [Handle_Map; 2] = [
        handle_Map(JSFunction::initial_map(Isolate::object_function(isolate).op_arrow().op_arrow()), isolate),
        handle_Map(JSFunction::initial_map(Isolate::array_function(isolate).op_arrow().op_arrow()), isolate),
    ];
    let empty_fixed_array = FactoryBase_Factory::empty_fixed_array(factory as *mut FactoryBase_Factory);
    let empty_property_array = DirectHandle_PropertyArray::new_PropertyArray(
        FactoryBase_Factory::empty_property_array(factory as *mut FactoryBase_Factory),
    );
    let mut i: usize = 0;
    while i < size_of::<[i8; 2]>() {
        let map = *(&raw mut maps as *mut Handle_Map).add(i);
        let result = DirectHandle_JSObject::new_JSObject(Cast_JSObject_Object_Handle(
            FunctionTester::Call_Handle_Map_7240(&raw mut ft, map, empty_fixed_array, empty_fixed_array)
                .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            HeapObject::map(&raw const (*result.op_arrow().op_arrow().op_arrow()).base.base),
            map.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"result->map() == *map");
        let _cmp = CmpEQImpl_968a(
            JSReceiver::property_array(result.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            empty_property_array.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"result->property_array() == *empty_property_array");
        let _cmp =
            CmpEQImpl_e41c(JSObject::elements(result.op_arrow().op_arrow().op_arrow()), empty_fixed_array.op_deref());
        rt::check!(_cmp, V8_Fatal, c"result->elements() == *empty_fixed_array");
        rt::check!(
            JSReceiver::HasFastProperties(result.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            V8_Fatal,
            c"result->HasFastProperties()"
        );
        i = i.wrapping_add(1);
    }
    // TODO(cbruni): handle in-object properties
    let object = Cast_JSObject_Object_DirectHandle(
        Utils::OpenDirectHandle_Data_ptr(
            Local_Value::op_deref(&CompileRun(c"var object = {a:1,b:2, 1:1, 2:2}; object".as_ptr())) as *const Data,
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    JSObject::NormalizeProperties(isolate, object, KEEP_INOBJECT_PROPERTIES, 0, c"Normalize".as_ptr());
    let properties = Handle_HeapObject::new_NameDictionary(handle_NameDictionary(
        JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
        isolate,
    ));
    let result = DirectHandle_JSObject::new_JSObject(Cast_JSObject_Object_Handle(
        FunctionTester::Call_Handle_Map_1b6e(
            &raw mut ft,
            handle_Map(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base), isolate),
            properties,
            handle_FixedArrayBase(JSObject::elements(object.op_arrow().op_arrow().op_arrow()), isolate),
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
        HeapObject::map(&raw const (*result.op_arrow().op_arrow().op_arrow()).base.base),
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
    );
    rt::check!(_cmp, V8_Fatal, c"result->map() == object->map()");
    let _cmp = CmpEQImpl_0648(
        JSReceiver::property_dictionary(result.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
        JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
    );
    rt::check!(_cmp, V8_Fatal, c"result->property_dictionary() == object->property_dictionary()");
    rt::check!(
        !JSReceiver::HasFastProperties(result.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
        V8_Fatal,
        c"!result->HasFastProperties()"
    );
}

pub static register_test_AllocateJSObjectFromMap: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocateJSObjectFromMap() {
    CcTest::ctor(
        register_test_AllocateJSObjectFromMap.p(),
        Some(TestAllocateJSObjectFromMap),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateJSObjectFromMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocateJSObjectFromMap.p());
}

pub unsafe fn TestAllocationFoldingCSA() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let kNumArrays: u32 = 7;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let length = CodeStubAssembler::SmiUntag(
        &raw mut m,
        CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1638e.p() }),
        ),
    );
    let result = CodeAssembler::UncheckedCast_FixedArray_FixedArrayBase(
        &raw mut m.base_CodeAssembler,
        CodeStubAssembler::AllocateFixedArray_IntPtrT(
            &raw mut m,
            PACKED_ELEMENTS,
            length,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            optional_TNode_Map::new(nullopt),
        ),
    );
    let mut i: u32 = 1;
    while i <= kNumArrays {
        let array_length = i.wrapping_mul(kTaggedSize as u32) as i32;
        let array = CodeStubAssembler::AllocateByteArray(
            &raw mut m,
            CodeAssembler::UintPtrConstant(&raw mut m.base_CodeAssembler, array_length as usize),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut m,
            result,
            i.wrapping_sub(1) as i32,
            TNode_Object::new_ByteArray(array),
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        i = i.wrapping_add(1);
    }
    CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_FixedArray(result));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let fixed_array_length = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromUInt(kNumArrays), isolate);
    let result = DirectHandle_FixedArray::new_FixedArray(Cast_FixedArray_Object_Handle(
        FunctionTester::Call_Handle_Smi(&raw mut ft, fixed_array_length).ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let _cmp = CmpEQImpl_u32_u32(
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*result.op_arrow().op_arrow().op_arrow()).base.base,
        )),
        kNumArrays,
    );
    rt::check!(_cmp, V8_Fatal, c"result->length().value() == kNumArrays");
    rt::check!(
        IsAligned_usize_i32(
            HeapObject::address(&raw const (*result.op_arrow().op_arrow().op_arrow()).base.base.base),
            kTaggedSize
        ),
        V8_Fatal,
        c"IsAligned(result->address(), kTaggedSize)"
    );
    let mut prev_array = Tagged_ByteArray::new();
    let mut i: u32 = 1;
    while i <= kNumArrays {
        let current_array = Cast_ByteArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i.wrapping_sub(1),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            IsAligned_usize_i32(current_array.base.address(), kTaggedSize),
            V8_Fatal,
            c"IsAligned(current_array.address(), kTaggedSize)"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*current_array.op_arrow()).base.base,
            )),
            i.wrapping_mul(kTaggedSize as u32),
        );
        rt::check!(_cmp, V8_Fatal, c"current_array->length().value() == i * kTaggedSize");
        if i != 1 {
            let _cmp = CmpEQImpl_usize_usize(
                prev_array.base.address().wrapping_add(PrimitiveArrayBase_ByteArray_u8::AllocatedSize(
                    prev_array.op_arrow() as *const PrimitiveArrayBase_ByteArray_u8,
                ) as usize),
                current_array.base.address(),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"prev_array.address() + prev_array->AllocatedSize() == current_array.address()"
            );
        }
        prev_array = current_array;
        i = i.wrapping_add(1);
    }
}

pub static register_test_AllocationFoldingCSA: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocationFoldingCSA() {
    CcTest::ctor(
        register_test_AllocationFoldingCSA.p(),
        Some(TestAllocationFoldingCSA),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocationFoldingCSA".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocationFoldingCSA.p());
}

// Tests that allocation code emitted by {csa_alloc} yields ordered hash tables
// identical to those produced by {alloc}.
pub unsafe fn TestDictionaryAllocation_NameDictionary(
    csa_alloc: *const __Cr_function_fn_f97b0,
    alloc_: *const __Cr_function_fn_01326,
    max_capacity: i32,
) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let capacity = CodeAssembler::Parameter_Smi(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_467ea.p() }),
    );
    let result = __Cr_function_fn_f97b0::call(csa_alloc, &raw mut m, CodeStubAssembler::SmiUntag(&raw mut m, capacity));
    CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_NameDictionary(result));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle_NameDictionary::new_NameDictionary(__Cr_function_fn_01326::call(alloc_, isolate, i));
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(
            &raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base.base.base.base,
        );
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::memcmp(
                HeapObject::address(
                    &raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base.base.base.base,
                ) as *mut rt::c_void,
                HeapObject::address(result.op_arrow().op_arrow().op_arrow()) as *mut rt::c_void,
                size as usize,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"0 == memcmp(reinterpret_cast<void*>(dict->address()), reinterpret_cast<void*>(result->address()), size)"
        );
        i = rt::f64_to_i32(i as f64 * 1.1 + 1.0);
    }
}

pub unsafe fn TestDictionaryAllocation_OrderedHashMap(
    csa_alloc: *const __Cr_function_fn_54b69,
    alloc_: *const __Cr_function_fn_42d1d,
    max_capacity: i32,
) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let capacity = CodeAssembler::Parameter_Smi(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee50e.p() }),
    );
    let result = __Cr_function_fn_54b69::call(csa_alloc, &raw mut m, CodeStubAssembler::SmiUntag(&raw mut m, capacity));
    CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_OrderedHashMap(result));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle_OrderedHashMap::new_OrderedHashMap(__Cr_function_fn_42d1d::call(alloc_, isolate, i));
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base);
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::memcmp(
                HeapObject::address(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().op_arrow().op_arrow()) as *mut rt::c_void,
                size as usize,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"0 == memcmp(reinterpret_cast<void*>(dict->address()), reinterpret_cast<void*>(result->address()), size)"
        );
        i = rt::f64_to_i32(i as f64 * 1.1 + 1.0);
    }
}

pub unsafe fn TestDictionaryAllocation_OrderedHashSet(
    csa_alloc: *const __Cr_function_fn_9cf59,
    alloc_: *const __Cr_function_fn_66bd4,
    max_capacity: i32,
) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let capacity = CodeAssembler::Parameter_Smi(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a8a0.p() }),
    );
    let result = __Cr_function_fn_9cf59::call(csa_alloc, &raw mut m, CodeStubAssembler::SmiUntag(&raw mut m, capacity));
    CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_OrderedHashSet(result));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle_OrderedHashSet::new_OrderedHashSet(__Cr_function_fn_66bd4::call(alloc_, isolate, i));
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base);
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::memcmp(
                HeapObject::address(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().op_arrow().op_arrow()) as *mut rt::c_void,
                size as usize,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"0 == memcmp(reinterpret_cast<void*>(dict->address()), reinterpret_cast<void*>(result->address()), size)"
        );
        i = rt::f64_to_i32(i as f64 * 1.1 + 1.0);
    }
}

pub unsafe fn TestDictionaryAllocation_OrderedNameDictionary(
    csa_alloc: *const __Cr_function_fn_f4560,
    alloc_: *const __Cr_function_fn_9d78a,
    max_capacity: i32,
) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let capacity = CodeAssembler::Parameter_Smi(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6d35.p() }),
    );
    let result = __Cr_function_fn_f4560::call(csa_alloc, &raw mut m, CodeStubAssembler::SmiUntag(&raw mut m, capacity));
    CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_OrderedNameDictionary(result));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle_OrderedNameDictionary::new_OrderedNameDictionary(__Cr_function_fn_9d78a::call(
            alloc_, isolate, i,
        ));
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base);
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::memcmp(
                HeapObject::address(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base.base.base)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().op_arrow().op_arrow()) as *mut rt::c_void,
                size as usize,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"0 == memcmp(reinterpret_cast<void*>(dict->address()), reinterpret_cast<void*>(result->address()), size)"
        );
        i = rt::f64_to_i32(i as f64 * 1.1 + 1.0);
    }
}

pub unsafe fn TestAllocateNameDictionary() {
    let csa_alloc = TestAllocateNameDictionary_Lambda_2159 { _empty: 0 };
    let alloc_ = TestAllocateNameDictionary_Lambda_2162 { _empty: 0 };
    {
        rt::large_temp!(t_1, __Cr_function_fn_f97b0);
        rt::large_temp!(t_2, __Cr_function_fn_01326);
        __Cr_function_fn_f97b0::ctor_Lambda_void(t_1.p(), csa_alloc);
        TestDictionaryAllocation_NameDictionary(
            t_1.live(),
            {
                __Cr_function_fn_01326::ctor_Lambda_void(t_2.p(), alloc_);
                t_2.live()
            },
            256,
        );
    }
}

pub static register_test_AllocateNameDictionary: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocateNameDictionary() {
    CcTest::ctor(
        register_test_AllocateNameDictionary.p(),
        Some(TestAllocateNameDictionary),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateNameDictionary".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocateNameDictionary.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateNameDictionary_Lambda_2159 {
    pub _empty: u8,
}

impl TestAllocateNameDictionary_Lambda_2159 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode_IntPtrT) -> TNode_NameDictionary {
        CodeStubAssembler::AllocateNameDictionary_TNode_IntPtrT(
            m,
            cap,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateNameDictionary_Lambda_2162 {
    pub _empty: u8,
}

impl TestAllocateNameDictionary_Lambda_2162 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle_NameDictionary {
        NameDictionary::New_Isolate(isolate, capacity, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
    }
}

pub unsafe fn TestAllocateOrderedNameDictionary() {
    let csa_alloc = TestAllocateOrderedNameDictionary_Lambda_2169 { _empty: 0 };
    let alloc_ = TestAllocateOrderedNameDictionary_Lambda_2172 { _empty: 0 };
    {
        rt::large_temp!(t_1, __Cr_function_fn_f4560);
        rt::large_temp!(t_2, __Cr_function_fn_9d78a);
        __Cr_function_fn_f4560::ctor_Lambda_void(t_1.p(), csa_alloc);
        TestDictionaryAllocation_OrderedNameDictionary(
            t_1.live(),
            {
                __Cr_function_fn_9d78a::ctor_Lambda_void(t_2.p(), alloc_);
                t_2.live()
            },
            256,
        );
    }
}

pub static register_test_AllocateOrderedNameDictionary: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocateOrderedNameDictionary() {
    CcTest::ctor(
        register_test_AllocateOrderedNameDictionary.p(),
        Some(TestAllocateOrderedNameDictionary),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateOrderedNameDictionary".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocateOrderedNameDictionary.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedNameDictionary_Lambda_2169 {
    pub _empty: u8,
}

impl TestAllocateOrderedNameDictionary_Lambda_2169 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: *mut CodeStubAssembler,
        cap: TNode_IntPtrT,
    ) -> TNode_OrderedNameDictionary {
        CodeStubAssembler::AllocateOrderedNameDictionary_TNode_IntPtrT(m, cap)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedNameDictionary_Lambda_2172 {
    pub _empty: u8,
}

impl TestAllocateOrderedNameDictionary_Lambda_2172 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle_OrderedNameDictionary {
        OrderedNameDictionary::Allocate(isolate, capacity, allocation_type::kYoung).ToHandleChecked()
    }
}

pub unsafe fn TestAllocateOrderedHashSet() {
    // ignoring capacitites, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashSet_Lambda_2180 { _empty: 0 };
    let alloc_ = TestAllocateOrderedHashSet_Lambda_2183 { _empty: 0 };
    {
        rt::large_temp!(t_1, __Cr_function_fn_9cf59);
        rt::large_temp!(t_2, __Cr_function_fn_66bd4);
        __Cr_function_fn_9cf59::ctor_Lambda_void(t_1.p(), csa_alloc);
        TestDictionaryAllocation_OrderedHashSet(
            t_1.live(),
            {
                __Cr_function_fn_66bd4::ctor_Lambda_void(t_2.p(), alloc_);
                t_2.live()
            },
            1,
        );
    }
}

pub static register_test_AllocateOrderedHashSet: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocateOrderedHashSet() {
    CcTest::ctor(
        register_test_AllocateOrderedHashSet.p(),
        Some(TestAllocateOrderedHashSet),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateOrderedHashSet".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocateOrderedHashSet.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashSet_Lambda_2180 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashSet_Lambda_2180 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode_IntPtrT) -> TNode_OrderedHashSet {
        CodeStubAssembler::AllocateOrderedHashSet(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashSet_Lambda_2183 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashSet_Lambda_2183 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle_OrderedHashSet {
        OrderedHashSet::Allocate_Isolate(
            isolate,
            OrderedHashTable_OrderedHashSet_1::kInitialCapacity,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
    }
}

pub unsafe fn TestAllocateOrderedHashMap() {
    // ignoring capacities, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashMap_Lambda_2192 { _empty: 0 };
    let alloc_ = TestAllocateOrderedHashMap_Lambda_2195 { _empty: 0 };
    {
        rt::large_temp!(t_1, __Cr_function_fn_54b69);
        rt::large_temp!(t_2, __Cr_function_fn_42d1d);
        __Cr_function_fn_54b69::ctor_Lambda_void(t_1.p(), csa_alloc);
        TestDictionaryAllocation_OrderedHashMap(
            t_1.live(),
            {
                __Cr_function_fn_42d1d::ctor_Lambda_void(t_2.p(), alloc_);
                t_2.live()
            },
            1,
        );
    }
}

pub static register_test_AllocateOrderedHashMap: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocateOrderedHashMap() {
    CcTest::ctor(
        register_test_AllocateOrderedHashMap.p(),
        Some(TestAllocateOrderedHashMap),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateOrderedHashMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocateOrderedHashMap.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashMap_Lambda_2192 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashMap_Lambda_2192 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode_IntPtrT) -> TNode_OrderedHashMap {
        CodeStubAssembler::AllocateOrderedHashMap(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashMap_Lambda_2195 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashMap_Lambda_2195 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle_OrderedHashMap {
        OrderedHashMap::Allocate_Isolate(
            isolate,
            OrderedHashTable_OrderedHashMap_2::kInitialCapacity,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
    }
}

pub unsafe fn TestPopAndReturnFromJSBuiltinWithStackParameters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumStackParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumStackParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::PopAndReturn(
            &raw mut m.base_CodeAssembler,
            CodeStubAssembler::SmiUntag(
                &raw mut m,
                CodeAssembler::Parameter_Smi(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14407.p() }),
                ),
            )
            .to_Node_ptr(),
            CodeAssembler::SmiConstant_Tagged_Smi(&raw mut m.base_CodeAssembler, Smi::FromInt(1234)).to_Node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    CodeAssemblerTester::GenerateCode(&raw mut asm_tester);
}

pub static register_test_PopAndReturnFromJSBuiltinWithStackParameters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PopAndReturnFromJSBuiltinWithStackParameters() {
    CcTest::ctor(
        register_test_PopAndReturnFromJSBuiltinWithStackParameters.p(),
        Some(TestPopAndReturnFromJSBuiltinWithStackParameters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnFromJSBuiltinWithStackParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_PopAndReturnFromJSBuiltinWithStackParameters.p());
}

pub unsafe fn TestPopAndReturnFromTFCBuiltinWithStackParameters() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFC-style builtin with stack arguments.
    // For the testing purposes we need any interface descriptor that has at
    // least one argument passed on stack.
    let descriptor = FlattenIntoArrayWithMapFnDescriptor::new();
    let _cmp = CmpLTImpl_i32_i32(0, StaticCallInterfaceDescriptor_a8c4::GetStackParameterCount());
    rt::check!(_cmp, V8_Fatal, c"0 < Descriptor::GetStackParameterCount()");
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        &raw mut asm_tester,
        isolate,
        &FlattenIntoArrayWithMapFnDescriptor::new().base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::PopAndReturn(
            &raw mut m.base_CodeAssembler,
            CodeStubAssembler::SmiUntag(
                &raw mut m,
                CodeAssembler::Parameter_Smi(
                    &raw mut m.base_CodeAssembler,
                    0,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a854c.p() }),
                ),
            )
            .to_Node_ptr(),
            CodeAssembler::SmiConstant_Tagged_Smi(&raw mut m.base_CodeAssembler, Smi::FromInt(1234)).to_Node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    CodeAssemblerTester::GenerateCode(&raw mut asm_tester);
}

pub static register_test_PopAndReturnFromTFCBuiltinWithStackParameters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PopAndReturnFromTFCBuiltinWithStackParameters() {
    CcTest::ctor(
        register_test_PopAndReturnFromTFCBuiltinWithStackParameters.p(),
        Some(TestPopAndReturnFromTFCBuiltinWithStackParameters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnFromTFCBuiltinWithStackParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_PopAndReturnFromTFCBuiltinWithStackParameters.p());
}

pub unsafe fn MakeConstantNode_Object(m: *mut CodeStubAssembler, value: Handle_Object) -> TNode_Object {
    if Is_Smi_Object(value) {
        return TNode_Object::new_Smi(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            Smi::ToInt(value.op_deref()),
        ));
    }
    TNode_Object::new_HeapObject(CodeAssembler::HeapConstantNoHole_HeapObject(
        m as *mut CodeAssembler,
        Cast_HeapObject_Object_Handle(value, SourceLocation::CurrentIfDebug()),
    ))
}

pub unsafe fn MakeConstantNode_Smi(m: *mut CodeStubAssembler, value: Handle_Smi) -> TNode_Smi {
    CodeAssembler::SmiConstant(
        m as *mut CodeAssembler,
        Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base)),
    )
}

pub unsafe fn MakeConstantNode_JSAny(m: *mut CodeStubAssembler, value: Handle_JSAny) -> TNode_JSAny {
    if Is_Smi_JSAny(value) {
        return TNode_JSAny::new_Smi(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            Smi::ToInt(value.op_deref().base),
        ));
    }
    TNode_JSAny::new_JSAnyNotSmi(CodeAssembler::HeapConstantNoHole_JSAnyNotSmi(
        m as *mut CodeAssembler,
        Cast_JSAnyNotSmi_JSAny_Handle(value, SourceLocation::CurrentIfDebug()),
    ))
}

// Builds a CSA function that calls |target| function with given arguments
// |number_of_iterations| times and checks that the stack pointer values before
// the calls and after the calls are the same.
// Then this new function is called multiple times.
pub unsafe fn CallFunctionWithStackPointerChecks_Handle_Smi_490e(
    isolate: *mut Isolate,
    mut expected_result: Handle_Object,
    mut target: Handle_JSAny,
    mut receiver: Handle_JSAny,
    mut args: Handle_Smi,
    mut args_6: Handle_Smi,
    mut args_7: Handle_Smi,
    mut args_8: Handle_Smi,
) {
    // Setup CSA for creating TFJ-style builtin.
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        &raw mut asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut context = CodeAssembler::Parameter_Context(
            &raw mut m.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4bff5.p() }),
        );
        // GetStackPointer is available only when V8_CC_GNU is defined.
        let get_stack_ptr = CodeAssembler::ExternalConstant(
            &raw mut m.base_CodeAssembler,
            ExternalReference::Create_usize(
                rt::fn_address(GetStackPointer as unsafe fn() -> usize),
                ExternalReference::BUILTIN_CALL,
            ),
        );
        // CSA doesn't have instructions for reading current stack pointer value,
        // so we use a C function that returns address of its local variable.
        // This is a good-enough approximation for the stack pointer.
        let type_intptr = MachineType::IntPtr();
        let stack_pointer0 = CodeAssembler::UncheckedCast_WordT(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::CallCFunction(
                &raw mut m.base_CodeAssembler,
                get_stack_ptr.to_Node_ptr(),
                optional_MachineType::new_MachineType_ref_0(type_intptr),
            ),
        );
        // CSA::CallCFunction() aligns stack pointer before the call, so off-by one
        // errors will not be detected. In order to handle this we do the calls in a
        // loop in order to exaggerate the effect of potentially broken stack
        // pointer so that the GetStackPointer function will be able to notice it.
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                &raw mut m,
                CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 0),
                CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 153),
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_81114(
                        t_1.p(),
                        CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda {
                            m: &raw mut m,
                            context: &raw mut context,
                            target: &raw mut target,
                            receiver: &raw mut receiver,
                            args_4: &raw mut args,
                            args_5: &raw mut args_6,
                            args_6: &raw mut args_7,
                            args_7: &raw mut args_8,
                            expected_result: &raw mut expected_result,
                        },
                    );
                    t_1.live()
                },
                1,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        let stack_pointer1 = CodeAssembler::UncheckedCast_WordT(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::CallCFunction(
                &raw mut m.base_CodeAssembler,
                get_stack_ptr.to_Node_ptr(),
                optional_MachineType::new_MachineType_ref_0(type_intptr),
            ),
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeAssembler::WordEqual(&raw mut m.base_CodeAssembler, stack_pointer0, stack_pointer1),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 42)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        1,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut result = DirectHandle_Object::new();
    for _ in 0..100i32 {
        result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(42), result.op_deref());
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == *result");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda {
    pub m: *mut CodeStubAssembler,
    pub context: *mut TNode_Context,
    pub target: *mut Handle_JSAny,
    pub receiver: *mut Handle_JSAny,
    pub args_4: *mut Handle_Smi,
    pub args_5: *mut Handle_Smi,
    pub args_6: *mut Handle_Smi,
    pub args_7: *mut Handle_Smi,
    pub expected_result: *mut Handle_Object,
}

impl CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let result = TNode_Object::new_JSAny(CodeStubAssembler::Call_JSAny_TNode_Smi_2385(
            (*this).m,
            *(*this).context,
            MakeConstantNode_JSAny((*this).m, *(*this).target),
            MakeConstantNode_JSAny((*this).m, *(*this).receiver),
            MakeConstantNode_Smi((*this).m, *(*this).args_4),
            MakeConstantNode_Smi((*this).m, *(*this).args_5),
            MakeConstantNode_Smi((*this).m, *(*this).args_6),
            MakeConstantNode_Smi((*this).m, *(*this).args_7),
        ));
        CodeStubAssembler::FastCheck(
            (*this).m,
            CodeStubAssembler::TaggedEqual(
                (*this).m,
                TNode_0ae0::new_Object(result),
                TNode_0ae0::new_Object(MakeConstantNode_Object((*this).m, *(*this).expected_result)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4885.p() }),
            ),
        );
    }
}

pub unsafe fn TestPopAndReturnConstant() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        &raw mut asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let kFormalParams: i32 = 0;
    let kActualParams: i32 = 4 + kJSArgcReceiverSlots;
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let argc = CodeAssembler::UncheckedParameter_Int32T(
            &raw mut m.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut m.base_CodeAssembler,
                TNode_Word32T::new_Int32T(argc),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, kActualParams)),
            ),
        );
        let pop_count = kActualParams;
        CodeAssembler::PopAndReturn(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, pop_count as isize).to_Node_ptr(),
            CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1234).to_Node_ptr(),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kFormalParams,
    );
    let _ft = rt::guard(&raw mut ft);
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let expected_result = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1234), isolate);
    CallFunctionWithStackPointerChecks_Handle_Smi_490e(
        isolate,
        Handle_Object::new_Smi(expected_result),
        Handle_JSAny::new_JSFunction(ft.function),
        receiver,
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(3), isolate),
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(4), isolate),
    );
}

pub static register_test_PopAndReturnConstant: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PopAndReturnConstant() {
    CcTest::ctor(
        register_test_PopAndReturnConstant.p(),
        Some(TestPopAndReturnConstant),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnConstant".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_PopAndReturnConstant.p());
}

pub unsafe fn TestPopAndReturnVariable() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        &raw mut asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let kFormalParams: i32 = 0;
    let kActualParams: i32 = 4 + kJSArgcReceiverSlots;
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let argc = CodeAssembler::UncheckedParameter_Int32T(
            &raw mut m.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut m.base_CodeAssembler,
                TNode_Word32T::new_Int32T(argc),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, kActualParams)),
            ),
        );
        let pop_count = kActualParams;
        CodeAssembler::PopAndReturn(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, pop_count as isize).to_Node_ptr(),
            CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1234).to_Node_ptr(),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kFormalParams,
    );
    let _ft = rt::guard(&raw mut ft);
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let expected_result = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1234), isolate);
    CallFunctionWithStackPointerChecks_Handle_Smi_490e(
        isolate,
        Handle_Object::new_Smi(expected_result),
        Handle_JSAny::new_JSFunction(ft.function),
        receiver,
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(3), isolate),
        Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(4), isolate),
    );
}

pub static register_test_PopAndReturnVariable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PopAndReturnVariable() {
    CcTest::ctor(
        register_test_PopAndReturnVariable.p(),
        Some(TestPopAndReturnVariable),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnVariable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_PopAndReturnVariable.p());
}

pub unsafe fn TestOneToTwoByteStringCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        &raw mut m,
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84d1e.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8be56.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 5),
        String_::ONE_BYTE_ENCODING,
        String_::TWO_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut m.base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let string1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"abcde".as_ptr(), __size_: 5 },
    );
    let mut array: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2: Handle_String_ = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        ArrayVector_u16_5(&raw mut array).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call_Handle_String__Handle_String_(&raw mut ft, string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    let _cmp = CmpEQImpl_u8_u16(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = CmpEQImpl_u8_u16(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = CmpEQImpl_u8_u16(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = CmpEQImpl_u8_u16(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = CmpEQImpl_u8_u16(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[4]"
    );
}

pub static register_test_OneToTwoByteStringCopy: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OneToTwoByteStringCopy() {
    CcTest::ctor(
        register_test_OneToTwoByteStringCopy.p(),
        Some(TestOneToTwoByteStringCopy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"OneToTwoByteStringCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_OneToTwoByteStringCopy.p());
}

pub unsafe fn TestOneToOneByteStringCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        &raw mut m,
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_493b5.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_22abf.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 5),
        String_::ONE_BYTE_ENCODING,
        String_::ONE_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut m.base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let string1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"abcde".as_ptr(), __size_: 5 },
    );
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2: Handle_String_ = FactoryBase_Factory::NewStringFromOneByte(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ArrayVector_u8_5(&raw mut array).to_Vector_const_u8_u8(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call_Handle_String__Handle_String_(&raw mut ft, string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[4]"
    );
}

pub static register_test_OneToOneByteStringCopy: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OneToOneByteStringCopy() {
    CcTest::ctor(
        register_test_OneToOneByteStringCopy.p(),
        Some(TestOneToOneByteStringCopy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"OneToOneByteStringCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_OneToOneByteStringCopy.p());
}

pub unsafe fn TestOneToOneByteStringCopyNonZeroStart() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        &raw mut m,
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6add1.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_412b7.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 3),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 2),
        String_::ONE_BYTE_ENCODING,
        String_::ONE_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut m.base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let string1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"abcde".as_ptr(), __size_: 5 },
    );
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2: Handle_String_ = FactoryBase_Factory::NewStringFromOneByte(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ArrayVector_u8_5(&raw mut array).to_Vector_const_u8_u8(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call_Handle_String__Handle_String_(&raw mut ft, string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = CmpEQImpl_u8_u8(
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[4]"
    );
    let _cmp = CmpEQImpl_i32_u8(
        100,
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(_cmp, V8_Fatal, c"100 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]");
    let _cmp = CmpEQImpl_i32_u8(
        101,
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(_cmp, V8_Fatal, c"101 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]");
    let _cmp = CmpEQImpl_i32_u8(
        102,
        *SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(_cmp, V8_Fatal, c"102 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]");
}

pub static register_test_OneToOneByteStringCopyNonZeroStart: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OneToOneByteStringCopyNonZeroStart() {
    CcTest::ctor(
        register_test_OneToOneByteStringCopyNonZeroStart.p(),
        Some(TestOneToOneByteStringCopyNonZeroStart),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"OneToOneByteStringCopyNonZeroStart".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_OneToOneByteStringCopyNonZeroStart.p());
}

pub unsafe fn TestTwoToTwoByteStringCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        &raw mut m,
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1f5d4.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut m.base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0146f.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 5),
        String_::TWO_BYTE_ENCODING,
        String_::TWO_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut m.base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let mut array1: [u16; 5] = [2000, 2001, 2002, 2003, 2004];
    let string1: Handle_String_ = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        ArrayVector_u16_5(&raw mut array1).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut array2: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2: Handle_String_ = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        ArrayVector_u16_5(&raw mut array2).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call_Handle_String__Handle_String_(&raw mut ft, string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    let _cmp = CmpEQImpl_u16_u16(
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = CmpEQImpl_u16_u16(
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = CmpEQImpl_u16_u16(
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = CmpEQImpl_u16_u16(
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = CmpEQImpl_u16_u16(
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
        *SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle(string2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[4]"
    );
}

pub static register_test_TwoToTwoByteStringCopy: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TwoToTwoByteStringCopy() {
    CcTest::ctor(
        register_test_TwoToTwoByteStringCopy.p(),
        Some(TestTwoToTwoByteStringCopy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TwoToTwoByteStringCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TwoToTwoByteStringCopy.p());
}

pub unsafe fn TestArguments() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        &raw mut asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let argc = CodeAssembler::UncheckedParameter_Int32T(
            &raw mut m.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let mut arguments = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut arguments, &raw mut m, argc);
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_JSAny(CodeStubArguments::AtIndex(&raw const arguments, 0)),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 12)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f367.p() }),
            ),
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_JSAny(CodeStubArguments::AtIndex(&raw const arguments, 1)),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 13)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_837e0.p() }),
            ),
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_JSAny(CodeStubArguments::AtIndex(&raw const arguments, 2)),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 14)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e848a.p() }),
            ),
        );
        CodeStubArguments::PopAndReturn(&raw mut arguments, CodeStubArguments::GetReceiver(&raw const arguments));
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut result = DirectHandle_Object::new();
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Smi_Handle_Smi_Handle_Smi(
            &raw mut ft,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_62bd(Isolate::global_proxy(isolate).op_deref(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Smi_9e0b(
            &raw mut ft,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_62bd(Isolate::global_proxy(isolate).op_deref(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Smi_87ec(
            &raw mut ft,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(16), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(17), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(18), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(19), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_62bd(Isolate::global_proxy(isolate).op_deref(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*isolate->global_proxy() == *result");
}

pub static register_test_Arguments: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Arguments() {
    CcTest::ctor(
        register_test_Arguments.p(),
        Some(TestArguments),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"Arguments".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_Arguments.p());
}

pub unsafe fn TestArgumentsForEach() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        &raw mut asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let argc = CodeAssembler::UncheckedParameter_Int32T(
            &raw mut m.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let mut arguments = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut arguments, &raw mut m, argc);
        let mut sum = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut sum, &raw mut m as *mut CodeAssembler);
        let _sum = rt::guard(&raw mut sum);
        let list = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut sum as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const m.base_CodeAssembler),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut sum,
            CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_12ddf);
            __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_4fcd0(
                t_1.p(),
                TestArgumentsForEach_Lambda { sum: &raw mut sum, m: &raw mut m },
            );
            CodeStubArguments::ForEach_ZoneVector_CodeAssemblerVariable_ptr_ref(
                &raw const arguments,
                &raw const list,
                t_1.live(),
                TNode_IntPtrT::new(),
                TNode_IntPtrT::new(),
            );
        }
        CodeStubArguments::PopAndReturn(
            &raw mut arguments,
            TNode_JSAny::new_Smi(TypedCodeAssemblerVariable_Smi::value(&raw const sum)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut result = DirectHandle_Object::new();
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Smi_Handle_Smi_Handle_Smi(
            &raw mut ft,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(12 + 13 + 14), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(12 + 13 + 14) == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Smi_9e0b(
            &raw mut ft,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(12 + 13 + 14 + 15), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(12 + 13 + 14 + 15) == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Smi_87ec(
            &raw mut ft,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(16), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(17), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(18), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(19), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
        Smi::FromInt(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19),
        result.op_deref(),
    );
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19) == *result");
}

pub static register_test_ArgumentsForEach: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArgumentsForEach() {
    CcTest::ctor(
        register_test_ArgumentsForEach.p(),
        Some(TestArgumentsForEach),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ArgumentsForEach".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArgumentsForEach.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArgumentsForEach_Lambda {
    pub sum: *mut TypedCodeAssemblerVariable_Smi,
    pub m: *mut CodeStubAssembler,
}

impl TestArgumentsForEach_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode_Object) {
        TypedCodeAssemblerVariable_Smi::op_assign(
            (*this).sum,
            CodeStubAssembler::SmiAdd(
                (*this).m,
                TypedCodeAssemblerVariable_Smi::value((*this).sum),
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    (*this).m as *mut CodeAssembler,
                    arg,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
    }
}

pub unsafe fn TestIsDebugActive() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut if_active = rt::room!(CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(&raw mut if_active, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _if_active = rt::guard(&raw mut if_active);
    let mut if_not_active = rt::room!(CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(
        &raw mut if_not_active,
        &raw mut m as *mut CodeAssembler,
        CodeAssemblerLabel::kNonDeferred,
    );
    let _if_not_active = rt::guard(&raw mut if_not_active);
    CodeAssembler::Branch_TNode_IntegralT(
        &raw mut m.base_CodeAssembler,
        TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDebugActive(&raw mut m)),
        &raw mut if_active,
        &raw mut if_not_active,
        branch_hint::kNone,
    );
    CodeStubAssembler::Bind(&raw mut m, &raw mut if_active);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut m)),
    );
    CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_active);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut m)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    rt::check!(!Debug::is_active(Isolate::debug(isolate)), V8_Fatal, c"!isolate->debug()->is_active()");
    let mut result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    let debug_is_active = ExternalReference::address(&ExternalReference::debug_is_active_address(isolate)) as *mut bool;
    // Cheat to enable debug (TODO: do this properly).
    *debug_is_active = true;
    result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
    let _cmp = CmpEQImpl_66f6(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    // Reset debug mode.
    *debug_is_active = false;
}

pub static register_test_IsDebugActive: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsDebugActive() {
    CcTest::ctor(
        register_test_IsDebugActive.p(),
        Some(TestIsDebugActive),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsDebugActive".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsDebugActive.p());
}

pub unsafe fn TestShortBuiltinCallsThreshold() {
    let kPhysicalMemoryThreshold: usize = 4 * GB as usize;
    // If the physical memory is < kPhysicalMemoryThreshold then the old space
    // size must be below the kShortBuiltinCallsOldSpaceThreshold.
    let physical_memory: usize = kPhysicalMemoryThreshold.wrapping_sub(MB as usize);
    let mut old: usize = Heap::OldGenerationSizeFromPhysicalMemory(physical_memory);
    let _cmp = CmpLTImpl_usize_usize(old, kShortBuiltinCallsOldSpaceSizeThreshold);
    rt::check!(_cmp, V8_Fatal, c"old < kShortBuiltinCallsOldSpaceSizeThreshold");
    // If the physical memory is >= kPhysicalMemoryThreshold then the old space
    // size must be below the kShortBuiltinCallsOldSpaceThreshold.
    old = Heap::OldGenerationSizeFromPhysicalMemory(kPhysicalMemoryThreshold);
    let _cmp = CmpGEImpl_usize_usize(old, kShortBuiltinCallsOldSpaceSizeThreshold);
    rt::check!(_cmp, V8_Fatal, c"old >= kShortBuiltinCallsOldSpaceSizeThreshold");
    old = Heap::OldGenerationSizeFromPhysicalMemory(kPhysicalMemoryThreshold.wrapping_add(MB as usize));
    let _cmp = CmpGEImpl_usize_usize(old, kShortBuiltinCallsOldSpaceSizeThreshold);
    rt::check!(_cmp, V8_Fatal, c"old >= kShortBuiltinCallsOldSpaceSizeThreshold");
}

pub static register_test_ShortBuiltinCallsThreshold: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ShortBuiltinCallsThreshold() {
    CcTest::ctor(
        register_test_ShortBuiltinCallsThreshold.p(),
        Some(TestShortBuiltinCallsThreshold),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ShortBuiltinCallsThreshold".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ShortBuiltinCallsThreshold.p());
}

pub unsafe fn TestCallBuiltin() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let receiver = CodeAssembler::Parameter_Object(
        &raw mut m.base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41452.p() }),
    );
    let name = CodeAssembler::Parameter_Name(
        &raw mut m.base.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_317e2.p() }),
    );
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let value = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Name(
        &raw mut m.base.base_CodeAssembler,
        builtin::GetProperty,
        TNode_Object::new_Context(context),
        receiver,
        name,
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, value);
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let factory = Isolate::factory(isolate);
    let name = Handle_Name::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"a".as_ptr(), __size_: 1 },
    ));
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    let object = Factory::NewJSObjectWithNullProto(factory);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        DirectHandle_Name::new_Name(name),
        value,
        NONE,
    );
    let result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_JSObject_Handle_Name(&raw mut ft, object, name).ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_5af9(value.op_deref(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*value == *result");
}

pub static register_test_CallBuiltin: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CallBuiltin() {
    CcTest::ctor(
        register_test_CallBuiltin.p(),
        Some(TestCallBuiltin),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CallBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CallBuiltin.p());
}

pub unsafe fn TestTailCallBuiltin() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let receiver = CodeAssembler::Parameter_Object(
        &raw mut m.base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db616.p() }),
    );
    let name = CodeAssembler::Parameter_Name(
        &raw mut m.base.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f132a.p() }),
    );
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    CodeAssembler::TailCallBuiltin_TNode_Object_TNode_Name(
        &raw mut m.base.base_CodeAssembler,
        builtin::GetProperty,
        TNode_Object::new_Context(context),
        receiver,
        name,
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let factory = Isolate::factory(isolate);
    let name = Handle_Name::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"a".as_ptr(), __size_: 1 },
    ));
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    let object = Factory::NewJSObjectWithNullProto(factory);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(object),
        DirectHandle_Name::new_Name(name),
        value,
        NONE,
    );
    let result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_JSObject_Handle_Name(&raw mut ft, object, name).ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_5af9(value.op_deref(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*value == *result");
}

pub static register_test_TailCallBuiltin: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TailCallBuiltin() {
    CcTest::ctor(
        register_test_TailCallBuiltin.p(),
        Some(TestTailCallBuiltin),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TailCallBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TailCallBuiltin.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendJSArrayCodeStubAssembler {
    pub base: CodeStubAssembler,
    pub kind_: ElementsKind,
}

impl rt::Destroy for AppendJSArrayCodeStubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AppendJSArrayCodeStubAssembler) { AppendJSArrayCodeStubAssembler::dtor(this) }
}

impl AppendJSArrayCodeStubAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, kind: ElementsKind) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        (*this).kind_ = kind;
    }

    #[inline]
    pub unsafe fn TestAppendJSArrayImpl(
        this: *mut Self,
        isolate: *mut Isolate,
        csa_tester: *mut CodeAssemblerTester,
        o1: Handle_Object,
        o2: Handle_Object,
        o3: Handle_Object,
        o4: Handle_Object,
        initial_size: i32,
        result_size: i32,
    ) {
        let array = Factory::NewJSArray_ElementsKind(
            Isolate::factory(isolate),
            (*this).kind_,
            2,
            initial_size as u32,
            array_storage_allocation_mode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            allocation_type::kYoung,
        );
        Object::SetElement(
            isolate,
            DirectHandle_JSAny::new_JSArray(array),
            0,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(1),
                isolate,
            )),
            kDontThrow,
        )
        .Check();
        Object::SetElement(
            isolate,
            DirectHandle_JSAny::new_JSArray(array),
            1,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(2),
                isolate,
            )),
            kDontThrow,
        )
        .Check();
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                (Self::kNumParams + kJSArgcReceiverSlots) as isize,
            ),
        );
        let mut arg_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut arg_index, &raw mut (*this).base.base_CodeAssembler);
        let _arg_index = rt::guard(&raw mut arg_index);
        let mut bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut bailout,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _bailout = rt::guard(&raw mut bailout);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut arg_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        let length = CodeStubAssembler::BuildAppendJSArray_CodeStubArguments_ptr(
            this as *mut CodeStubAssembler,
            (*this).kind_,
            CodeAssembler::HeapConstantNoHole_JSArray(&raw mut (*this).base.base_CodeAssembler, array),
            &raw mut args,
            &raw mut arg_index,
            &raw mut bailout,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Smi(length));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut bailout);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
                this as *mut CodeStubAssembler,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const arg_index),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                ),
            )),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(csa_tester)),
            Self::kNumParams,
        );
        let _ft = rt::guard(&raw mut ft);
        let result = DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_Object_22b1(&raw mut ft, o1, o2, o3, o4).ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_ElementsKind_ElementsKind(
            (*this).kind_,
            JSObject::GetElementsKind(array.op_arrow().op_arrow() as *const JSObject),
        );
        rt::check!(_cmp, V8_Fatal, c"kind_ == array->GetElementsKind()");
        let _cmp = CmpEQImpl_i32_i32(
            result_size,
            Cast_Smi_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).value(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size == i::Cast<Smi>(*result).value()");
        let _cmp = CmpEQImpl_i32_i32(result_size, Smi::ToInt(JSArray::length(array.op_arrow().op_arrow()).base));
        rt::check!(_cmp, V8_Fatal, c"result_size == Smi::ToInt(array->length())");
        let mut obj = DirectHandle_Object::new_Object(
            JSReceiver::GetElement(isolate, DirectHandle_JSReceiver::new_JSArray(array), 2).ToHandleChecked(),
        );
        let undefined_value = DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base,
            isolate,
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 3 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.op_deref().base)
            } else {
                o1.op_deref()
            },
            obj.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 3 ? *undefined_value : *o1 == *obj");
        obj = DirectHandle_Object::new_Object(
            JSReceiver::GetElement(isolate, DirectHandle_JSReceiver::new_JSArray(array), 3).ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 4 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.op_deref().base)
            } else {
                o2.op_deref()
            },
            obj.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 4 ? *undefined_value : *o2 == *obj");
        obj = DirectHandle_Object::new_Object(
            JSReceiver::GetElement(isolate, DirectHandle_JSReceiver::new_JSArray(array), 4).ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 5 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.op_deref().base)
            } else {
                o3.op_deref()
            },
            obj.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 5 ? *undefined_value : *o3 == *obj");
        obj = DirectHandle_Object::new_Object(
            JSReceiver::GetElement(isolate, DirectHandle_JSReceiver::new_JSArray(array), 5).ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 6 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.op_deref().base)
            } else {
                o4.op_deref()
            },
            obj.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 6 ? *undefined_value : *o4 == *obj");
    }

    #[inline]
    pub unsafe fn TestAppendJSArray(
        isolate: *mut Isolate,
        kind: ElementsKind,
        o1: Tagged_Object,
        o2: Tagged_Object,
        o3: Tagged_Object,
        o4: Tagged_Object,
        initial_size: i32,
        result_size: i32,
    ) {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kNumParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(Self);
        Self::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester), kind);
        let _m = rt::guard(&raw mut m);
        Self::TestAppendJSArrayImpl(
            &raw mut m,
            isolate,
            &raw mut asm_tester,
            Handle_Object::new_Tagged_Object_Isolate_ptr(o1, isolate),
            Handle_Object::new_Tagged_Object_Isolate_ptr(o2, isolate),
            Handle_Object::new_Tagged_Object_Isolate_ptr(o3, isolate),
            Handle_Object::new_Tagged_Object_Isolate_ptr(o4, isolate),
            initial_size,
            result_size,
        );
    }

    pub const kNumParams: i32 = 4;
}

pub unsafe fn TestBuildAppendJSArrayFastElement() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(5).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        6,
        6,
    );
}

pub static register_test_BuildAppendJSArrayFastElement: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastElement() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastElement.p(),
        Some(TestBuildAppendJSArrayFastElement),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastElement".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastElement.p());
}

pub unsafe fn TestBuildAppendJSArrayFastElementGrow() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(5).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        2,
        6,
    );
}

pub static register_test_BuildAppendJSArrayFastElementGrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastElementGrow() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastElementGrow.p(),
        Some(TestBuildAppendJSArrayFastElementGrow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastElementGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastElementGrow.p());
}

pub unsafe fn TestBuildAppendJSArrayFastSmiElement() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_SMI_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(5).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        6,
        6,
    );
}

pub static register_test_BuildAppendJSArrayFastSmiElement: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastSmiElement() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastSmiElement.p(),
        Some(TestBuildAppendJSArrayFastSmiElement),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElement".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastSmiElement.p());
}

pub unsafe fn TestBuildAppendJSArrayFastSmiElementGrow() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_SMI_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(5).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        2,
        6,
    );
}

pub static register_test_BuildAppendJSArrayFastSmiElementGrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastSmiElementGrow() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastSmiElementGrow.p(),
        Some(TestBuildAppendJSArrayFastSmiElementGrow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElementGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastSmiElementGrow.p());
}

pub unsafe fn TestBuildAppendJSArrayFastSmiElementObject() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_SMI_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        6,
        4,
    );
}

pub static register_test_BuildAppendJSArrayFastSmiElementObject: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastSmiElementObject() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastSmiElementObject.p(),
        Some(TestBuildAppendJSArrayFastSmiElementObject),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElementObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastSmiElementObject.p());
}

pub unsafe fn TestBuildAppendJSArrayFastSmiElementObjectGrow() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_SMI_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        2,
        4,
    );
}

pub static register_test_BuildAppendJSArrayFastSmiElementObjectGrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastSmiElementObjectGrow() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastSmiElementObjectGrow.p(),
        Some(TestBuildAppendJSArrayFastSmiElementObjectGrow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElementObjectGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastSmiElementObjectGrow.p());
}

pub unsafe fn TestBuildAppendJSArrayFastDoubleElements() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_DOUBLE_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(5).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        6,
        6,
    );
}

pub static register_test_BuildAppendJSArrayFastDoubleElements: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastDoubleElements() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastDoubleElements.p(),
        Some(TestBuildAppendJSArrayFastDoubleElements),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastDoubleElements".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastDoubleElements.p());
}

pub unsafe fn TestBuildAppendJSArrayFastDoubleElementsGrow() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_DOUBLE_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(5).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        2,
        6,
    );
}

pub static register_test_BuildAppendJSArrayFastDoubleElementsGrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastDoubleElementsGrow() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastDoubleElementsGrow.p(),
        Some(TestBuildAppendJSArrayFastDoubleElementsGrow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastDoubleElementsGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastDoubleElementsGrow.p());
}

pub unsafe fn TestBuildAppendJSArrayFastDoubleElementsObject() {
    let isolate = CcTest::InitIsolateOnce();
    AppendJSArrayCodeStubAssembler::TestAppendJSArray(
        isolate,
        PACKED_DOUBLE_ELEMENTS,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(3).base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(4).base),
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(6).base),
        6,
        4,
    );
}

pub static register_test_BuildAppendJSArrayFastDoubleElementsObject: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuildAppendJSArrayFastDoubleElementsObject() {
    CcTest::ctor(
        register_test_BuildAppendJSArrayFastDoubleElementsObject.p(),
        Some(TestBuildAppendJSArrayFastDoubleElementsObject),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastDoubleElementsObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BuildAppendJSArrayFastDoubleElementsObject.p());
}

pub unsafe fn CustomPromiseHook_plain(p0: PromiseHookType, p1: usize, p2: usize) {
    CustomPromiseHook(p0, rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn CustomPromiseHook(type_: PromiseHookType, promise: Local_Promise, parentPromise: Local_Value) {}

pub unsafe fn TestIsPromiseHookEnabled() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
            &raw mut m,
            CodeStubAssembler::IsIsolatePromiseHookEnabledOrHasAsyncEventDelegate(&raw mut m),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    Isolate::SetPromiseHook(isolate, Some(CustomPromiseHook_plain));
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_66f6(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    Isolate::SetPromiseHook(isolate, None);
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

pub static register_test_IsPromiseHookEnabled: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsPromiseHookEnabled() {
    CcTest::ctor(
        register_test_IsPromiseHookEnabled.p(),
        Some(TestIsPromiseHookEnabled),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsPromiseHookEnabled".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsPromiseHookEnabled.p());
}

pub unsafe fn TestNewJSPromise() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, TNode_Object::new_JSPromise(promise));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsJSPromise(result.op_deref()), V8_Fatal, c"IsJSPromise(*result)");
}

pub static register_test_NewJSPromise: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NewJSPromise() {
    CcTest::ctor(
        register_test_NewJSPromise.p(),
        Some(TestNewJSPromise),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewJSPromise".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NewJSPromise.p());
}

pub unsafe fn TestNewJSPromise2() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_PromiseState(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        Promise::kRejected,
        TNode_JSAny::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base.base_CodeAssembler, 1)),
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, TNode_Object::new_JSPromise(promise));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsJSPromise(result.op_deref()), V8_Fatal, c"IsJSPromise(*result)");
    let js_promise = Cast_JSPromise_Object_DirectHandle(result, SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_PromiseState_PromiseState(
        Promise::kRejected,
        JSPromise::status(js_promise.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::Promise::kRejected == js_promise->status()");
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
        Smi::FromInt(1),
        JSPromise::result(js_promise.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(1) == js_promise->result()");
    rt::check!(
        !JSPromise::has_handler(js_promise.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!js_promise->has_handler()"
    );
}

pub static register_test_NewJSPromise2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NewJSPromise2() {
    CcTest::ctor(
        register_test_NewJSPromise2.p(),
        Some(TestNewJSPromise2),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewJSPromise2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NewJSPromise2.p());
}

pub unsafe fn TestIsSymbol() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let symbol = CodeAssembler::Parameter_HeapObject(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_73018.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
            &raw mut m,
            TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
                symbol,
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Symbol(
            &raw mut ft,
            Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_66f6(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_InternalizedString(
            &raw mut ft,
            FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

pub static register_test_IsSymbol: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsSymbol() {
    CcTest::ctor(
        register_test_IsSymbol.p(),
        Some(TestIsSymbol),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsSymbol".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsSymbol.p());
}

pub unsafe fn TestIsPrivateSymbol() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let symbol = CodeAssembler::Parameter_HeapObject(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7d878.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
            &raw mut m,
            TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
                symbol,
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Symbol(
            &raw mut ft,
            Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_InternalizedString(
            &raw mut ft,
            FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Symbol(
            &raw mut ft,
            Factory::NewPrivateSymbol(Isolate::factory(isolate), allocation_type::kOld),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_66f6(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
}

pub static register_test_IsPrivateSymbol: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsPrivateSymbol() {
    CcTest::ctor(
        register_test_IsPrivateSymbol.p(),
        Some(TestIsPrivateSymbol),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsPrivateSymbol".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsPrivateSymbol.p());
}

pub unsafe fn TestPromiseHasHandler() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base.base_CodeAssembler,
        TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
            &raw mut m.base,
            TorqueGeneratedExportedMacrosAssembler::PromiseHasHandler(
                &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
                promise,
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_c5f2(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(), result.op_deref());
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

pub static register_test_PromiseHasHandler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PromiseHasHandler() {
    CcTest::ctor(
        register_test_PromiseHasHandler.p(),
        Some(TestPromiseHasHandler),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PromiseHasHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_PromiseHasHandler.p());
}

pub unsafe fn TestCreatePromiseResolvingFunctionsContext() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(&raw mut m.base, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
    );
    let promise_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctionsContext(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        promise,
        CodeAssembler::BooleanConstant(&raw mut m.base.base_CodeAssembler, false),
        native_context,
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, TNode_Object::new_Context(promise_context));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
    rt::check!(IsContext(result.op_deref()), V8_Fatal, c"IsContext(*result)");
    let context_js = Cast_Context_Object_DirectHandle(result, SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_aa9c(
        Isolate::root(isolate, root_index::kEmptyScopeInfo),
        Context::scope_info(context_js.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = CmpEQImpl_c160(
        Isolate::native_context(isolate).op_deref(),
        Context::native_context(context_js.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->native_context() == context_js->native_context()");
    rt::check!(
        IsJSPromise(Context::GetNoCell(
            context_js.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kPromiseIfNotResolvedSlot as i32
        )),
        V8_Fatal,
        c"IsJSPromise( context_js->GetNoCell(PromiseBuiltins::kPromiseIfNotResolvedSlot))"
    );
    let _cmp = CmpEQImpl_c5f2(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        Context::GetNoCell(context_js.op_arrow().op_arrow().op_arrow(), PromiseBuiltins::kDebugEventSlot as i32),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"ReadOnlyRoots(isolate).false_value() == context_js->GetNoCell(PromiseBuiltins::kDebugEventSlot)"
    );
}

pub static register_test_CreatePromiseResolvingFunctionsContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CreatePromiseResolvingFunctionsContext() {
    CcTest::ctor(
        register_test_CreatePromiseResolvingFunctionsContext.p(),
        Some(TestCreatePromiseResolvingFunctionsContext),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CreatePromiseResolvingFunctionsContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CreatePromiseResolvingFunctionsContext.p());
}

pub unsafe fn TestCreatePromiseResolvingFunctions() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(&raw mut m.base, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
    );
    let funcs = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctions(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        promise,
        CodeAssembler::BooleanConstant(&raw mut m.base.base_CodeAssembler, false),
        native_context,
    );
    let resolve = funcs.resolve;
    let reject = funcs.reject;
    let kSize = CodeAssembler::IntPtrConstant(&raw mut m.base.base_CodeAssembler, 2);
    let arr = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
        &mut CodeAssembler::Cast_FixedArrayBase(
            &raw mut m.base.base_CodeAssembler,
            CodeStubAssembler::AllocateFixedArray_IntPtrT(
                &raw mut m.base,
                PACKED_ELEMENTS,
                kSize,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                optional_TNode_Map::new(nullopt),
            ),
            rt::EMPTY.as_ptr(),
        ),
    );
    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
        &raw mut m.base,
        arr,
        0,
        TNode_Object::new_JSFunction(resolve),
        UPDATE_WRITE_BARRIER,
        check_bounds::kAlways,
    );
    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
        &raw mut m.base,
        arr,
        1,
        TNode_Object::new_JSFunction(reject),
        UPDATE_WRITE_BARRIER,
        check_bounds::kAlways,
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, TNode_Object::new_FixedArray(arr));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result_obj = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsFixedArray(result_obj.op_deref()), V8_Fatal, c"IsFixedArray(*result_obj)");
    let result_arr = Cast_FixedArray_Object_DirectHandle(result_obj, SourceLocation::CurrentIfDebug());
    rt::check!(
        IsJSFunction(TaggedArrayBase_FixedArray_Object::get(
            result_arr.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0
        )),
        V8_Fatal,
        c"IsJSFunction(result_arr->get(0))"
    );
    rt::check!(
        IsJSFunction(TaggedArrayBase_FixedArray_Object::get(
            result_arr.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            1
        )),
        V8_Fatal,
        c"IsJSFunction(result_arr->get(1))"
    );
}

pub static register_test_CreatePromiseResolvingFunctions: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CreatePromiseResolvingFunctions() {
    CcTest::ctor(
        register_test_CreatePromiseResolvingFunctions.p(),
        Some(TestCreatePromiseResolvingFunctions),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CreatePromiseResolvingFunctions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CreatePromiseResolvingFunctions.p());
}

pub unsafe fn TestNewElementsCapacity() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
            &raw mut m,
            CodeStubAssembler::CalculateNewElementsCapacity_IntPtrT(
                &raw mut m,
                CodeStubAssembler::SmiUntag(
                    &raw mut m,
                    CodeAssembler::Parameter_Smi(
                        &raw mut m.base_CodeAssembler,
                        1,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_229a6.p(),
                        }),
                    ),
                ),
            ),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    let mut result_obj: Tagged_Smi = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    result_obj = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    result_obj = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1025), isolate);
    result_obj = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
}

pub static register_test_NewElementsCapacity: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NewElementsCapacity() {
    CcTest::ctor(
        register_test_NewElementsCapacity.p(),
        Some(TestNewElementsCapacity),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewElementsCapacity".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NewElementsCapacity.p());
}

pub unsafe fn TestNewElementsCapacitySmi() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::CalculateNewElementsCapacity_Smi(
            &raw mut m,
            CodeAssembler::UncheckedParameter_Smi(&raw mut m.base_CodeAssembler, 1),
        )),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(0), isolate);
    let mut result_obj: Tagged_Smi = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    result_obj = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    result_obj = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1025), isolate);
    result_obj = FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, test_value).op_deref();
    let _cmp = CmpEQImpl_i32_i32(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.op_deref().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
}

pub static register_test_NewElementsCapacitySmi: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NewElementsCapacitySmi() {
    CcTest::ctor(
        register_test_NewElementsCapacitySmi.p(),
        Some(TestNewElementsCapacitySmi),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewElementsCapacitySmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NewElementsCapacitySmi.p());
}

pub unsafe fn TestAllocateRootFunctionWithContext() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(&raw mut m.base, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
    );
    let promise_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctionsContext(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        promise,
        CodeAssembler::BooleanConstant(&raw mut m.base.base_CodeAssembler, false),
        native_context,
    );
    let resolve = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
        &raw mut m.base,
        root_index::kPromiseCapabilityDefaultResolveSharedFun,
        promise_context,
        optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b4276(
            native_context,
        ),
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, TNode_Object::new_JSFunction(resolve));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result_obj = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsJSFunction(result_obj.op_deref()), V8_Fatal, c"IsJSFunction(*result_obj)");
    let fun = Cast_JSFunction_Object_DirectHandle(result_obj, SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_6649(
        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_property_array(),
        JSReceiver::property_array(&raw const (*fun.op_arrow().op_arrow().op_arrow()).base.base.base),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).empty_property_array() == fun->property_array()");
    let _cmp = CmpEQImpl_57fd(
        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
        JSObject::elements(&raw const (*fun.op_arrow().op_arrow().op_arrow()).base.base),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).empty_fixed_array() == fun->elements()");
    let _cmp = CmpEQImpl_d7ec(
        FactoryBase_Factory::many_closures_cell(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        JSFunction::raw_feedback_cell(fun.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->factory()->many_closures_cell() == fun->raw_feedback_cell()");
    rt::check!(
        !JSFunction::has_prototype_slot(fun.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!fun->has_prototype_slot()"
    );
    let _cmp = CmpEQImpl_7a1b(
        Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate)).op_deref(),
        JSFunction::shared(fun.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == fun->shared()"
    );
    let _cmp = CmpEQImpl_Tagged_Code_ref_Tagged_Code_ref(
        SharedFunctionInfo::GetCode(
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate)).op_arrow().op_arrow(),
            isolate,
        ),
        JSFunction::code(fun.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate->factory() ->promise_capability_default_resolve_shared_fun() ->GetCode(isolate) == fun->code(isolate)");
}

pub static register_test_AllocateRootFunctionWithContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocateRootFunctionWithContext() {
    CcTest::ctor(
        register_test_AllocateRootFunctionWithContext.p(),
        Some(TestAllocateRootFunctionWithContext),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateRootFunctionWithContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocateRootFunctionWithContext.p());
}

pub unsafe fn TestCreatePromiseGetCapabilitiesExecutorContext() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(&raw mut m.base, context);
    let capability = TorqueGeneratedExportedMacrosAssembler::CreatePromiseCapability(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        TNode_Union_JSReceiver_Undefined::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
        TNode_Union_JSFunction_Undefined::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
        TNode_Union_JSFunction_Undefined::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m.base)),
    );
    let executor_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseCapabilitiesExecutorContext(
        &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
        native_context,
        capability,
    );
    CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, TNode_Object::new_Context(executor_context));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result_obj = DirectHandle_Object::new_Object(
        FunctionTester::Call_Handle_Undefined(
            &raw mut ft,
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsContext(result_obj.op_deref()), V8_Fatal, c"IsContext(*result_obj)");
    let context_js = Cast_Context_Object_DirectHandle(result_obj, SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_FunctionContextSlot_i32(
        PromiseBuiltins::kCapabilitiesContextLength,
        Context::length(context_js.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"PromiseBuiltins::kCapabilitiesContextLength == context_js->length()");
    let _cmp = CmpEQImpl_aa9c(
        Isolate::root(isolate, root_index::kEmptyScopeInfo),
        Context::scope_info(context_js.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = CmpEQImpl_c160(
        Isolate::native_context(isolate).op_deref(),
        Context::native_context(context_js.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->native_context() == context_js->native_context()");
    rt::check!(
        IsPromiseCapability(Context::GetNoCell(
            context_js.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kCapabilitySlot as i32
        )),
        V8_Fatal,
        c"IsPromiseCapability( context_js->GetNoCell(PromiseBuiltins::kCapabilitySlot))"
    );
}

pub static register_test_CreatePromiseGetCapabilitiesExecutorContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CreatePromiseGetCapabilitiesExecutorContext() {
    CcTest::ctor(
        register_test_CreatePromiseGetCapabilitiesExecutorContext.p(),
        Some(TestCreatePromiseGetCapabilitiesExecutorContext),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CreatePromiseGetCapabilitiesExecutorContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CreatePromiseGetCapabilitiesExecutorContext.p());
}

pub unsafe fn TestNewPromiseCapability() {
    let isolate = CcTest::InitIsolateOnce();
    {
        let kNumParams: i32 = 0;
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(PromiseBuiltinsAssembler);
        PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut m.base, context);
        let promise_constructor = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut m.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::PROMISE_FUNCTION_INDEX as i32,
        );
        let debug_event = TNode_True::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut m.base));
        let capability = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_True(
            &raw mut m.base.base_CodeAssembler,
            builtin::NewPromiseCapability,
            TNode_Object::new_Context(context),
            promise_constructor,
            debug_event,
        );
        CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, capability);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let _ft = rt::guard(&raw mut ft);
        let result_obj = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
        rt::check!(IsPromiseCapability(result_obj.op_deref()), V8_Fatal, c"IsPromiseCapability(*result_obj)");
        let result = Cast_5edc(result_obj, SourceLocation::CurrentIfDebug());
        rt::check!(
            IsJSPromise_Tagged_HeapObject(PromiseCapability::promise(result.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsJSPromise(result->promise())"
        );
        rt::check!(
            IsJSFunction(PromiseCapability::resolve(result.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->resolve())"
        );
        rt::check!(
            IsJSFunction(PromiseCapability::reject(result.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->reject())"
        );
        let _cmp = CmpEQImpl_7a1b(
            Factory::promise_capability_default_reject_shared_fun(Isolate::factory(isolate)).op_deref(),
            JSFunction::shared(
                Cast_JSFunction_JSAny_Tagged(
                    PromiseCapability::reject(result.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*isolate->factory()->promise_capability_default_reject_shared_fun() == Cast<JSFunction>(result->reject())->shared()");
        let _cmp = CmpEQImpl_7a1b(
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate)).op_deref(),
            JSFunction::shared(
                Cast_JSFunction_JSAny_Tagged(
                    PromiseCapability::resolve(result.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == Cast<JSFunction>(result->resolve())->shared()");
        let mut callbacks: [Handle_JSFunction; 2] = [
            handle_JSFunction(
                Cast_JSFunction_JSAny_Tagged(
                    PromiseCapability::resolve(result.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            handle_JSFunction(
                Cast_JSFunction_JSAny_Tagged(
                    PromiseCapability::reject(result.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        ];
        for callback in rt::each_in(&raw mut callbacks) {
            let callback_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                Cast_Context_Context_Tagged(
                    JSFunction::context((*callback).op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let _cmp = CmpEQImpl_aa9c(
                Isolate::root(isolate, root_index::kEmptyScopeInfo),
                Context::scope_info(callback_context.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == callback_context->scope_info()");
            let _cmp = CmpEQImpl_c160(
                Isolate::native_context(isolate).op_deref(),
                Context::native_context(callback_context.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"*isolate->native_context() == callback_context->native_context()");
            let _cmp = CmpEQImpl_db9f(
                PromiseBuiltins::kPromiseContextLength,
                Context::length(callback_context.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"PromiseBuiltins::kPromiseContextLength == callback_context->length()");
            let _cmp = CmpEQImpl_ca60(
                Context::GetNoCell(
                    callback_context.op_arrow().op_arrow().op_arrow(),
                    PromiseBuiltins::kPromiseIfNotResolvedSlot as i32,
                ),
                PromiseCapability::promise(result.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"callback_context->GetNoCell( PromiseBuiltins::kPromiseIfNotResolvedSlot) == result->promise()"
            );
        }
    }
    {
        let kNumParams: i32 = 1;
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester_2 = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(PromiseBuiltinsAssembler);
        PromiseBuiltinsAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m_2 = rt::guard(&raw mut m);
        let context = CodeAssembler::GetJSContextParameter(&raw mut m.base.base_CodeAssembler);
        let constructor = CodeAssembler::Parameter_Object(
            &raw mut m.base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ed77.p() }),
        );
        let debug_event = TNode_True::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut m.base));
        let capability = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_True(
            &raw mut m.base.base_CodeAssembler,
            builtin::NewPromiseCapability,
            TNode_Object::new_Context(context),
            constructor,
            debug_event,
        );
        CodeAssembler::Return_TNode_Object(&raw mut m.base.base_CodeAssembler, capability);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let _ft_2 = rt::guard(&raw mut ft);
        let constructor_fn = Cast_JSFunction_Object_Handle(Utils::OpenHandle_Data_ptr(Local_Value::op_deref(&CompileRun(c"(function FakePromise(executor) {  var self = this;  function resolve(value) { self.resolvedValue = value; }  function reject(reason) { self.rejectedReason = reason; }  executor(resolve, reject);})".as_ptr())) as *const Data, false), SourceLocation::CurrentIfDebug());
        let result_obj = DirectHandle_Object::new_Object(
            FunctionTester::Call_Handle_JSFunction(&raw mut ft, constructor_fn).ToHandleChecked(),
        );
        rt::check!(IsPromiseCapability(result_obj.op_deref()), V8_Fatal, c"IsPromiseCapability(*result_obj)");
        let result = Cast_5edc(result_obj, SourceLocation::CurrentIfDebug());
        rt::check!(
            IsJSObject_Tagged_HeapObject(PromiseCapability::promise(result.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsJSObject(result->promise())"
        );
        let promise = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_5e9d(
                PromiseCapability::promise(result.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let _cmp = CmpEQImpl_cfbb(
            JSFunction::prototype_or_initial_map(constructor_fn.op_arrow().op_arrow(), kAcquireLoad),
            HeapObject::map(&raw const (*promise.op_arrow().op_arrow().op_arrow()).base.base),
        );
        rt::check!(_cmp, V8_Fatal, c"constructor_fn->prototype_or_initial_map(kAcquireLoad) == promise->map()");
        rt::check!(
            IsJSFunction(PromiseCapability::resolve(result.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->resolve())"
        );
        rt::check!(
            IsJSFunction(PromiseCapability::reject(result.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->reject())"
        );
        let resolved_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"resolvedStr".as_ptr(),
            allocation_type::kYoung,
        ));
        let rejected_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"rejectedStr".as_ptr(),
            allocation_type::kYoung,
        ));
        let mut argv1: [DirectHandle_Object; 1] = [DirectHandle_Object::new_String__DirectHandle_String_(resolved_str)];
        let mut ret_ = DirectHandle_Object::new_Object(
            Execution::Call(
                isolate,
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    PromiseCapability::resolve(result.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut argv1)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .ToHandleChecked(),
        );
        let prop1 = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(promise),
                c"resolvedValue".as_ptr(),
            )
            .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_55b2(resolved_str.op_deref(), prop1.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*resolved_str == *prop1");
        let mut argv2: [DirectHandle_Object; 1] = [DirectHandle_Object::new_String__DirectHandle_String_(rejected_str)];
        ret_ = DirectHandle_Object::new_Object(
            Execution::Call(
                isolate,
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    PromiseCapability::reject(result.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut argv2)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .ToHandleChecked(),
        );
        let prop2 = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(promise),
                c"rejectedReason".as_ptr(),
            )
            .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_55b2(rejected_str.op_deref(), prop2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*rejected_str == *prop2");
    }
}

pub static register_test_NewPromiseCapability: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NewPromiseCapability() {
    CcTest::ctor(
        register_test_NewPromiseCapability.p(),
        Some(TestNewPromiseCapability),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewPromiseCapability".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NewPromiseCapability.p());
}

pub unsafe fn TestDirectMemoryTest8BitWord32Immediate() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut buffer: [i8; 8] = [1, 2, 4, 8, 17, 33, 65, 127];
    let element_count: i32 = 8;
    let mut bad = rt::room!(CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(&raw mut bad, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(&raw mut bad);
    let buffer_node = CodeAssembler::PointerConstant(&raw mut m.base_CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::LoadBufferData_Uint8T(&raw mut m, buffer_node, i as i32);
            let masked = TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                &raw mut m.base_CodeAssembler,
                TNode_Int32T::new_Uint8T(loaded),
                CodeAssembler::Int32Constant(
                    &raw mut m.base_CodeAssembler,
                    *(&raw mut buffer as *mut i8).add(j) as i32,
                ),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(&raw mut m, &raw mut bad);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(1, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
    rt::check!(_cmp, V8_Fatal, c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static register_test_DirectMemoryTest8BitWord32Immediate: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DirectMemoryTest8BitWord32Immediate() {
    CcTest::ctor(
        register_test_DirectMemoryTest8BitWord32Immediate.p(),
        Some(TestDirectMemoryTest8BitWord32Immediate),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest8BitWord32Immediate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DirectMemoryTest8BitWord32Immediate.p());
}

pub unsafe fn TestDirectMemoryTest16BitWord32Immediate() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut buffer: [i16; 8] = [156, 2234, 4544, 8444, 1723, 3888, 658, 1278];
    let element_count: i32 = 8;
    let mut bad = rt::room!(CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(&raw mut bad, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(&raw mut bad);
    let buffer_node = CodeAssembler::PointerConstant(&raw mut m.base_CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::LoadBufferData_Uint16T(
                &raw mut m,
                buffer_node,
                i.wrapping_mul(size_of::<i16>()) as i32,
            );
            let masked = TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                &raw mut m.base_CodeAssembler,
                TNode_Int32T::new_Uint16T(loaded),
                CodeAssembler::Int32Constant(
                    &raw mut m.base_CodeAssembler,
                    *(&raw mut buffer as *mut i16).add(j) as i32,
                ),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(&raw mut m, &raw mut bad);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(1, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
    rt::check!(_cmp, V8_Fatal, c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static register_test_DirectMemoryTest16BitWord32Immediate: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DirectMemoryTest16BitWord32Immediate() {
    CcTest::ctor(
        register_test_DirectMemoryTest16BitWord32Immediate.p(),
        Some(TestDirectMemoryTest16BitWord32Immediate),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest16BitWord32Immediate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DirectMemoryTest16BitWord32Immediate.p());
}

pub unsafe fn TestDirectMemoryTest8BitWord32() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut buffer: [i8; 10] = [1, 2, 4, 8, 17, 33, 65, 127, 67, 38];
    let element_count: i32 = 10;
    let mut bad = rt::room!(CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(&raw mut bad, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(&raw mut bad);
    let mut constants: [TNode_Uint32T; 10] = {
        rt::large!(v_1, [TNode_Uint32T; 10]);
        rt::construct_array(v_1 as *mut TNode_Uint32T, 10usize, |e_2| *e_2 = TNode_Uint32T::new());
        *v_1
    };
    let buffer_node = CodeAssembler::PointerConstant(&raw mut m.base_CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        *(&raw mut constants as *mut TNode_Uint32T).add(i) =
            TNode_Uint32T::new_Uint8T(CodeStubAssembler::LoadBufferData_Uint8T(&raw mut m, buffer_node, i as i32));
    }
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::LoadBufferData_Uint8T(&raw mut m, buffer_node, i as i32);
            let mut masked = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut m.base_CodeAssembler,
                TNode_Uint32T::new_Uint8T(loaded),
                *(&raw mut constants as *mut TNode_Uint32T).add(j),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
            masked = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut m.base_CodeAssembler,
                *(&raw mut constants as *mut TNode_Uint32T).add(i),
                *(&raw mut constants as *mut TNode_Uint32T).add(j),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(&raw mut m, &raw mut bad);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(1, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
    rt::check!(_cmp, V8_Fatal, c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static register_test_DirectMemoryTest8BitWord32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DirectMemoryTest8BitWord32() {
    CcTest::ctor(
        register_test_DirectMemoryTest8BitWord32.p(),
        Some(TestDirectMemoryTest8BitWord32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest8BitWord32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DirectMemoryTest8BitWord32.p());
}

pub unsafe fn TestDirectMemoryTest16BitWord32() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut buffer: [i16; 10] = [1, 2, 4, 8, 12345, 33, 65, 255, 67, 3823];
    let element_count: i32 = 10;
    let mut bad = rt::room!(CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(&raw mut bad, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(&raw mut bad);
    let mut constants: [TNode_Uint32T; 10] = {
        rt::large!(v_1, [TNode_Uint32T; 10]);
        rt::construct_array(v_1 as *mut TNode_Uint32T, 10usize, |e_2| *e_2 = TNode_Uint32T::new());
        *v_1
    };
    let buffer_node1 =
        CodeAssembler::PointerConstant(&raw mut m.base_CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        *(&raw mut constants as *mut TNode_Uint32T).add(i) =
            TNode_Uint32T::new_Uint16T(CodeStubAssembler::LoadBufferData_Uint16T(
                &raw mut m,
                buffer_node1,
                i.wrapping_mul(size_of::<i16>()) as i32,
            ));
    }
    let buffer_node2 =
        CodeAssembler::PointerConstant(&raw mut m.base_CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let mut loaded = CodeStubAssembler::LoadBufferData_Uint16T(
                &raw mut m,
                buffer_node1,
                i.wrapping_mul(size_of::<i16>()) as i32,
            );
            let mut masked = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut m.base_CodeAssembler,
                TNode_Uint32T::new_Uint16T(loaded),
                *(&raw mut constants as *mut TNode_Uint32T).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
            // Force a memory access relative to a high-number register.
            loaded = CodeStubAssembler::LoadBufferData_Uint16T(
                &raw mut m,
                buffer_node2,
                i.wrapping_mul(size_of::<i16>()) as i32,
            );
            masked = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut m.base_CodeAssembler,
                TNode_Uint32T::new_Uint16T(loaded),
                *(&raw mut constants as *mut TNode_Uint32T).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
            masked = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut m.base_CodeAssembler,
                *(&raw mut constants as *mut TNode_Uint32T).add(i),
                *(&raw mut constants as *mut TNode_Uint32T).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    &raw mut m.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                        &raw mut m.base_CodeAssembler,
                        masked,
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, 0)),
                    )),
                    &raw mut bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(&raw mut m, &raw mut bad);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(1, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
    rt::check!(_cmp, V8_Fatal, c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static register_test_DirectMemoryTest16BitWord32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DirectMemoryTest16BitWord32() {
    CcTest::ctor(
        register_test_DirectMemoryTest16BitWord32.p(),
        Some(TestDirectMemoryTest16BitWord32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest16BitWord32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DirectMemoryTest16BitWord32.p());
}

pub unsafe fn TestLoadJSArrayElementsMap() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let context = CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut m, context);
        let mut kind = CodeStubAssembler::SmiToInt32(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba70d.p() }),
            ),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Map(CodeStubAssembler::LoadJSArrayElementsMap_TNode_Int32T(
                &raw mut m,
                kind,
                native_context,
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut kind: i32 = 0;
    while kind <= HOLEY_DOUBLE_ELEMENTS as i32 {
        let csa_result =
            FunctionTester::CallChecked_Map_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(kind), isolate));
        let elements_kind = kind as ElementsKind;
        let result = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::GetInitialJSArrayMap(
                Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context,
                elements_kind,
            ),
            isolate,
        );
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(csa_result.op_deref(), result.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*csa_result == *result");
        kind = kind.wrapping_add(1);
    }
}

pub static register_test_LoadJSArrayElementsMap: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LoadJSArrayElementsMap() {
    CcTest::ctor(
        register_test_LoadJSArrayElementsMap.p(),
        Some(TestLoadJSArrayElementsMap),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"LoadJSArrayElementsMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_LoadJSArrayElementsMap.p());
}

pub unsafe fn TestIsWhiteSpaceOrLineTerminator() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsWhiteSpaceOrLineTerminator(
                &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler::UncheckedCast_Uint16T_Int32T(
                    &raw mut m.base_CodeAssembler,
                    CodeStubAssembler::SmiToInt32(
                        &raw mut m,
                        CodeAssembler::Parameter_Smi(
                            &raw mut m.base_CodeAssembler,
                            1,
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_27baa.p(),
                            }),
                        ),
                    ),
                ),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut m)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut m)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut true_value = FunctionTester::true_value(&raw mut ft);
    let mut false_value = FunctionTester::false_value(&raw mut ft);
    for c in 0..0xFFFFu16 {
        let expected_value = DirectHandle_Object::new_Object(*if IsWhiteSpaceOrLineTerminator(c as u32) {
            &raw mut true_value
        } else {
            &raw mut false_value
        });
        FunctionTester::CheckCall_DirectHandle_Object_Handle_Object(
            &raw mut ft,
            expected_value,
            Handle_Object::new_Smi(handle_Smi(Smi::FromInt(c as i32), isolate)),
        );
    }
}

pub static register_test_IsWhiteSpaceOrLineTerminator: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsWhiteSpaceOrLineTerminator() {
    CcTest::ctor(
        register_test_IsWhiteSpaceOrLineTerminator.p(),
        Some(TestIsWhiteSpaceOrLineTerminator),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsWhiteSpaceOrLineTerminator".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsWhiteSpaceOrLineTerminator.p());
}

pub unsafe fn TestBranchIfNumberRelationalComparison() {
    let isolate = CcTest::InitIsolateOnce();
    let f = Isolate::factory(isolate);
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut return_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_true,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(&raw mut return_true);
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_false,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(&raw mut return_false);
        CodeStubAssembler::BranchIfNumberRelationalComparison(
            &raw mut m,
            operation::kGreaterThanOrEqual,
            CodeAssembler::Parameter_Number(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e84b.p() }),
            ),
            CodeAssembler::Parameter_Number(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_faac2.p() }),
            ),
            &raw mut return_true,
            &raw mut return_false,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base_CodeAssembler, false)),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::CheckTrue(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 0.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 0.0)),
    );
    FunctionTester::CheckTrue(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 1.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 0.0)),
    );
    FunctionTester::CheckTrue(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 1.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 1.0)),
    );
    FunctionTester::CheckFalse(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 0.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 1.0)),
    );
    FunctionTester::CheckFalse(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, 0.0)),
    );
    FunctionTester::CheckTrue(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.0)),
    );
    FunctionTester::CheckTrue(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.5)),
    );
    FunctionTester::CheckFalse(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.5)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.0)),
    );
    FunctionTester::CheckTrue(
        &raw mut ft,
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.5)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(f as *mut FactoryBase_Factory, -1.5)),
    );
}

pub static register_test_BranchIfNumberRelationalComparison: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BranchIfNumberRelationalComparison() {
    CcTest::ctor(
        register_test_BranchIfNumberRelationalComparison.p(),
        Some(TestBranchIfNumberRelationalComparison),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BranchIfNumberRelationalComparison".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BranchIfNumberRelationalComparison.p());
}

pub unsafe fn TestIsNumberArrayIndex() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let number = CodeAssembler::Parameter_Number(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_543b9.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut m,
                CodeAssembler::UncheckedCast_Int32T_BoolT(
                    &raw mut m.base_CodeAssembler,
                    CodeStubAssembler::IsNumberArrayIndex(&raw mut m, number),
                ),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut indices: [f64; 26] = [
        Smi::kMinValue as f64,
        -11.0,
        -1.0,
        0.0,
        1.0,
        2.0,
        Smi::kMaxValue as f64,
        -11.0,
        -11.1,
        -2.0,
        -1.0,
        -0.0,
        0.0,
        0.00001,
        0.1,
        1.0,
        2.0,
        Smi::kMinValue as f64 - 1.0,
        Smi::kMinValue as f64 + 1.0,
        Smi::kMinValue as f64 + 1.2,
        kMaxInt as f64 + 1.2,
        kMaxInt as f64 - 10.0,
        kMaxInt as f64 - 1.0,
        kMaxInt as f64,
        kMaxInt as f64 + 1.0,
        kMaxInt as f64 + 10.0,
    ];
    let mut i: usize = 0;
    while i < size_of::<[i8; 26]>() {
        let index = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            *(&raw mut indices as *mut f64).add(i),
        ));
        let mut array_index: u32 = 0;
        let _cmp = CmpEQImpl_bool_bool(
            Object::ToArrayIndex(index.op_deref(), &raw mut array_index),
            FunctionTester::CallChecked_Smi_Handle_Object(&raw mut ft, index).op_deref().value() == 1,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"Object::ToArrayIndex(*index, &array_index) == ((*ft.CallChecked<Smi>(index)).value() == 1)"
        );
        i = i.wrapping_add(1);
    }
}

pub static register_test_IsNumberArrayIndex: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsNumberArrayIndex() {
    CcTest::ctor(
        register_test_IsNumberArrayIndex.p(),
        Some(TestIsNumberArrayIndex),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsNumberArrayIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsNumberArrayIndex.p());
}

pub unsafe fn TestNumberMinMax() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester_min = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester_min, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_min = rt::guard(&raw mut asm_tester_min);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester_min));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::NumberMin(
                &raw mut m,
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8482b.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36458.p() }),
                ),
            )),
        );
    }
    let mut ft_min = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft_min,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester_min)),
        kNumParams,
    );
    let _ft_min = rt::guard(&raw mut ft_min);
    let mut asm_tester_max = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester_max, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_max = rt::guard(&raw mut asm_tester_max);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester_max));
        let _m_2 = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::NumberMax(
                &raw mut m,
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23d9a.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_18657.p() }),
                ),
            )),
        );
    }
    let mut ft_max = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft_max,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester_max)),
        kNumParams,
    );
    let _ft_max = rt::guard(&raw mut ft_max);
    // Test smi values.
    let smi_1 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    let smi_2 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    let smi_5 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(5), isolate);
    let _cmp = CmpEQImpl_i32_i32(
        FunctionTester::CallChecked_Smi_Handle_Smi_Handle_Smi(&raw mut ft_min, smi_1, smi_2).op_deref().value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_min.CallChecked<Smi>(smi_1, smi_2)).value() == 1");
    let _cmp = CmpEQImpl_i32_i32(
        FunctionTester::CallChecked_Smi_Handle_Smi_Handle_Smi(&raw mut ft_min, smi_2, smi_1).op_deref().value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_min.CallChecked<Smi>(smi_2, smi_1)).value() == 1");
    let _cmp = CmpEQImpl_i32_i32(
        FunctionTester::CallChecked_Smi_Handle_Smi_Handle_Smi(&raw mut ft_max, smi_1, smi_2).op_deref().value(),
        2,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_max.CallChecked<Smi>(smi_1, smi_2)).value() == 2");
    let _cmp = CmpEQImpl_i32_i32(
        FunctionTester::CallChecked_Smi_Handle_Smi_Handle_Smi(&raw mut ft_max, smi_2, smi_1).op_deref().value(),
        2,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_max.CallChecked<Smi>(smi_2, smi_1)).value() == 2");
    // Test double values.
    let double_a = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2.5,
    ));
    let double_b = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        3.5,
    ));
    let nan = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        f64::NAN,
    ));
    let infinity = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        f64::INFINITY,
    ));
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_min, double_a, double_b)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_a, double_b)->value() == 2.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_min, double_b, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_b, double_a)->value() == 2.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_min, infinity, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(infinity, double_a)->value() == 2.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_min, double_a, infinity)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_a, infinity)->value() == 2.5");
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_min, nan, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_min.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_min, double_a, nan)
                .op_arrow()
                .op_arrow()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_min.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_max, double_a, double_b)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(double_a, double_b)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_max, double_b, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(double_b, double_a)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_max, infinity, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        f64::INFINITY,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"ft_max.CallChecked<HeapNumber>(infinity, double_a)->value() == std::numeric_limits<double>::infinity()"
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_max, double_a, infinity)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        f64::INFINITY,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"ft_max.CallChecked<HeapNumber>(double_a, infinity)->value() == std::numeric_limits<double>::infinity()"
    );
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_max, nan, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_max.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_max, double_a, nan)
                .op_arrow()
                .op_arrow()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_max.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(&raw mut ft_max, smi_1, double_b)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(smi_1, double_b)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(&raw mut ft_max, double_b, smi_1)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(double_b, smi_1)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(&raw mut ft_min, smi_5, double_b)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(smi_5, double_b)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(&raw mut ft_min, double_b, smi_5)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_b, smi_5)->value() == 3.5");
}

pub static register_test_NumberMinMax: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NumberMinMax() {
    CcTest::ctor(
        register_test_NumberMinMax.p(),
        Some(TestNumberMinMax),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberMinMax".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NumberMinMax.p());
}

pub unsafe fn TestNumberAddSub() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester_add = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester_add, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_add = rt::guard(&raw mut asm_tester_add);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester_add));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::NumberAdd(
                &raw mut m,
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_273ac.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_321d2.p() }),
                ),
            )),
        );
    }
    let mut ft_add = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft_add,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester_add)),
        kNumParams,
    );
    let _ft_add = rt::guard(&raw mut ft_add);
    let mut asm_tester_sub = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester_sub, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_sub = rt::guard(&raw mut asm_tester_sub);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester_sub));
        let _m_2 = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::NumberSub(
                &raw mut m,
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1defc.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    &raw mut m.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f1fa.p() }),
                ),
            )),
        );
    }
    let mut ft_sub = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft_sub,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester_sub)),
        kNumParams,
    );
    let _ft_sub = rt::guard(&raw mut ft_sub);
    // Test smi values.
    let smi_1 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    let smi_2 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    let _cmp = CmpEQImpl_i32_i32(
        FunctionTester::CallChecked_Smi_Handle_Smi_Handle_Smi(&raw mut ft_add, smi_1, smi_2).op_deref().value(),
        3,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_add.CallChecked<Smi>(smi_1, smi_2)).value() == 3");
    let _cmp = CmpEQImpl_i32_i32(
        FunctionTester::CallChecked_Smi_Handle_Smi_Handle_Smi(&raw mut ft_sub, smi_2, smi_1).op_deref().value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_sub.CallChecked<Smi>(smi_2, smi_1)).value() == 1");
    // Test double values.
    let double_a = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        2.5,
    ));
    let double_b = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        3.0,
    ));
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_add, double_a, double_b)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        5.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_add.CallChecked<HeapNumber>(double_a, double_b)->value() == 5.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(&raw mut ft_sub, double_a, double_b)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        -0.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_sub.CallChecked<HeapNumber>(double_a, double_b)->value() == -.5");
    // Test overflow.
    let smi_max = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(Smi::kMaxValue), isolate);
    let smi_min = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(Smi::kMinValue), isolate);
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_Handle_Smi_Handle_Smi(&raw mut ft_add, smi_max, smi_1)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        Smi::kMaxValue as f64 + 1.0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"ft_add.CallChecked<HeapNumber>(smi_max, smi_1)->value() == static_cast<double>(Smi::kMaxValue) + 1"
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_Handle_Smi_Handle_Smi(&raw mut ft_sub, smi_min, smi_1)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        Smi::kMinValue as f64 - 1.0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"ft_sub.CallChecked<HeapNumber>(smi_min, smi_1)->value() == static_cast<double>(Smi::kMinValue) - 1"
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(&raw mut ft_add, smi_1, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_add.CallChecked<HeapNumber>(smi_1, double_a)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(&raw mut ft_add, double_a, smi_1)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_add.CallChecked<HeapNumber>(double_a, smi_1)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(&raw mut ft_sub, smi_1, double_a)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        -1.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_sub.CallChecked<HeapNumber>(smi_1, double_a)->value() == -1.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(&raw mut ft_sub, double_a, smi_1)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        ),
        1.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_sub.CallChecked<HeapNumber>(double_a, smi_1)->value() == 1.5");
}

pub static register_test_NumberAddSub: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NumberAddSub() {
    CcTest::ctor(
        register_test_NumberAddSub.p(),
        Some(TestNumberAddSub),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberAddSub".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NumberAddSub.p());
}

pub unsafe fn TestCloneEmptyFixedArray() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::CloneFixedArray(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1c07.p() }),
                ),
                Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArraysDontCopyCOW,
                ),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        0,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == result->length().value()");
    let _cmp = CmpEQImpl_f7ec(
        FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        result,
    );
    rt::check!(_cmp, V8_Fatal, c"*(isolate->factory()->empty_fixed_array()) == result");
}

pub static register_test_CloneEmptyFixedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CloneEmptyFixedArray() {
    CcTest::ctor(
        register_test_CloneEmptyFixedArray.p(),
        Some(TestCloneEmptyFixedArray),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CloneEmptyFixedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CloneEmptyFixedArray.p());
}

pub unsafe fn TestCloneFixedArray() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::CloneFixedArray(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d609.p() }),
                ),
                Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArraysDontCopyCOW,
                ),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        5,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"5u == result->length().value()");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0
        )),
        V8_Fatal,
        c"IsTheHole(result->get(0))"
    );
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 1),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(1)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            2
        )),
        V8_Fatal,
        c"IsTheHole(result->get(2))"
    );
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            3
        )),
        V8_Fatal,
        c"IsTheHole(result->get(3))"
    );
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            4
        )),
        V8_Fatal,
        c"IsTheHole(result->get(4))"
    );
}

pub static register_test_CloneFixedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CloneFixedArray() {
    CcTest::ctor(
        register_test_CloneFixedArray.p(),
        Some(TestCloneFixedArray),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CloneFixedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CloneFixedArray.p());
}

pub unsafe fn TestCloneFixedArrayCOW() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::CloneFixedArray(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34d3e.p() }),
                ),
                Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArraysDontCopyCOW,
                ),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    HeapObject::set_map(
        &raw mut (*source.op_arrow().op_arrow()).base.base.base,
        isolate,
        Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map()),
    );
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_f7ec(source.op_deref(), result);
    rt::check!(_cmp, V8_Fatal, c"*source == result");
}

pub static register_test_CloneFixedArrayCOW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CloneFixedArrayCOW() {
    CcTest::ctor(
        register_test_CloneFixedArrayCOW.p(),
        Some(TestCloneFixedArrayCOW),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CloneFixedArrayCOW".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CloneFixedArrayCOW.p());
}

pub unsafe fn TestExtractFixedArrayCOWForceCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut flags = Flags_ExtractFixedArrayFlag_i32::new();
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        let constant =
            optional_TNode_Smi::new_TNode_Smi_0(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0));
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::ExtractFixedArray_Smi(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4502a.p() }),
                ),
                constant,
                optional_TNode_Smi::new_nullopt_t(nullopt),
                optional_TNode_Smi::new_nullopt_t(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                optional_TNode_Int32T::new(nullopt),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    HeapObject::set_map(
        &raw mut (*source.op_arrow().op_arrow()).base.base.base,
        isolate,
        Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map()),
    );
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpNEImpl_0ad5(source.op_deref(), result);
    rt::check!(_cmp, V8_Fatal, c"*source != result");
    let _cmp = CmpEQImpl_u32_u32(
        5,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"5u == result->length().value()");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0
        )),
        V8_Fatal,
        c"IsTheHole(result->get(0))"
    );
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 1),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(1)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            2
        )),
        V8_Fatal,
        c"IsTheHole(result->get(2))"
    );
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            3
        )),
        V8_Fatal,
        c"IsTheHole(result->get(3))"
    );
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            4
        )),
        V8_Fatal,
        c"IsTheHole(result->get(4))"
    );
}

pub static register_test_ExtractFixedArrayCOWForceCopy: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtractFixedArrayCOWForceCopy() {
    CcTest::ctor(
        register_test_ExtractFixedArrayCOWForceCopy.p(),
        Some(TestExtractFixedArrayCOWForceCopy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArrayCOWForceCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ExtractFixedArrayCOWForceCopy.p());
}

pub unsafe fn TestExtractFixedArraySimple() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut flags = Flags_ExtractFixedArrayFlag_i32::new();
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kDontCopyCOW,
        );
        let p1_untagged = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4b67.p() }),
            ),
        ));
        let p2_untagged = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                3,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fb26.p() }),
            ),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdf5c.p() }),
                ),
                p1_untagged,
                p2_untagged,
                optional_TNode_IntPtrT::new(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                optional_TNode_Int32T::new(nullopt),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle_Object::new_Object(
        FunctionTester::Call_7796(
            &raw mut ft,
            source,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        )
        .ToHandleChecked(),
    );
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 0),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            1
        )),
        V8_Fatal,
        c"IsTheHole(result->get(1))"
    );
}

pub static register_test_ExtractFixedArraySimple: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtractFixedArraySimple() {
    CcTest::ctor(
        register_test_ExtractFixedArraySimple.p(),
        Some(TestExtractFixedArraySimple),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimple".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ExtractFixedArraySimple.p());
}

pub unsafe fn TestExtractFixedArraySimpleSmiConstant() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut flags = Flags_ExtractFixedArrayFlag_i32::new();
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kDontCopyCOW,
        );
        let constant_1 =
            optional_TNode_Smi::new_TNode_Smi_0(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 1));
        let constant_2 =
            optional_TNode_Smi::new_TNode_Smi_0(CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 2));
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::ExtractFixedArray_Smi(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a291.p() }),
                ),
                constant_1,
                constant_2,
                optional_TNode_Smi::new_nullopt_t(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                optional_TNode_Int32T::new(nullopt),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 0),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            1
        )),
        V8_Fatal,
        c"IsTheHole(result->get(1))"
    );
}

pub static register_test_ExtractFixedArraySimpleSmiConstant: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtractFixedArraySimpleSmiConstant() {
    CcTest::ctor(
        register_test_ExtractFixedArraySimpleSmiConstant.p(),
        Some(TestExtractFixedArraySimpleSmiConstant),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleSmiConstant".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ExtractFixedArraySimpleSmiConstant.p());
}

pub unsafe fn TestExtractFixedArraySimpleIntPtrConstant() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut flags = Flags_ExtractFixedArrayFlag_i32::new();
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        Flags_ExtractFixedArrayFlag_i32::op_or_assign(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kDontCopyCOW,
        );
        let constant_1 = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeAssembler::IntPtrConstant(
            &raw mut m.base_CodeAssembler,
            1,
        ));
        let constant_2 = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeAssembler::IntPtrConstant(
            &raw mut m.base_CodeAssembler,
            2,
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f758b.p() }),
                ),
                constant_1,
                constant_2,
                optional_TNode_IntPtrT::new(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                optional_TNode_Int32T::new(nullopt),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 0),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            1
        )),
        V8_Fatal,
        c"IsTheHole(result->get(1))"
    );
}

pub static register_test_ExtractFixedArraySimpleIntPtrConstant: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtractFixedArraySimpleIntPtrConstant() {
    CcTest::ctor(
        register_test_ExtractFixedArraySimpleIntPtrConstant.p(),
        Some(TestExtractFixedArraySimpleIntPtrConstant),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleIntPtrConstant".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ExtractFixedArraySimpleIntPtrConstant.p());
}

pub unsafe fn TestExtractFixedArraySimpleIntPtrConstantNoDoubles() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let constant_1 = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeAssembler::IntPtrConstant(
            &raw mut m.base_CodeAssembler,
            1,
        ));
        let constant_2 = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeAssembler::IntPtrConstant(
            &raw mut m.base_CodeAssembler,
            2,
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1b13.p() }),
                ),
                constant_1,
                constant_2,
                optional_TNode_IntPtrT::new(nullopt),
                Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(
                    code_stub_assembler_extract_fixed_array_flag::kFixedArrays,
                ),
                std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                optional_TNode_Int32T::new(nullopt),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    let result_raw =
        DirectHandle_Object::new_Object(FunctionTester::Call_Handle_FixedArray(&raw mut ft, source).ToHandleChecked());
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 0),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            1
        )),
        V8_Fatal,
        c"IsTheHole(result->get(1))"
    );
}

pub static register_test_ExtractFixedArraySimpleIntPtrConstantNoDoubles: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtractFixedArraySimpleIntPtrConstantNoDoubles() {
    CcTest::ctor(
        register_test_ExtractFixedArraySimpleIntPtrConstantNoDoubles.p(),
        Some(TestExtractFixedArraySimpleIntPtrConstantNoDoubles),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleIntPtrConstantNoDoubles".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ExtractFixedArraySimpleIntPtrConstantNoDoubles.p());
}

pub unsafe fn TestExtractFixedArraySimpleIntPtrParameters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let p1_untagged = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8d4c.p() }),
            ),
        ));
        let p2_untagged = optional_TNode_IntPtrT::new_TNode_IntPtrT_0(CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                3,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45bee.p() }),
            ),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                &raw mut m,
                CodeAssembler::Parameter_FixedArrayBase(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3487.p() }),
                ),
                p1_untagged,
                p2_untagged,
                optional_TNode_IntPtrT::new(nullopt),
                Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
                ),
                std::ptr::null_mut::<TypedCodeAssemblerVariable_BoolT>(),
                optional_TNode_Int32T::new(nullopt),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let source = FactoryBase_Factory::NewFixedArrayWithHoles(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        5,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        source.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle_Object::new_Object(
        FunctionTester::Call_7796(
            &raw mut ft,
            source,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        )
        .ToHandleChecked(),
    );
    let result = Cast_FixedArray_Object_Tagged(result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(&raw const (*result.op_arrow()).base.base)),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(result.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 0),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(TaggedArrayBase_FixedArray_Object::get(
            result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            1
        )),
        V8_Fatal,
        c"IsTheHole(result->get(1))"
    );
    let source_double = Cast_FixedDoubleArray_19de(
        FactoryBase_Factory::NewFixedDoubleArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            5,
            allocation_type::kYoung,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    FixedDoubleArray::set(source_double.op_arrow().op_arrow(), 0, 1e01);
    FixedDoubleArray::set(source_double.op_arrow().op_arrow(), 1, 11.0);
    FixedDoubleArray::set(source_double.op_arrow().op_arrow(), 2, 12.0);
    FixedDoubleArray::set(source_double.op_arrow().op_arrow(), 3, 13.0);
    FixedDoubleArray::set(source_double.op_arrow().op_arrow(), 4, 14.0);
    let double_result_raw = DirectHandle_Object::new_Object(
        FunctionTester::Call_3d53(
            &raw mut ft,
            source_double,
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
            Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        )
        .ToHandleChecked(),
    );
    let double_result =
        Cast_FixedDoubleArray_Object_Tagged(double_result_raw.op_deref(), SourceLocation::CurrentIfDebug());
    let _cmp = CmpEQImpl_u32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*double_result.op_arrow()).base.base,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == double_result->length().value()");
    let _cmp = CmpEQImpl_f64_i32(FixedDoubleArray::get_scalar(double_result.op_arrow(), 0), 11);
    rt::check!(_cmp, V8_Fatal, c"double_result->get_scalar(0) == 11");
    let _cmp = CmpEQImpl_f64_i32(FixedDoubleArray::get_scalar(double_result.op_arrow(), 1), 12);
    rt::check!(_cmp, V8_Fatal, c"double_result->get_scalar(1) == 12");
}

pub static register_test_ExtractFixedArraySimpleIntPtrParameters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtractFixedArraySimpleIntPtrParameters() {
    CcTest::ctor(
        register_test_ExtractFixedArraySimpleIntPtrParameters.p(),
        Some(TestExtractFixedArraySimpleIntPtrParameters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleIntPtrParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ExtractFixedArraySimpleIntPtrParameters.p());
}

pub unsafe fn TestSingleInputPhiElimination() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let mut temp1 = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut temp1, &raw mut m as *mut CodeAssembler);
        let _temp1 = rt::guard(&raw mut temp1);
        let mut temp2 = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut temp2, &raw mut m as *mut CodeAssembler);
        let _temp2 = rt::guard(&raw mut temp2);
        let mut temp_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut temp_label,
            &raw mut m as *mut CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut temp1 as *mut CodeAssemblerVariable, &raw mut temp2 as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _temp_label = rt::guard(&raw mut temp_label);
        let mut end_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut end_label,
            &raw mut m as *mut CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut temp1 as *mut CodeAssemblerVariable, &raw mut temp2 as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end_label = rt::guard(&raw mut end_label);
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut temp1,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fb4dd.p() }),
            ),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut temp2,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ed4b4.p() }),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m,
                TNode_0ae0::new_Object(CodeAssembler::Parameter_Object(
                    &raw mut m.base_CodeAssembler,
                    0,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d83c6.p() }),
                )),
                TNode_0ae0::new_Object(CodeAssembler::Parameter_Object(
                    &raw mut m.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b654.p() }),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afd8b.p() }),
            )),
            &raw mut end_label,
            &raw mut temp_label,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut temp_label);
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut temp1,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0491c.p() }),
            ),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut temp2,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee624.p() }),
            ),
        );
        CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut end_label);
        CodeStubAssembler::Bind(&raw mut m, &raw mut end_label);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::UncheckedCast_Object_Smi(
                &raw mut m.base_CodeAssembler,
                TypedCodeAssemblerVariable_Smi::value(&raw const temp1),
            ),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
}

pub static register_test_SingleInputPhiElimination: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SingleInputPhiElimination() {
    CcTest::ctor(
        register_test_SingleInputPhiElimination.p(),
        Some(TestSingleInputPhiElimination),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"SingleInputPhiElimination".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SingleInputPhiElimination.p());
}

pub unsafe fn TestIsDoubleElementsKind() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut ft_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut ft_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _ft_tester = rt::guard(&raw mut ft_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut ft_tester));
        let _m = rt::guard(&raw mut m);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut m,
                CodeAssembler::UncheckedCast_Int32T_BoolT(
                    &raw mut m.base_CodeAssembler,
                    CodeStubAssembler::IsDoubleElementsKind_TNode_Int32T(
                        &raw mut m,
                        CodeStubAssembler::SmiToInt32(
                            &raw mut m,
                            CodeAssembler::Parameter_Smi(
                                &raw mut m.base_CodeAssembler,
                                1,
                                SourceLocation::Current(source_location {
                                    __ptr_: __Cr_source_location___impl_value_e6954.p(),
                                }),
                            ),
                        ),
                    ),
                ),
            )),
        );
    }
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut ft_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(PACKED_DOUBLE_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(HOLEY_DOUBLE_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(HOLEY_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(PACKED_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(PACKED_SMI_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(PACKED_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(HOLEY_SMI_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    let _cmp = CmpEQImpl_i32_i32(
        Cast_Smi_Object_Handle(
            FunctionTester::Call_Handle_Smi(
                &raw mut ft,
                Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(DICTIONARY_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_deref()
        .value(),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(DICTIONARY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
}

pub static register_test_IsDoubleElementsKind: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsDoubleElementsKind() {
    CcTest::ctor(
        register_test_IsDoubleElementsKind.p(),
        Some(TestIsDoubleElementsKind),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsDoubleElementsKind".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IsDoubleElementsKind.p());
}

pub unsafe fn TestCallJumpBuiltin(mode: CallJumpMode, builtin_call_jump_mode: BuiltinCallJumpMode) {
    let isolate = CcTest::InitIsolateOnce();
    if builtin_call_jump_mode == builtin_call_jump_mode::kPCRelative
        && !Isolate::is_short_builtin_calls_enabled(isolate)
    {
        // PC-relative mode requires short builtin calls to be enabled.
        return;
    }
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let str_ = CodeAssembler::Parameter_String_(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9184e.p() }),
    );
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler);
    let index = CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 2);
    if mode == call_jump_mode::kCall {
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_TNode_String__TNode_Smi(
                &raw mut m.base_CodeAssembler,
                builtin::StringRepeat,
                TNode_Object::new_Context(context),
                str_,
                index,
            ),
        );
    } else {
        CodeAssembler::TailCallBuiltin_TNode_String__TNode_Smi(
            &raw mut m.base_CodeAssembler,
            builtin::StringRepeat,
            TNode_Object::new_Context(context),
            str_,
            index,
        );
    }
    let mut options = AssemblerOptions::Default_(isolate);
    options.builtin_call_jump_mode = builtin_call_jump_mode;
    options.isolate_independent_code = false;
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            &raw mut asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let result = FunctionTester::Call_Handle_String_(&raw mut ft, CcTest::MakeString(c"abcdef".as_ptr()));
    rt::check!(
        String_::Equals_Isolate_ptr(
            isolate,
            DirectHandle_String_::new_String_(CcTest::MakeString(c"abcdefabcdef".as_ptr())),
            DirectHandle_String_::new_String_(Cast_String__Object_Handle(
                result.ToHandleChecked(),
                SourceLocation::CurrentIfDebug()
            ))
        ),
        V8_Fatal,
        c"String::Equals(isolate, CcTest::MakeString(\"abcdefabcdef\"), Cast<String>(result.ToHandleChecked()))"
    );
}

pub unsafe fn TestTestCallBuiltinAbsolute() {
    TestCallJumpBuiltin(call_jump_mode::kCall, builtin_call_jump_mode::kAbsolute);
}

pub static register_test_TestCallBuiltinAbsolute: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCallBuiltinAbsolute() {
    CcTest::ctor(
        register_test_TestCallBuiltinAbsolute.p(),
        Some(TestTestCallBuiltinAbsolute),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestCallBuiltinAbsolute".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TestCallBuiltinAbsolute.p());
}

pub unsafe fn TestTestCallBuiltinPCRelative() {
    TestCallJumpBuiltin(call_jump_mode::kCall, builtin_call_jump_mode::kPCRelative);
}

pub static register_test_TestCallBuiltinPCRelative: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCallBuiltinPCRelative() {
    CcTest::ctor(
        register_test_TestCallBuiltinPCRelative.p(),
        Some(TestTestCallBuiltinPCRelative),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestCallBuiltinPCRelative".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TestCallBuiltinPCRelative.p());
}

pub unsafe fn TestTestCallBuiltinIndirect() {
    TestCallJumpBuiltin(call_jump_mode::kCall, builtin_call_jump_mode::kIndirect);
}

pub static register_test_TestCallBuiltinIndirect: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCallBuiltinIndirect() {
    CcTest::ctor(
        register_test_TestCallBuiltinIndirect.p(),
        Some(TestTestCallBuiltinIndirect),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestCallBuiltinIndirect".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TestCallBuiltinIndirect.p());
}

pub unsafe fn TestTestTailCallBuiltinAbsolute() {
    TestCallJumpBuiltin(call_jump_mode::kTailCall, builtin_call_jump_mode::kAbsolute);
}

pub static register_test_TestTailCallBuiltinAbsolute: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestTailCallBuiltinAbsolute() {
    CcTest::ctor(
        register_test_TestTailCallBuiltinAbsolute.p(),
        Some(TestTestTailCallBuiltinAbsolute),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestTailCallBuiltinAbsolute".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TestTailCallBuiltinAbsolute.p());
}

pub unsafe fn TestTestTailCallBuiltinPCRelative() {
    TestCallJumpBuiltin(call_jump_mode::kTailCall, builtin_call_jump_mode::kPCRelative);
}

pub static register_test_TestTailCallBuiltinPCRelative: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestTailCallBuiltinPCRelative() {
    CcTest::ctor(
        register_test_TestTailCallBuiltinPCRelative.p(),
        Some(TestTestTailCallBuiltinPCRelative),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestTailCallBuiltinPCRelative".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TestTailCallBuiltinPCRelative.p());
}

pub unsafe fn TestTestTailCallBuiltinIndirect() {
    TestCallJumpBuiltin(call_jump_mode::kTailCall, builtin_call_jump_mode::kIndirect);
}

pub static register_test_TestTailCallBuiltinIndirect: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestTailCallBuiltinIndirect() {
    CcTest::ctor(
        register_test_TestTailCallBuiltinIndirect.p(),
        Some(TestTestTailCallBuiltinIndirect),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestTailCallBuiltinIndirect".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TestTailCallBuiltinIndirect.p());
}

pub unsafe fn TestInstructionSchedulingCallerSavedRegisters() {
    // This is a regression test for v8:9775, where TF's instruction scheduler
    // incorrectly moved pure operations in between an ArchSaveCallerRegisters and
    // an ArchRestoreCallerRegisters instruction.
    let old_turbo_instruction_scheduling: bool = (*v8_flags.p()).turbo_instruction_scheduling.to_bool();
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_instruction_scheduling, true);
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let x = CodeStubAssembler::SmiUntag(
        &raw mut m,
        CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_11a08.p() }),
        ),
    );
    let y = TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
        &raw mut m.base_CodeAssembler,
        CodeAssembler::WordShr_TNode_IntPtrT(&raw mut m.base_CodeAssembler, x, 1),
        CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 1),
    ));
    let isolate_ptr =
        CodeAssembler::ExternalConstant(&raw mut m.base_CodeAssembler, ExternalReference::isolate_address());
    CodeAssembler::CallCFunctionWithCallerSavedRegisters_1fa9(
        &raw mut m.base_CodeAssembler,
        CodeAssembler::ExternalConstant(
            &raw mut m.base_CodeAssembler,
            ExternalReference::smi_lexicographic_compare_function(),
        )
        .to_Node_ptr(),
        MachineType::Int32(),
        save_fp_regs_mode::kSave,
        make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
        make_pair_MachineType_TNode_Smi(
            MachineType::TaggedSigned(),
            CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0),
        ),
        make_pair_MachineType_TNode_Smi(
            MachineType::TaggedSigned(),
            CodeAssembler::SmiConstant(&raw mut m.base_CodeAssembler, 0),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
            &raw mut m,
            CodeAssembler::Signed(
                &raw mut m.base_CodeAssembler,
                CodeAssembler::WordOr(&raw mut m.base_CodeAssembler, TNode_WordT::new_IntPtrT(x), y),
            ),
        )),
    );
    let options = AssemblerOptions::Default_(isolate);
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            &raw mut asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let input = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        8.0,
    ));
    let result =
        MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(FunctionTester::Call_Handle_Object(&raw mut ft, input));
    rt::check!(IsSmi_Tagged_Object(result.ToHandleChecked().op_deref()), V8_Fatal, c"IsSmi(*result.ToHandleChecked())");
    let _cmp = CmpEQImpl_f64_i32(Object::NumberValue_Tagged_Object(result.ToHandleChecked().op_deref()), 13);
    rt::check!(_cmp, V8_Fatal, c"Object::NumberValue(*result.ToHandleChecked()) == 13");
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_instruction_scheduling, old_turbo_instruction_scheduling);
}

pub static register_test_InstructionSchedulingCallerSavedRegisters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InstructionSchedulingCallerSavedRegisters() {
    CcTest::ctor(
        register_test_InstructionSchedulingCallerSavedRegisters.p(),
        Some(TestInstructionSchedulingCallerSavedRegisters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"InstructionSchedulingCallerSavedRegisters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_InstructionSchedulingCallerSavedRegisters.p());
}

pub unsafe fn TestWasmInt32ToHeapNumber() {
    let isolate = CcTest::InitIsolateOnce();
    let mut test_values: [i32; 7] = [1, 0, -1, kSmiMaxValue, kSmiMinValue, kSmiMaxValue + 1, kSmiMinValue - 1];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let kNumParams: i32 = 1;
    let mut i: usize = 0;
    while i < size_of::<[i8; 7]>() {
        {
            let test_value = *(&raw mut test_values as *mut i32).add(i);
            let mut asm_tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
            let _asm_tester = rt::guard(&raw mut asm_tester);
            let mut m = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
            let _m = rt::guard(&raw mut m);
            let arg = CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, test_value);
            let call_result = CodeAssembler::CallBuiltin_Object_TNode_Int32T(
                &raw mut m.base_CodeAssembler,
                builtin::WasmInt32ToHeapNumber,
                TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(&raw mut m)),
                arg,
            );
            CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, call_result);
            let mut ft = rt::room!(FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(
                &raw mut ft,
                DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
                kNumParams,
            );
            let _ft = rt::guard(&raw mut ft);
            let result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
            rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
            let expected = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                test_value as f64,
            ));
            rt::check!(
                Object::StrictEquals(result.op_deref(), expected.op_deref()),
                V8_Fatal,
                c"Object::StrictEquals(*result, *expected)"
            );
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_WasmInt32ToHeapNumber: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WasmInt32ToHeapNumber() {
    CcTest::ctor(
        register_test_WasmInt32ToHeapNumber.p(),
        Some(TestWasmInt32ToHeapNumber),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmInt32ToHeapNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WasmInt32ToHeapNumber.p());
}

pub unsafe fn NumberToInt32(number: DirectHandle_Object) -> i32 {
    if IsSmi_Tagged_Object(number.op_deref()) {
        return Smi::ToInt(number.op_deref());
    }
    if IsHeapNumber(number.op_deref()) {
        let num = HeapNumber::value(
            Cast_HeapNumber_Object_Tagged(number.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        return DoubleToInt32(num);
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn TestWasmTaggedNonSmiToInt32() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut test_values: [Handle_Object; 8] = [
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, -0.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, 1.5)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, -1.5)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            2.0 * kSmiMaxValue as f64,
        )),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            2.0 * kSmiMinValue as f64,
        )),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, f64::INFINITY)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            -f64::INFINITY,
        )),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, -f64::NAN)),
    ];
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler);
    let arg = CodeAssembler::Parameter_Object(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aae39.p() }),
    );
    let mut result: i32 = 0;
    let base: *mut Node =
        CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, &raw mut result as usize as isize).to_Node_ptr();
    let value: *mut Node = CodeAssembler::CallBuiltin_Object_TNode_Object(
        &raw mut m.base_CodeAssembler,
        builtin::WasmTaggedNonSmiToInt32,
        TNode_Object::new_Context(context),
        arg,
    )
    .to_Node_ptr();
    CodeAssembler::StoreNoWriteBarrier(&raw mut m.base_CodeAssembler, machine_representation::kWord32, base, value);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut i: usize = 0;
    while i < size_of::<[i8; 8]>() {
        let test_value = *(&raw mut test_values as *mut Handle_Object).add(i);
        FunctionTester::Call_Handle_Object(&raw mut ft, test_value);
        let expected = NumberToInt32(DirectHandle_Object::new_Object(test_value));
        let _cmp = CmpEQImpl_i32_i32(result, expected);
        rt::check!(_cmp, V8_Fatal, c"result == expected");
        i = i.wrapping_add(1);
    }
}

pub static register_test_WasmTaggedNonSmiToInt32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WasmTaggedNonSmiToInt32() {
    CcTest::ctor(
        register_test_WasmTaggedNonSmiToInt32.p(),
        Some(TestWasmTaggedNonSmiToInt32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmTaggedNonSmiToInt32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WasmTaggedNonSmiToInt32.p());
}

pub unsafe fn TestWasmFloat32ToNumber() {
    let isolate = CcTest::InitIsolateOnce();
    let mut test_values: [f32; 7] = [1.0, 0.0, -1.0, -0.0f64 as f32, 1.5f64 as f32, f32::NAN, f32::INFINITY];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let kNumParams: i32 = 1;
    let mut i: usize = 0;
    while i < size_of::<[i8; 7]>() {
        {
            let test_value = *(&raw mut test_values as *mut f32).add(i) as f64;
            let mut asm_tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
            let _asm_tester = rt::guard(&raw mut asm_tester);
            let mut m = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
            let _m = rt::guard(&raw mut m);
            let arg = CodeAssembler::Float32Constant(&raw mut m.base_CodeAssembler, test_value);
            let call_result = CodeAssembler::CallBuiltin_Object_TNode_Float32T(
                &raw mut m.base_CodeAssembler,
                builtin::WasmFloat32ToNumber,
                TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(&raw mut m)),
                arg,
            );
            CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, call_result);
            let mut ft = rt::room!(FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(
                &raw mut ft,
                DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
                kNumParams,
            );
            let _ft = rt::guard(&raw mut ft);
            let result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
            rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
            let expected = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                test_value,
            ));
            rt::check!(Object::StrictEquals(result.op_deref(), expected.op_deref()) || (isnan_f64(test_value) && isnan_f64(Object::NumberValue_Tagged_Object(result.op_deref()))), V8_Fatal, c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            let _cmp =
                CmpEQImpl_bool_bool(IsSmi_Tagged_Object(result.op_deref()), IsSmi_Tagged_Object(expected.op_deref()));
            rt::check!(_cmp, V8_Fatal, c"IsSmi(*result) == IsSmi(*expected)");
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_WasmFloat32ToNumber: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WasmFloat32ToNumber() {
    CcTest::ctor(
        register_test_WasmFloat32ToNumber.p(),
        Some(TestWasmFloat32ToNumber),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmFloat32ToNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WasmFloat32ToNumber.p());
}

pub unsafe fn TestWasmFloat64ToNumber() {
    let isolate = CcTest::InitIsolateOnce();
    let mut test_values: [f64; 9] =
        [1.0, 0.0, -1.0, kSmiMaxValue as f64, kSmiMinValue as f64, -0.0, 1.5, f64::NAN, f64::INFINITY];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let kNumParams: i32 = 1;
    let mut i: usize = 0;
    while i < size_of::<[i8; 9]>() {
        {
            let test_value = *(&raw mut test_values as *mut f64).add(i);
            let mut asm_tester = rt::room!(CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
            let _asm_tester = rt::guard(&raw mut asm_tester);
            let mut m = rt::room!(CodeStubAssembler);
            CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
            let _m = rt::guard(&raw mut m);
            let arg = CodeAssembler::Float64Constant(&raw mut m.base_CodeAssembler, test_value);
            let call_result = CodeAssembler::CallBuiltin_Object_TNode_Float64T(
                &raw mut m.base_CodeAssembler,
                builtin::WasmFloat64ToNumber,
                TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(&raw mut m)),
                arg,
            );
            CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, call_result);
            let mut ft = rt::room!(FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(
                &raw mut ft,
                DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
                kNumParams,
            );
            let _ft = rt::guard(&raw mut ft);
            let result = DirectHandle_Object::new_Object(FunctionTester::Call(&raw mut ft).ToHandleChecked());
            rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
            let expected = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                test_value,
            ));
            rt::check!(Object::StrictEquals(result.op_deref(), expected.op_deref()) || (isnan_f64(test_value) && isnan_f64(Object::NumberValue_Tagged_Object(result.op_deref()))), V8_Fatal, c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            let _cmp =
                CmpEQImpl_bool_bool(IsSmi_Tagged_Object(result.op_deref()), IsSmi_Tagged_Object(expected.op_deref()));
            rt::check!(_cmp, V8_Fatal, c"IsSmi(*result) == IsSmi(*expected)");
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_WasmFloat64ToNumber: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WasmFloat64ToNumber() {
    CcTest::ctor(
        register_test_WasmFloat64ToNumber.p(),
        Some(TestWasmFloat64ToNumber),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmFloat64ToNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WasmFloat64ToNumber.p());
}

pub unsafe fn NumberToFloat64(number: DirectHandle_Object) -> f64 {
    if IsSmi_Tagged_Object(number.op_deref()) {
        return Smi::ToInt(number.op_deref()) as f64;
    }
    if IsHeapNumber(number.op_deref()) {
        return HeapNumber::value(
            Cast_HeapNumber_Object_Tagged(number.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn TestWasmTaggedToFloat64() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut test_values: [Handle_Object; 13] = [
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(1), isolate)),
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(0), isolate)),
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(-1), isolate)),
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(kSmiMaxValue), isolate)),
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(kSmiMinValue), isolate)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, -0.0)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, 1.5)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, -1.5)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            (2 * kSmiMaxValue) as f64,
        )),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            (2 * kSmiMinValue) as f64,
        )),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, f64::INFINITY)),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            -f64::INFINITY,
        )),
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, -f64::NAN)),
    ];
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut m.base_CodeAssembler);
    let arg = CodeAssembler::Parameter_Object(
        &raw mut m.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a14ae.p() }),
    );
    let mut result: f64 = 0.0;
    let base: *mut Node =
        CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, &raw mut result as usize as isize).to_Node_ptr();
    let value: *mut Node = CodeAssembler::CallBuiltin_Object_TNode_Object(
        &raw mut m.base_CodeAssembler,
        builtin::WasmTaggedToFloat64,
        TNode_Object::new_Context(context),
        arg,
    )
    .to_Node_ptr();
    CodeAssembler::StoreNoWriteBarrier(&raw mut m.base_CodeAssembler, machine_representation::kFloat64, base, value);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let mut i: usize = 0;
    while i < size_of::<[i8; 13]>() {
        let test_value = *(&raw mut test_values as *mut Handle_Object).add(i);
        FunctionTester::Call_Handle_Object(&raw mut ft, test_value);
        let expected = NumberToFloat64(DirectHandle_Object::new_Object(test_value));
        if isnan_f64(expected) {
            rt::check!(isnan_f64(result), V8_Fatal, c"std::isnan(result)");
        } else {
            let _cmp = CmpEQImpl_f64_f64(result, expected);
            rt::check!(_cmp, V8_Fatal, c"result == expected");
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_WasmTaggedToFloat64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WasmTaggedToFloat64() {
    CcTest::ctor(
        register_test_WasmTaggedToFloat64.p(),
        Some(TestWasmTaggedToFloat64),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmTaggedToFloat64".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WasmTaggedToFloat64.p());
}

pub unsafe fn TestSmiUntagLeftShiftOptimization() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let param = CodeAssembler::UncheckedParameter_TaggedIndex(&raw mut m.base_CodeAssembler, 0);
    let unoptimized = TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrMul_TNode_IntPtrT(
        &raw mut m.base_CodeAssembler,
        CodeStubAssembler::TaggedIndexToIntPtr(&raw mut m, param),
        CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 8),
    ));
    let optimized = CodeAssembler::WordShl(
        &raw mut m.base_CodeAssembler,
        TNode_WordT::new_IntPtrT(CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
            &raw mut m.base_CodeAssembler,
            TNode_0ae0::new_TaggedIndex(param),
        )),
        3 - kSmiTagSize,
    );
    CodeAssembler::StaticAssert(
        &raw mut m.base_CodeAssembler,
        CodeAssembler::WordEqual(&raw mut m.base_CodeAssembler, unoptimized, optimized),
        c"unknown position".as_ptr(),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let options = AssemblerOptions::Default_(isolate);
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            &raw mut asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
}

pub static register_test_SmiUntagLeftShiftOptimization: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SmiUntagLeftShiftOptimization() {
    CcTest::ctor(
        register_test_SmiUntagLeftShiftOptimization.p(),
        Some(TestSmiUntagLeftShiftOptimization),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"SmiUntagLeftShiftOptimization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SmiUntagLeftShiftOptimization.p());
}

pub unsafe fn TestUnsignedSmiShiftLeft() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let shift_bits: i32 = BitField_u32_8_23::kShift;
    let base: i32 = 1i32.wrapping_shl(kSmiValueSize.wrapping_sub(shift_bits).wrapping_sub(1) as u32);
    let target = if SmiValuesAre32Bits() {
        base.wrapping_shl(shift_bits as u32) as u32
    } else {
        base.wrapping_shl(shift_bits as u32) as u32 | 0x80000000
    } as i32;
    let a = CodeAssembler::SmiConstant_Tagged_Smi(&raw mut m.base_CodeAssembler, Smi::FromInt(base));
    let enum_index = CodeStubAssembler::UnsignedSmiShl(&raw mut m, a, shift_bits);
    let raw = CodeStubAssembler::TruncateIntPtrToInt32(&raw mut m, CodeStubAssembler::SmiUntag(&raw mut m, enum_index));
    let expected = CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, target);
    CodeStubAssembler::FastCheck(
        &raw mut m,
        CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut m.base_CodeAssembler,
            TNode_Word32T::new_Int32T(raw),
            TNode_Word32T::new_Int32T(expected),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call(&raw mut ft);
}

pub static register_test_UnsignedSmiShiftLeft: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_UnsignedSmiShiftLeft() {
    CcTest::ctor(
        register_test_UnsignedSmiShiftLeft.p(),
        Some(TestUnsignedSmiShiftLeft),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"UnsignedSmiShiftLeft".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_UnsignedSmiShiftLeft.p());
}

pub unsafe fn TestSmiUntagComparisonOptimization() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let a = CodeAssembler::UncheckedParameter_Smi(&raw mut m.base_CodeAssembler, 0);
    let b = CodeAssembler::UncheckedParameter_Smi(&raw mut m.base_CodeAssembler, 1);
    let unoptimized = CodeAssembler::UintPtrLessThan(
        &raw mut m.base_CodeAssembler,
        TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(&raw mut m, a)),
        TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(&raw mut m, b)),
    );
    let optimized = CodeAssembler::Uint32LessThan(
        &raw mut m.base_CodeAssembler,
        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
            &raw mut m,
            CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(&raw mut m.base_CodeAssembler, TNode_0ae0::new_Smi(a)),
        )),
        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
            &raw mut m,
            CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(&raw mut m.base_CodeAssembler, TNode_0ae0::new_Smi(b)),
        )),
    );
    CodeAssembler::StaticAssert(
        &raw mut m.base_CodeAssembler,
        CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut m.base_CodeAssembler,
            TNode_Word32T::new_BoolT(unoptimized),
            TNode_Word32T::new_BoolT(optimized),
        ),
        c"unknown position".as_ptr(),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let options = AssemblerOptions::Default_(isolate);
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            &raw mut asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
}

pub static register_test_SmiUntagComparisonOptimization: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SmiUntagComparisonOptimization() {
    CcTest::ctor(
        register_test_SmiUntagComparisonOptimization.p(),
        Some(TestSmiUntagComparisonOptimization),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"SmiUntagComparisonOptimization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SmiUntagComparisonOptimization.p());
}

pub unsafe fn TestPopCount() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut test_cases = rt::room!(vector_pair_u32_i32);
    vector_pair_u32_i32::ctor(
        &raw mut test_cases,
        initializer_list_pair_u32_i32 {
            __begin_: &[
                pair_u32_i32::new_i32_i32_0(0, 0),
                pair_u32_i32::new_i32_i32_0(1, 1),
                pair_u32_i32::new_i32_i32_0(1 << 31, 1),
                pair_u32_i32::new_i32_i32_0(0b01010101010101010101010101010101, 16),
                pair_u32_i32::new_u32_i32_0(0b10101010101010101010101010101010, 16),
                pair_u32_i32::new_u32_i32_0(0b11100011100000011100011111000111, 17),
            ] as *const [pair_u32_i32; 6] as *const pair_u32_i32,
            __size_: 6,
        },
    );
    let _test_cases = rt::guard(&raw mut test_cases);
    for test_case in rt::values(
        vector_pair_u32_i32::begin(&raw const test_cases).__i_,
        vector_pair_u32_i32::end(&raw const test_cases).__i_,
    ) {
        let value32 = test_case.first;
        let value64: usize = ((value32 as usize) << 32) | value32 as usize;
        let expected_pop32 = test_case.second;
        let expected_pop64: i32 = 2i32.wrapping_mul(expected_pop32);
        let pop32 = CodeStubAssembler::PopulationCount32(
            &raw mut m,
            TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(&raw mut m.base_CodeAssembler, value32)),
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut m.base_CodeAssembler,
                TNode_Word32T::new_Int32T(pop32),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, expected_pop32)),
            ),
        );
        if CodeAssembler::Is64(&raw const m.base_CodeAssembler) {
            let pop64 = CodeStubAssembler::PopulationCount64(
                &raw mut m,
                TNode_Word64T::new_Uint64T(CodeAssembler::Uint64Constant(&raw mut m.base_CodeAssembler, value64)),
            );
            CodeStubAssembler::FastCheck(
                &raw mut m,
                CodeAssembler::Word64Equal(
                    &raw mut m.base_CodeAssembler,
                    TNode_Word64T::new_Int64T(pop64),
                    TNode_Word64T::new_Int64T(CodeAssembler::Int64Constant(
                        &raw mut m.base_CodeAssembler,
                        expected_pop64 as isize,
                    )),
                ),
            );
        }
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call(&raw mut ft);
}

pub static register_test_PopCount: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_PopCount() {
    CcTest::ctor(
        register_test_PopCount.p(),
        Some(TestPopCount),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopCount".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_PopCount.p());
}

pub unsafe fn TestCountTrailingZeros() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let mut test_cases = rt::room!(vector_pair_u32_i32);
    vector_pair_u32_i32::ctor(
        &raw mut test_cases,
        initializer_list_pair_u32_i32 {
            __begin_: &[
                pair_u32_i32::new_i32_i32_0(1, 0),
                pair_u32_i32::new_i32_i32_0(2, 1),
                pair_u32_i32::new_i32_i32_0(0b0101010_0000_0000, 9),
                pair_u32_i32::new_i32_i32_0(1 << 31, 31),
                pair_u32_i32::new_u32_i32_0(u32::MAX, 0),
            ] as *const [pair_u32_i32; 5] as *const pair_u32_i32,
            __size_: 5,
        },
    );
    let _test_cases = rt::guard(&raw mut test_cases);
    for test_case in rt::values(
        vector_pair_u32_i32::begin(&raw const test_cases).__i_,
        vector_pair_u32_i32::end(&raw const test_cases).__i_,
    ) {
        let value32 = test_case.first;
        let value64: usize = (value32 as usize) << 32;
        let expected_ctz32 = test_case.second;
        let expected_ctz64: i32 = expected_ctz32.wrapping_add(32);
        let pop32 = CodeStubAssembler::CountTrailingZeros32(
            &raw mut m,
            TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(&raw mut m.base_CodeAssembler, value32)),
        );
        CodeStubAssembler::FastCheck(
            &raw mut m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut m.base_CodeAssembler,
                TNode_Word32T::new_Int32T(pop32),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut m.base_CodeAssembler, expected_ctz32)),
            ),
        );
        if CodeAssembler::Is64(&raw const m.base_CodeAssembler) {
            let pop64_ext = CodeStubAssembler::CountTrailingZeros64(
                &raw mut m,
                TNode_Word64T::new_Uint64T(CodeAssembler::Uint64Constant(
                    &raw mut m.base_CodeAssembler,
                    value32 as usize,
                )),
            );
            let pop64 = CodeStubAssembler::CountTrailingZeros64(
                &raw mut m,
                TNode_Word64T::new_Uint64T(CodeAssembler::Uint64Constant(&raw mut m.base_CodeAssembler, value64)),
            );
            CodeStubAssembler::FastCheck(
                &raw mut m,
                CodeAssembler::Word64Equal(
                    &raw mut m.base_CodeAssembler,
                    TNode_Word64T::new_Int64T(pop64_ext),
                    TNode_Word64T::new_Int64T(CodeAssembler::Int64Constant(
                        &raw mut m.base_CodeAssembler,
                        expected_ctz32 as isize,
                    )),
                ),
            );
            CodeStubAssembler::FastCheck(
                &raw mut m,
                CodeAssembler::Word64Equal(
                    &raw mut m.base_CodeAssembler,
                    TNode_Word64T::new_Int64T(pop64),
                    TNode_Word64T::new_Int64T(CodeAssembler::Int64Constant(
                        &raw mut m.base_CodeAssembler,
                        expected_ctz64 as isize,
                    )),
                ),
            );
        }
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    FunctionTester::Call(&raw mut ft);
}

pub static register_test_CountTrailingZeros: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CountTrailingZeros() {
    CcTest::ctor(
        register_test_CountTrailingZeros.p(),
        Some(TestCountTrailingZeros),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CountTrailingZeros".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CountTrailingZeros.p());
}

pub unsafe fn TestIntPtrMulHigh() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let a = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, isize::MIN);
    let b = CodeStubAssembler::SmiUntag(
        &raw mut m,
        CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d8c06.p() }),
        ),
    );
    let res = CodeAssembler::IntPtrMulHigh(&raw mut m.base_CodeAssembler, a, b);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, res)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(
        -147694,
        FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(295387), isolate))
            .op_deref()
            .value(),
    );
    rt::check!(_cmp, V8_Fatal, c"-147694 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()");
    let _cmp = CmpEQImpl_i32_i32(-147694, SignedMulHigh32(i32::MIN, 295387));
    rt::check!(_cmp, V8_Fatal, c"-147694 == base::bits::SignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)");
    let _cmp = CmpEQImpl_i32_isize(-147694, SignedMulHigh64(isize::MIN, 295387));
    rt::check!(_cmp, V8_Fatal, c"-147694 == base::bits::SignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)");
}

pub static register_test_IntPtrMulHigh: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IntPtrMulHigh() {
    CcTest::ctor(
        register_test_IntPtrMulHigh.p(),
        Some(TestIntPtrMulHigh),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IntPtrMulHigh".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IntPtrMulHigh.p());
}

pub unsafe fn TestIntPtrMulHighConstantFoldable() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let a = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, isize::MIN);
    let b = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 295387);
    let res = CodeAssembler::IntPtrMulHigh(&raw mut m.base_CodeAssembler, a, b);
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, res)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(-147694, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
    rt::check!(_cmp, V8_Fatal, c"-147694 == (*ft.CallChecked<Smi>()).value()");
    let _cmp = CmpEQImpl_i32_i32(-147694, SignedMulHigh32(i32::MIN, 295387));
    rt::check!(_cmp, V8_Fatal, c"-147694 == base::bits::SignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)");
    let _cmp = CmpEQImpl_i32_isize(-147694, SignedMulHigh64(isize::MIN, 295387));
    rt::check!(_cmp, V8_Fatal, c"-147694 == base::bits::SignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)");
}

pub static register_test_IntPtrMulHighConstantFoldable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IntPtrMulHighConstantFoldable() {
    CcTest::ctor(
        register_test_IntPtrMulHighConstantFoldable.p(),
        Some(TestIntPtrMulHighConstantFoldable),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IntPtrMulHighConstantFoldable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IntPtrMulHighConstantFoldable.p());
}

pub unsafe fn TestUintPtrMulHigh() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let a = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, isize::MIN);
    let b = CodeStubAssembler::SmiUntag(
        &raw mut m,
        CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6edd6.p() }),
        ),
    );
    let res = CodeAssembler::Signed(
        &raw mut m.base_CodeAssembler,
        TNode_WordT::new_UintPtrT(CodeAssembler::UintPtrMulHigh(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::Unsigned(&raw mut m.base_CodeAssembler, TNode_WordT::new_IntPtrT(a)),
            CodeAssembler::Unsigned(&raw mut m.base_CodeAssembler, TNode_WordT::new_IntPtrT(b)),
        )),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, res)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(
        147693,
        FunctionTester::CallChecked_Smi_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(295387), isolate))
            .op_deref()
            .value(),
    );
    rt::check!(_cmp, V8_Fatal, c"147693 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()");
    let _cmp = CmpEQImpl_i32_u32(147693, UnsignedMulHigh32(i32::MIN as u32, 295387));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"147693 == base::bits::UnsignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    let _cmp = CmpEQImpl_i32_usize(147693, UnsignedMulHigh64(isize::MIN as usize, 295387));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"147693 == base::bits::UnsignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)"
    );
}

pub static register_test_UintPtrMulHigh: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_UintPtrMulHigh() {
    CcTest::ctor(
        register_test_UintPtrMulHigh.p(),
        Some(TestUintPtrMulHigh),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"UintPtrMulHigh".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_UintPtrMulHigh.p());
}

pub unsafe fn TestUintPtrMulHighConstantFoldable() {
    let isolate = CcTest::InitIsolateOnce();
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor(&raw mut asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    let mut m = rt::room!(CodeStubAssembler);
    CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
    let _m = rt::guard(&raw mut m);
    let a = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, isize::MIN);
    let b = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 295387);
    let res = CodeAssembler::Signed(
        &raw mut m.base_CodeAssembler,
        TNode_WordT::new_UintPtrT(CodeAssembler::UintPtrMulHigh(
            &raw mut m.base_CodeAssembler,
            CodeAssembler::Unsigned(&raw mut m.base_CodeAssembler, TNode_WordT::new_IntPtrT(a)),
            CodeAssembler::Unsigned(&raw mut m.base_CodeAssembler, TNode_WordT::new_IntPtrT(b)),
        )),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m, res)),
    );
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        &raw mut ft,
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
        0,
    );
    let _ft = rt::guard(&raw mut ft);
    let _cmp = CmpEQImpl_i32_i32(147693, FunctionTester::CallChecked_Smi(&raw mut ft).op_deref().value());
    rt::check!(_cmp, V8_Fatal, c"147693 == (*ft.CallChecked<Smi>()).value()");
    let _cmp = CmpEQImpl_i32_u32(147693, UnsignedMulHigh32(i32::MIN as u32, 295387));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"147693 == base::bits::UnsignedMulHigh32( static_cast<uint32_t>(std::numeric_limits<int32_t>::min()), 295387)"
    );
    let _cmp = CmpEQImpl_i32_usize(147693, UnsignedMulHigh64(isize::MIN as usize, 295387));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"147693 == base::bits::UnsignedMulHigh64( static_cast<uint64_t>(std::numeric_limits<int64_t>::min()), 295387)"
    );
}

pub static register_test_UintPtrMulHighConstantFoldable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_UintPtrMulHighConstantFoldable() {
    CcTest::ctor(
        register_test_UintPtrMulHighConstantFoldable.p(),
        Some(TestUintPtrMulHighConstantFoldable),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"UintPtrMulHighConstantFoldable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_UintPtrMulHighConstantFoldable.p());
}

pub unsafe fn TestIntPtrMulWithOverflow() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let a = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, isize::MIN);
        let b = CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0c46.p() }),
            ),
        );
        let pair = CodeAssembler::IntPtrMulWithOverflow(&raw mut m.base_CodeAssembler, a, b);
        let overflow = CodeAssembler::Projection_1_IntPtrT_BoolT(&raw mut m.base_CodeAssembler, pair);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(&raw mut m, overflow)),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let _ft = rt::guard(&raw mut ft);
        rt::check!(
            IsTrue(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(-1), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsTrue(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsFalse(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(1), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsTrue(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(2), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsFalse(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(0), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(0), isolate)).ToHandleChecked())"
        );
    }
    {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester_2 = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m_2 = rt::guard(&raw mut m);
        let a = CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, isize::MAX);
        let b = CodeStubAssembler::SmiUntag(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a6153.p() }),
            ),
        );
        let pair = CodeAssembler::IntPtrMulWithOverflow(&raw mut m.base_CodeAssembler, a, b);
        let overflow = CodeAssembler::Projection_1_IntPtrT_BoolT(&raw mut m.base_CodeAssembler, pair);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(&raw mut m, overflow)),
        );
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        let _ft_2 = rt::guard(&raw mut ft);
        rt::check!(
            IsFalse(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(-1), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsFalse(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(1), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsTrue(
                FunctionTester::Call_Handle_Smi(&raw mut ft, handle_Smi(Smi::FromInt(2), isolate))
                    .ToHandleChecked()
                    .op_deref()
            ),
            V8_Fatal,
            c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
        );
    }
}

pub static register_test_IntPtrMulWithOverflow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IntPtrMulWithOverflow() {
    CcTest::ctor(
        register_test_IntPtrMulWithOverflow.p(),
        Some(TestIntPtrMulWithOverflow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IntPtrMulWithOverflow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IntPtrMulWithOverflow.p());
}
