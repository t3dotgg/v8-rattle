// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::imports::nan;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, backing_store_initialization_mode};
use crate::include::v8_data::Data;
use crate::include::v8_internal::{
    GB, MB, PlatformSmiTagging, SmiValuesAre32Bits, kSmiMaxValue, kSmiMinValue, kSmiTagSize, kSmiValueSize,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_promise::{Promise, PromiseHookType};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{
    __Cr_function_fn_01326, __Cr_function_fn_12ddf, __Cr_function_fn_42d1d, __Cr_function_fn_54b69,
    __Cr_function_fn_66bd4, __Cr_function_fn_9cf59, __Cr_function_fn_9d78a, __Cr_function_fn_dc6de,
    __Cr_function_fn_f4560, __Cr_function_fn_f97b0,
};
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{vector_Handle_JSObject, vector_pair_const_UseCounterFeature_i32};
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_const_UseCounterFeature_i32};
use crate::lib::source_location::source_location;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BitField_u32_3_3, base_kShift_20d63, base_kShift_26d4c};
use crate::src::base::bits::{SignedMulHigh32, SignedMulHigh64, UnsignedMulHigh32, UnsignedMulHigh64};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpLTImpl_i32_i32,
    CmpLTImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_7c839, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_eb435,
    base_CmpEQImpl_T_T_424_f628d, base_CmpEQImpl_T_Tagged_Object_ref_424_242ab,
    base_CmpEQImpl_T_Tagged_Object_ref_424_636df, base_CmpEQImpl_T_i32_455_c5fa3, base_CmpEQImpl_T_i32_455_d27ad,
    base_CmpEQImpl_Tagged_Object_ref_T_424_c2ac7, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{base_ArrayVector_T_243_ac2ff, base_VectorOf_T_256_260ef};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_Name, PhiMachineRepresentationOf_Smi,
    internal_value_7e54b,
};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, builtin_call_jump_mode};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag,
    code_stub_assembler_extract_fixed_array_flag, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{JSTrampolineDescriptor, StaticCallInterfaceDescriptor};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Float32T, Float64T, Int32T, Int64T, IntPtrT, IntegralT, PhiMachineRepresentationOf_Object, TNode,
    TNode_Union_JSFunction_Undefined, TNode_Union_JSReceiver_Undefined, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT,
    Word32T, Word64T, WordT, internal_MachineRepresentationOf_01265, internal_MachineRepresentationOf_8e5b1,
    internal_value_159b2,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, CallJumpMode, JSParameterCount, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, branch_hint,
    call_jump_mode, goto_hint, kAcquireLoad, kDontThrow, kExternalInt32Array, kJSArgcReceiverSlots, kMaxInt,
    kMaxSafeInteger, kShortBuiltinCallsOldSpaceSizeThreshold, kTaggedSize, language_mode, new_js_object_type,
    save_fp_regs_mode,
};
use crate::src::common::operation::operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    TypedCodeAssemblerVariable, check_bounds,
};
use crate::src::copies::base::logging::{
    CmpEQImpl_5af9, CmpEQImpl_i32_isize, CmpEQImpl_isize_isize, CmpEQImpl_usize_i32, CmpLEImpl_u32_i32,
    CmpLEImpl_u32_u32, CmpLTImpl_i32_u32, CmpLTImpl_u32_u32,
};
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::FlattenIntoArrayWithMapFnDescriptor;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, handle_Smi, internal_direct_handle_T_Isolate_ptr_140_5390d,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::{DoubleToInt32, NumberToInt64, NumberToUint32};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
    NumberDictionary, NumberDictionaryShape,
};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, FAST_STRING_WRAPPER_ELEMENTS, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS,
    HOLEY_SMI_ELEMENTS, INT32_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::hash_table::{HashTable, internal_kMaxCapacity_4b0f4, internal_kMaxCapacity_f9eeb, kEntryKeyIndex};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsContext, IsFixedArray, IsHeapNumber, IsHeapNumber_Tagged_HeapObject,
    IsInternalizedString_Tagged_HeapObject, IsJSFunction, IsJSObject_Tagged_HeapObject, IsJSPromise,
    IsJSPromise_Tagged_HeapObject, IsPromiseCapability, IsString, IsTransitionArray,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, INSERT_TRANSITION, KEEP_INOBJECT_PROPERTIES, Object, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{IsFalse, IsTheHole, IsTrue, IsUndefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary, kInitialCapacity};
use crate::src::objects::promise::PromiseCapability;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, PropertyAttributesFromInt, PropertyDetails, READ_ONLY,
    Representation, property_cell_type, property_constness,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{ReadOnly, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::char_predicates::IsWhiteSpaceOrLineTerminator;
use crate::src::utils::utils::ComputeSeededHash;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::cctest::cctest::{CcTest, CompileRun};
use crate::test_::cctest::cctest_utils::GetStackPointer;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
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
use crate::test_::cctest::copies::src::base::logging::{CmpEQImpl_ca60, CmpEQImpl_cfbb, CmpEQImpl_u8_u16};
use crate::test_::cctest::copies::src::handles::handles::{Is_Smi_JSAny, Is_Smi_Object};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::shared::copies::src::base::logging::{
    CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref, CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpEQImpl_f64_i32,
    CmpEQImpl_i32_u8, CmpNEImpl_0ad5,
};
use rt::offset_of;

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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let fun_constant = CodeAssembler::ExternalConstant(
        m as *mut CodeAssembler,
        ExternalReference::Create_usize(
            rt::fn_address_with(
                sum10 as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
                rt::Signature::new(10, 0, false),
            ),
            ExternalReference::BUILTIN_CALL,
        ),
    );
    let type_intptr = MachineType::IntPtr();
    let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
        m as *mut CodeAssembler,
        CodeAssembler::CallCFunction_b990(
            m as *mut CodeAssembler,
            fun_constant.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
            {
                let a_2 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 0);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_2)
            },
            {
                let a_4 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 1);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_4)
            },
            {
                let a_6 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 2);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_6)
            },
            {
                let a_8 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 3);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_8)
            },
            {
                let a_10 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 4);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_10)
            },
            {
                let a_12 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 5);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_12)
            },
            {
                let a_14 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 6);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_14)
            },
            {
                let a_16 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 7);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_16)
            },
            {
                let a_18 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 8);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_18)
            },
            {
                let a_20 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 9);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_20)
            },
        ),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, result)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        45,
        Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
    );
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
    rt::at_exit!(register_test_CallCFunction.p());
}

pub unsafe fn TestCallCFunctionWithCallerSavedRegisters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let fun_constant = CodeAssembler::ExternalConstant(
        m as *mut CodeAssembler,
        ExternalReference::Create_usize(
            rt::fn_address(sum3 as unsafe fn(i32, i32, i32) -> i32),
            ExternalReference::BUILTIN_CALL,
        ),
    );
    let type_intptr = MachineType::IntPtr();
    let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
        m as *mut CodeAssembler,
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_T::<IntPtrT, IntPtrT, IntPtrT>(
            m as *mut CodeAssembler,
            fun_constant.to_Node_ptr(),
            type_intptr,
            save_fp_regs_mode::kSave,
            {
                let a_2 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 0);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_2)
            },
            {
                let a_4 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 1);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_4)
            },
            {
                let a_6 = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 2);
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, a_6)
            },
        ),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, result)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
    );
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
    rt::at_exit!(register_test_CallCFunctionWithCallerSavedRegisters.p());
}

pub unsafe fn TestStoreRawArgument() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let kRawArgumentsCount: u32 = 2;
    // clang-format off
    let mut inputs: [usize; 2] = [0x12345678_9abcdef1, 0xcafebaad_deadd00d];
    // clang-format on
    {
        let mode = CodeStubAssembler::SmiToInt32(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c60c.p() }),
            ),
        );
        rt::local!(if_clear, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_clear, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_clear = rt::guard(if_clear);
        rt::local!(if_float64, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_float64, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_float64 = rt::guard(if_float64);
        rt::local!(if_intptr, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_intptr, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_intptr = rt::guard(if_intptr);
        rt::local!(if_int32, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_int32, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_int32 = rt::guard(if_int32);
        rt::local!(unreachable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(unreachable, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _unreachable = rt::guard(unreachable);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        let mut labels: [*mut CodeAssemblerLabel; 4] = [if_clear, if_float64, if_intptr, if_int32];
        let mut modes: [i32; 4] = [kClear as i32, kInputAsFloat64 as i32, kInputAsIntPtr as i32, kInputAsInt32 as i32];
        const { assert!(kModesCount as usize == size_of::<[i8; 4]>()) };
        const { assert!(kModesCount as usize == size_of::<[i8; 4]>()) };
        CodeAssembler::Switch(
            m as *mut CodeAssembler,
            mode.to_Node_ptr(),
            unreachable,
            &raw mut modes as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            kModesCount as usize,
        );
        CodeStubAssembler::Bind(m, if_clear);
        // Init with 64-bit zeros.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument::<
                Float64T,
                { internal_MachineRepresentationOf_8e5b1::<Float64T>::internal_value_1c25c },
            >(
                m,
                i,
                CodeAssembler::Float64Constant(m as *mut CodeAssembler, base_bit_cast_T_144_2b5b3::<usize, f64>(&0)),
            );
        }
        CodeAssembler::Goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(m, if_float64);
        // Init with input[i] values as Float64T.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument::<
                Float64T,
                { internal_MachineRepresentationOf_8e5b1::<Float64T>::internal_value_1c25c },
            >(
                m,
                i,
                CodeAssembler::Float64Constant(
                    m as *mut CodeAssembler,
                    base_bit_cast_T_144_2b5b3::<usize, f64>((&raw mut inputs as *mut usize).offset(i as isize)),
                ),
            );
        }
        CodeAssembler::Goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(m, if_intptr);
        // Init with input[i] values as IntPtrT.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument::<IntPtrT, { internal_value_159b2 }>(
                m,
                i,
                CodeAssembler::IntPtrConstant(
                    m as *mut CodeAssembler,
                    *(&raw mut inputs as *mut usize).offset(i as isize) as isize,
                ),
            );
        }
        CodeAssembler::Goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(m, if_int32);
        // Init with input[i] values as Int32T.
        for i in 0..kRawArgumentsCount {
            CodeStubAssembler::StoreRawArgument::<Int32T, { internal_value_7e54b }>(
                m,
                i,
                CodeAssembler::Int32Constant(
                    m as *mut CodeAssembler,
                    *(&raw mut inputs as *mut usize).offset(i as isize) as i32,
                ),
            );
        }
        CodeAssembler::Goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(m, unreachable);
        CodeAssembler::Unreachable(m as *mut CodeAssembler);
        CodeStubAssembler::Bind(m, done);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpNEImpl_usize_usize(
            IsolateData::GetRawArgument::<usize>(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) != inputs[i]");
    }
    // Check clearing with zeros works.
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kClear as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_usize_i32(IsolateData::GetRawArgument::<usize>(Isolate::isolate_data(isolate), i), 0);
        rt::check!(_cmp, V8_Fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == 0");
    }
    // Clear and set values as Float64.
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kClear as f64),
    )
    .ToHandleChecked();
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kInputAsFloat64 as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_usize_usize(
            IsolateData::GetRawArgument::<usize>(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize),
        );
        rt::check!(_cmp, V8_Fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == inputs[i]");
        let _cmp = CmpEQImpl_f64_f64(
            IsolateData::GetRawArgument::<f64>(Isolate::isolate_data(isolate), i),
            base_bit_cast_T_144_2b5b3::<usize, f64>((&raw mut inputs as *mut usize).offset(i as isize)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"isolate->isolate_data()->GetRawArgument<double>(i) == base::bit_cast<double>(inputs[i])"
        );
    }
    // Clear and set values as IntPtrT.
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kClear as f64),
    )
    .ToHandleChecked();
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kInputAsIntPtr as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = CmpEQImpl_isize_isize(
            IsolateData::GetRawArgument::<isize>(Isolate::isolate_data(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize) as isize,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"isolate->isolate_data()->GetRawArgument<intptr_t>(i) == static_cast<intptr_t>(inputs[i])"
        );
    }
    // Clear and set values as Int32T.
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kClear as f64),
    )
    .ToHandleChecked();
    FunctionTester::Call_T_37::<internal_Union_e13b5<Smi, HeapNumber>>(
        ft,
        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, kInputAsInt32 as f64),
    )
    .ToHandleChecked();
    for i in 0..kRawArgumentsCount {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            IsolateData::GetRawArgument::<i32>(Isolate::isolate_data(isolate), i),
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
    rt::at_exit!(register_test_StoreRawArgument.p());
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let input = CodeAssembler::Parameter_Number(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0eb4d.p() }),
        );
        rt::local!(bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(bailout, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _bailout = rt::guard(bailout);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeStubAssembler::NumberToString_CodeAssemblerLabel_ptr(
                m, input, bailout,
            )),
        );
        CodeStubAssembler::Bind(m, bailout);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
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
        /* SmiMin. */ -2147483648.9,
        2147483646.9,
        2147483647.0,
        2147483647.5,
        /* SmiMax. */ 2147483647.9,
        -4294967295.9,
        -4294967296.0,
        -4294967296.5,
        /* - 2^32. */ -4294967297.0,
        4294967295.9,
        4294967296.0,
        4294967296.5,
        /* 2^32. */ 4294967297.0,
    ];
    // clang-format on

    let test_count = rt::len(&raw const inputs) as i32;
    for i in 0..test_count {
        let smi_cache_length_before_addition =
            SmiStringCache::capacity(Factory::smi_string_cache(factory).internal_op_arrow_const_e867b().op_arrow());
        let double_cache_length_before_addition = DoubleStringCache::capacity(
            Factory::double_string_cache(factory).internal_op_arrow_const_e867b().op_arrow(),
        );
        let input = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                *(&raw mut inputs as *mut f64).offset(i as isize),
            ),
        );
        let mut expected = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                factory as *mut FactoryBase<Factory>,
                DirectHandle::<Object>::internal_new_T_674_f08ef(input),
                number_cache_mode::kBoth,
            ),
        );
        let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_Handle_Object(ft, input).ToHandleChecked(),
        );
        if IsUndefined(result.internal_op_deref_const_1a7e3()) {
            // Query may fail if cache was resized, in which case the entry is not
            // added to the cache.
            if IsSmi_Tagged_Object(input.internal_op_deref_const_2e33d()) {
                let _cmp = CmpLEImpl_u32_u32(smi_cache_length_before_addition, SmiStringCache::kMaxCapacity);
                rt::check!(_cmp, V8_Fatal, c"smi_cache_length_before_addition <= SmiStringCache::kMaxCapacity");
                let _cmp = CmpLTImpl_u32_u32(
                    SmiStringCache::kInitialSize,
                    SmiStringCache::capacity(
                        Factory::smi_string_cache(factory).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"SmiStringCache::kInitialSize < factory->smi_string_cache()->capacity()");
            } else {
                let _cmp = CmpLEImpl_u32_i32(double_cache_length_before_addition, DoubleStringCache::kInitialSize);
                rt::check!(_cmp, V8_Fatal, c"double_cache_length_before_addition <= DoubleStringCache::kInitialSize");
                let _cmp = CmpLTImpl_i32_u32(
                    DoubleStringCache::kInitialSize,
                    DoubleStringCache::capacity(
                        Factory::double_string_cache(factory).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"DoubleStringCache::kInitialSize < factory->double_string_cache()->capacity()"
                );
            }
            expected = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                    factory as *mut FactoryBase<Factory>,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(input),
                    number_cache_mode::kBoth,
                ),
            );
            result = DirectHandle::<Object>::internal_new_T_674_f08ef(
                FunctionTester::Call_Handle_Object(ft, input).ToHandleChecked(),
            );
        }
        rt::check!(!IsUndefined(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"!IsUndefined(*result)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<String_>(
            expected.internal_op_deref_const_6bcd5(),
            result.internal_op_deref_const_1a7e3(),
        );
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
    rt::at_exit!(register_test_NumberToString.p());
}

pub unsafe fn CheckToUint32Result(expected: u32, result: DirectHandle<Object>) {
    let result_int64 = NumberToInt64(result.internal_op_deref_const_1a7e3());
    let result_uint32 = NumberToUint32(result.internal_op_deref_const_1a7e3());
    let _cmp = CmpEQImpl_isize_isize(result_uint32 as isize, result_int64);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(result_uint32) == result_int64");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, result_uint32);
    rt::check!(_cmp, V8_Fatal, c"expected == result_uint32");
    // Ensure that the result is normalized to a Smi, i.e. a HeapNumber is only
    // returned if the result is not within Smi range.
    let expected_fits_into_intptr = expected as isize <= isize::MAX;
    if expected_fits_into_intptr && Smi::IsValid_isize(expected as isize) {
        rt::check!(IsSmi_Tagged_Object(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsSmi(*result)");
    } else {
        rt::check!(IsHeapNumber(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsHeapNumber(*result)");
    }
}

pub unsafe fn TestToUint32() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler);
    let input = CodeAssembler::Parameter_Object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2dded.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ToUint32(m, context, input)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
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
        /* SmiMin. */ -2147483648.9,
        2147483646.9,
        2147483647.0,
        2147483647.5,
        /* SmiMax. */ 2147483647.9,
        -4294967295.9,
        -4294967296.0,
        -4294967296.5,
        /* - 2^32. */ -4294967297.0,
        4294967295.9,
        4294967296.0,
        4294967296.5,
        /* 2^32. */ 4294967297.0,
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
    // clang-format on

    let test_count = rt::len(&raw const inputs) as i32;
    for i in 0..test_count {
        let input_obj = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                *(&raw mut inputs as *mut f64).offset(i as isize),
            ),
        );
        // Check with Smi input.
        let input_num: Handle<HeapNumber> = if IsSmi_Tagged_Object(input_obj.internal_op_deref_const_2e33d()) {
            let input_smi =
                internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(input_obj, SourceLocation::CurrentIfDebug());
            let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
                FunctionTester::Call_T_37::<Smi>(ft, input_smi).ToHandleChecked(),
            );
            CheckToUint32Result(*(&raw mut expectations as *mut u32).offset(i as isize), result);
            FactoryBase::<Factory>::NewHeapNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                *(&raw mut inputs as *mut f64).offset(i as isize),
            )
        } else {
            internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapNumber>(input_obj, SourceLocation::CurrentIfDebug())
        };
        // Check with HeapNumber input.
        rt::check!(
            IsHeapNumber_Tagged_HeapObject(input_num.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsHeapNumber(*input_num)"
        );
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<HeapNumber>(ft, input_num).ToHandleChecked(),
        );
        CheckToUint32Result(*(&raw mut expectations as *mut u32).offset(i as isize), result);
    }
    // A couple of final cases for ToNumber conversions.
    CheckToUint32Result(
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<Undefined>(
                ft,
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<Null>(
                ft,
                FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<False>(
                ft,
                FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        1,
        DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<True>(
                ft,
                FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>),
            )
            .ToHandleChecked(),
        ),
    );
    CheckToUint32Result(
        42,
        DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<String_>(
                ft,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    c"0x2A".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .ToHandleChecked(),
        ),
    );
    FunctionTester::CheckThrows(
        ft,
        Handle::<Object>::new_T_172::<Symbol>(FactoryBase::<Factory>::internal_match_symbol_2f430(
            factory as *mut FactoryBase<Factory>,
        )),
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
    rt::at_exit!(register_test_ToUint32.p());
}

pub unsafe fn IsValidPositiveSmiCase(isolate: *mut Isolate, value: isize) {
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(
            m,
            CodeStubAssembler::IsValidPositiveSmi(m, CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, value)),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let maybe_handle = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    let expected = PlatformSmiTagging::IsValidSmi(value) && value >= 0;
    if expected {
        rt::check!(
            IsTrue(maybe_handle.ToHandleChecked().internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsTrue(*maybe_handle.ToHandleChecked())"
        );
    } else {
        rt::check!(
            IsFalse(maybe_handle.ToHandleChecked().internal_op_deref_const_1a7e3()),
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
    rt::at_exit!(register_test_IsValidPositiveSmi.p());
}

pub unsafe fn TestConvertAndClampRelativeIndex() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let index = CodeAssembler::Parameter_Number(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1ead.p() }),
    );
    let length_number = CodeAssembler::Parameter_Number(
        m as *mut CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53ad7.p() }),
    );
    let expected_relative_index = CodeAssembler::Parameter_Number(
        m as *mut CodeAssembler,
        3,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e3664.p() }),
    );
    let length = TorqueGeneratedExportedMacrosAssembler::ChangeUintPtrNumberToUintPtr(
        &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
        length_number,
    );
    let expected = TorqueGeneratedExportedMacrosAssembler::ChangeUintPtrNumberToUintPtr(
        &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
        expected_relative_index,
    );
    let result = TorqueGeneratedExportedMacrosAssembler::ConvertAndClampRelativeIndex(
        &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
        index,
        length,
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(
            m,
            CodeAssembler::WordEqual(
                m as *mut CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(result),
                TNode::<WordT>::new_T::<UintPtrT>(expected),
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let kMaxSmi = kSmiMaxValue as f64;
    let kMaxInt32 = i32::MAX as f64;
    let kMaxUInt32 = u32::MAX as f64;
    let kMaxUIntPtr = usize::MAX as f64;
    // Simple Smi-range cases.
    // Beyond Smi-range index cases.
    // Beyond Smi-range length cases.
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
    while i < rt::len(&raw const test_cases) {
        'next: {
            if (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).length > kMaxUIntPtr {
                // Test cases where length does not fit into uintptr are not valid, so
                // skip them instead of ifdef'ing the test cases above.
                break 'next;
            }
            let index = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    factory as *mut FactoryBase<Factory>,
                    (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).index,
                ),
            );
            let length = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    factory as *mut FactoryBase<Factory>,
                    (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).length,
                ),
            );
            let expected = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    factory as *mut FactoryBase<Factory>,
                    (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndex_Struct).add(i)).expected_result,
                ),
            );
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, index, length, expected);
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
    rt::at_exit!(register_test_ConvertAndClampRelativeIndex.p());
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        4,
        Smi::FromInt(733),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        CodeStubAssembler::LoadFixedArrayElement_Smi(
            m,
            CodeAssembler::HeapConstantNoHole::<FixedArray>(m as *mut CodeAssembler, array),
            CodeStubAssembler::SmiTag(m, CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 4)),
            0,
            check_bounds::kAlways,
        ),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        733,
        Cast_Smi_Object_Tagged(
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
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
    rt::at_exit!(register_test_FixedArrayAccessSmiIndex.p());
}

pub unsafe fn TestLoadHeapNumberValue() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let number =
        FactoryBase::<Factory>::NewHeapNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1234.0);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
            m,
            CodeAssembler::Signed_TNode_Word32T(
                m as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::ChangeFloat64ToUint32(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::LoadHeapNumberValue(
                        m,
                        TNode::<HeapObject>::new_T::<HeapNumber>(CodeAssembler::HeapConstantNoHole::<HeapNumber>(
                            m as *mut CodeAssembler,
                            number,
                        )),
                    ),
                )),
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1234,
        Cast_Smi_Object_Tagged(
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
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
    rt::at_exit!(register_test_LoadHeapNumberValue.p());
}

pub unsafe fn TestLoadInstanceType() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let undefined = Handle::<HeapObject>::new_T_172::<Undefined>(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
            m,
            TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadInstanceType(
                m,
                CodeAssembler::HeapConstantNoHole_HeapObject(m as *mut CodeAssembler, undefined),
            )),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    let _cmp = base_CmpEQImpl_T_i32_455_d27ad(
        instance_types::ODDBALL_TYPE,
        Cast_Smi_Object_Tagged(
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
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
    rt::at_exit!(register_test_LoadInstanceType.p());
}

pub unsafe fn TestDecodeWordFromWord32() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
            m,
            CodeAssembler::Signed(
                m as *mut CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                    { base_kShift_26d4c },
                    { BitField_u32_3_3::base_kMask_ac898 },
                >(
                    m,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0x2F)),
                )),
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    // value  = 00101111
    // mask   = 00111000
    // result = 101
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        5,
        Cast_Smi_Object_Tagged(
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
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
    rt::at_exit!(register_test_DecodeWordFromWord32.p());
}

pub unsafe fn TestJSFunction() {
    let kNumParams: i32 = 2; // left, right.
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
            m,
            CodeAssembler::Int32Add(
                m as *mut CodeAssembler,
                CodeStubAssembler::SmiToInt32(
                    m,
                    CodeAssembler::Parameter_Smi(
                        m as *mut CodeAssembler,
                        1,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_4965a.p(),
                        }),
                    ),
                ),
                CodeStubAssembler::SmiToInt32(
                    m,
                    CodeAssembler::Parameter_Smi(
                        m as *mut CodeAssembler,
                        2,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_42f2a.p(),
                        }),
                    ),
                ),
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call_T_T_37::<Smi, Smi>(
        ft,
        handle_Smi(Smi::FromInt(23), isolate),
        handle_Smi(Smi::FromInt(34), isolate),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        57,
        Cast_Smi_Object_Tagged(
            result.ToHandleChecked().internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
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
    rt::at_exit!(register_test_JSFunction.p());
}

pub unsafe fn TestComputeIntegerHash() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
            m,
            CodeAssembler::UncheckedCast::<Word32T, Int32T>(
                m as *mut CodeAssembler,
                CodeStubAssembler::ComputeSeededHash(
                    m,
                    CodeStubAssembler::SmiUntag(
                        m,
                        CodeAssembler::Parameter_Smi(
                            m as *mut CodeAssembler,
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
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    rt::local!(rand_gen, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    for _ in 0..1024i32 {
        let k = RandomNumberGenerator::NextInt_i32(rand_gen, Smi::kMaxValue);
        let key = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(k), isolate);
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<Smi>(ft, key).ToHandleChecked(),
        );
        let hash = ComputeSeededHash(k as u32, HashSeed::new_Isolate_ptr(isolate).seed());
        let expected = Smi::FromInt(hash as i32);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            expected,
            Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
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
    rt::at_exit!(register_test_ComputeIntegerHash.p());
}

pub unsafe fn TestToString() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<String_>(TorqueGeneratedExportedMacrosAssembler::ToStringImpl(
            &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler),
            CodeAssembler::Parameter_JSAny(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b6baf.p() }),
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let test_cases = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            5,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let smi_test = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        smi_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Smi::FromInt(42),
    );
    let mut str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> { __data_: c"42".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        smi_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        test_cases.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(smi_test.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    let number_test = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let num = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        3.14,
    ));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        number_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(num.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"3.14".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        number_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        test_cases.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(number_test.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    let string_test = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"test".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        string_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        string_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        test_cases.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        2,
        Tagged_Object::new_TaggedImpl_1_usize(string_test.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    let oddball_test = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        oddball_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base),
        kDefaultMode,
    );
    str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"undefined".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        oddball_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        test_cases.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        3,
        Tagged_Object::new_TaggedImpl_1_usize(oddball_test.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    let tostring_test = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let js_array_storage = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        js_array_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Smi::FromInt(1),
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        js_array_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(2),
    );
    let js_array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        Isolate::factory(isolate),
        2,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    JSArray::SetContent(isolate, js_array, DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(js_array_storage));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        tostring_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(js_array.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> { __data_: c"1,2".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ));
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        tostring_test.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        test_cases.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        4,
        Tagged_Object::new_TaggedImpl_1_usize(tostring_test.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    for i in 0..5i32 {
        let test = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    test_cases.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let obj = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                test.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            isolate,
        );
        let expected = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    test.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    1,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_Handle_Object(ft, obj).ToHandleChecked(),
        );
        rt::check!(IsString(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsString(*result)");
        rt::check!(
            String_::Equals_Isolate_ptr(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(result, SourceLocation::CurrentIfDebug()),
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
    rt::at_exit!(register_test_ToString.p());
}

pub unsafe fn TestTryToName() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let key = CodeAssembler::Parameter_Object(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3f54b.p() }),
        );
        let expected_result = CodeAssembler::UncheckedParameter::<MaybeObject>(m as *mut CodeAssembler, 2);
        let expected_arg = CodeAssembler::Parameter_Object(
            m as *mut CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53d6c.p() }),
        );
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_keyisindex, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_keyisindex, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_keyisindex = rt::guard(if_keyisindex);
        rt::local!(if_keyisunique, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_keyisunique, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_keyisunique = rt::guard(if_keyisunique);
        rt::local!(if_bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bailout, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bailout = rt::guard(if_bailout);
        {
            rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_index,
                m as *mut CodeAssembler,
            );
            let _var_index = rt::guard(var_index);
            rt::local!(var_unique, TypedCodeAssemblerVariable<Name>);
            TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
                var_unique,
                m as *mut CodeAssembler,
            );
            let _var_unique = rt::guard(var_unique);
            rt::local!(var_expected, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_expected,
                m as *mut CodeAssembler,
            );
            let _var_expected = rt::guard(var_expected);
            CodeStubAssembler::TryToName(
                m,
                key,
                if_keyisindex,
                var_index,
                if_keyisunique,
                var_unique,
                if_bailout,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            );
            CodeStubAssembler::Bind(m, if_keyisindex);
            CodeAssembler::GotoIfNot(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    m,
                    TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                        m as *mut CodeAssembler,
                        Smi::FromInt(kKeyIsIndex as i32),
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80bd9.p() }),
                )),
                failed,
                goto_hint::kNone,
            );
            rt::local!(if_expectedissmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_expectedissmi, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _if_expectedissmi = rt::guard(if_expectedissmi);
            rt::local!(if_expectedisheapnumber, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_expectedisheapnumber,
                m as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_expectedisheapnumber = rt::guard(if_expectedisheapnumber);
            rt::local!(check_result, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(check_result, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _check_result = rt::guard(check_result);
            CodeAssembler::Branch_TNode_IntegralT(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    m,
                    TNode::<MaybeObject>::new_T::<Object>(expected_arg),
                )),
                if_expectedissmi,
                if_expectedisheapnumber,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(m, if_expectedissmi);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_expected,
                CodeStubAssembler::SmiUntag(
                    m,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::Goto(m as *mut CodeAssembler, check_result);
            CodeStubAssembler::Bind(m, if_expectedisheapnumber);
            let value =
                CodeStubAssembler::LoadHeapNumberValue(
                    m,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(m as *mut CodeAssembler, expected_arg, rt::EMPTY.as_ptr()),
                    ),
                );
            // We know this to be safe as all expected values are in intptr
            // range.
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_expected,
                CodeAssembler::UncheckedCast::<UintPtrT, IntPtrT>(
                    m as *mut CodeAssembler,
                    CodeAssembler::ChangeFloat64ToUintPtr(m as *mut CodeAssembler, value),
                ),
            );
            CodeAssembler::Goto(m as *mut CodeAssembler, check_result);
            CodeStubAssembler::Bind(m, check_result);
            CodeAssembler::Branch_TNode_IntegralT(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                    m as *mut CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_expected)),
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_index)),
                )),
                passed,
                failed,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(m, if_keyisunique);
            CodeAssembler::GotoIfNot(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    m,
                    TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                        m as *mut CodeAssembler,
                        Smi::FromInt(kKeyIsUnique as i32),
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6dba0.p() }),
                )),
                failed,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    m,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(expected_arg),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(
                        var_unique,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ccba.p() }),
                )),
                passed,
                failed,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(m, if_bailout);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryToName_Result__kBailout as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3aa8d.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, passed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, failed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let expect_index = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kKeyIsIndex as i32).base),
        isolate,
    );
    let expect_unique = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kKeyIsUnique as i32).base),
        isolate,
    );
    let expect_bailout = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryToName_Result__kBailout as i32).base),
        isolate,
    );
    // TryToName(<zero smi>) => if_keyisindex: smi value.
    let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_index, key);
    // TryToName(<positive smi>) => if_keyisindex: smi value.
    let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_index, key);
    // TryToName(<negative smi>) => if_keyisindex: smi value.
    // A subsequent bounds check needs to take care of this case.
    let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_index, key);
    // TryToName(<heap number with int value>) => if_keyisindex: number.
    let key = Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        153.0,
    ));
    let index = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_index, index);
    // TryToName(<true>) => if_keyisunique: "true".
    let key = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>));
    let unique = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"true".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_unique, unique);
    // TryToName(<false>) => if_keyisunique: "false".
    let key = Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let unique = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"false".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_unique, unique);
    // TryToName(<null>) => if_keyisunique: "null".
    let key = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>));
    let unique = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"null".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_unique, unique);
    // TryToName(<undefined>) => if_keyisunique: "undefined".
    let key = Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let unique = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"undefined".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_unique, unique);
    // TryToName(<symbol>) => if_keyisunique: <symbol>.
    let key =
        Handle::<Object>::new_T_172::<Symbol>(Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_unique, key);
    // TryToName(<internalized string>) => if_keyisunique: <internalized string>
    let key = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"test".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_unique, key);
    // TryToName(<internalized number string>) => if_keyisindex: number.
    let key = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> { __data_: c"153".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ));
    let index = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(ft, key, expect_index, index);
    // TryToName(<internalized uncacheable number string greater than
    // array index but less than MAX_SAFE_INTEGER>) => 32-bit platforms
    // take the if_keyisunique path, 64-bit platforms bail out because they
    // let the runtime handle the string-to-size_t parsing.
    let key = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"4294967296".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue(ft, key, expect_bailout);
    // TryToName(<internalized uncacheable number string greater than
    // INT_MAX but less than array index>) => bailout.
    let key = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"4294967294".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue(ft, key, expect_bailout);
    // TryToName(<internalized uncacheable number string less than
    // INT_MAX>) => bailout
    let key = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"2147483647".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::CheckTrue(ft, key, expect_bailout);
    // TryToName(<non-internalized number string>) => if_keyisindex: number.
    let key = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"153".as_ptr(),
        allocation_type::kYoung,
    );
    let mut dummy: u32 = 0;
    rt::check!(
        String_::AsArrayIndex(key.internal_op_arrow_const_e867b().op_arrow(), &raw mut dummy),
        V8_Fatal,
        c"key->AsArrayIndex(&dummy)"
    );
    rt::check!(
        Name::HasHashCode(key.internal_op_arrow_const_e867b().op_arrow() as *const Name),
        V8_Fatal,
        c"key->HasHashCode()"
    );
    rt::check!(
        !IsInternalizedString_Tagged_HeapObject(key.internal_op_deref_const_a21ff().base),
        V8_Fatal,
        c"!IsInternalizedString(*key)"
    );
    let index = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<String_>(key),
        expect_index,
        index,
    );
    // TryToName(<number string without cached index>) => is_keyisindex: number.
    let key = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"153".as_ptr(),
        allocation_type::kYoung,
    );
    rt::check!(
        !Name::HasHashCode(key.internal_op_arrow_const_e867b().op_arrow() as *const Name),
        V8_Fatal,
        c"!key->HasHashCode()"
    );
    FunctionTester::CheckTrue(ft, Handle::<Object>::new_T_172::<String_>(key), expect_bailout);
    // TryToName(<non-internalized string>) => bailout.
    let key = Handle::<Object>::new_T_172::<String_>(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"test".as_ptr(),
            allocation_type::kYoung,
        ),
    );
    FunctionTester::CheckTrue(ft, key, expect_bailout);
    // TryToName(<thin string>) => internalized version.
    let s = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"foo".as_ptr(),
        allocation_type::kYoung,
    );
    let internalized = Factory::InternalizeString_String_(Isolate::factory(isolate), s);
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<String_>(s),
        expect_unique,
        Handle::<Object>::new_T_172::<String_>(internalized),
    );
    // TryToName(<thin two-byte string>) => internalized version.
    let mut array1: [u16; 3] = [2001, 2002, 2003];
    let s = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        base_ArrayVector_T_243_ac2ff::<u16, 3>(&raw mut array1).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let internalized = Factory::InternalizeString_String_(Isolate::factory(isolate), s);
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<String_>(s),
        expect_unique,
        Handle::<Object>::new_T_172::<String_>(internalized),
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
    rt::at_exit!(register_test_TryToName.p());
}

pub type TestTryToName_Result_ = u32;
pub const kKeyIsIndex: TestTryToName_Result_ = 0;
pub const kKeyIsUnique: TestTryToName_Result_ = 1;
pub const TestTryToName_Result__kBailout: TestTryToName_Result_ = 2;

pub unsafe fn TestEntryToIndex_GlobalDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let mut entry = CodeStubAssembler::SmiUntag(
        m,
        CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2c20a.p() }),
        ),
    );
    let result = CodeStubAssembler::EntryToIndex::<
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
    >(m, entry);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, result)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Test a wide range of entries but staying linear in the first 100 entries.
    let mut entry: u32 = 0;
    while entry < internal_kMaxCapacity_f9eeb {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(entry as i32), isolate)).ToHandleChecked(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            HashTable::<GlobalDictionary, GlobalDictionaryShape>::EntryToIndex::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(InternalIndex::new(entry as usize)),
            Smi::ToInt(result.internal_op_deref_const_1a7e3()),
        );
        rt::check!(_cmp, V8_Fatal, c"Dictionary::EntryToIndex(InternalIndex(entry)) == Smi::ToInt(*result)");
        entry = rt::f64_to_u32(entry as f64 * 1.01 + 1.0);
    }
}

pub unsafe fn TestEntryToIndex_NameDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let mut entry = CodeStubAssembler::SmiUntag(
        m,
        CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e839.p() }),
        ),
    );
    let result = CodeStubAssembler::EntryToIndex::<
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
    >(m, entry);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, result)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Test a wide range of entries but staying linear in the first 100 entries.
    let mut entry: u32 = 0;
    while entry < internal_kMaxCapacity_4b0f4 {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(entry as i32), isolate)).ToHandleChecked(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            HashTable::<NameDictionary, NameDictionaryShape>::EntryToIndex::<
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(InternalIndex::new(entry as usize)),
            Smi::ToInt(result.internal_op_deref_const_1a7e3()),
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
    rt::at_exit!(register_test_NameDictionaryEntryToIndex.p());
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
    rt::at_exit!(register_test_GlobalDictionaryEntryToIndex.p());
}

pub unsafe fn TestNameDictionaryLookup_GlobalDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let mut dictionary = CodeAssembler::Parameter_GlobalDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a35a.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6082e.p() }),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dde95.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            m as *mut CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ace26.p() }),
        );
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_name_index,
            m as *mut CodeAssembler,
        );
        let _var_name_index = rt::guard(var_name_index);
        CodeStubAssembler::NameDictionaryLookup_GlobalDictionary(
            m,
            dictionary,
            unique_name,
            if_found,
            var_name_index,
            if_not_found,
            CodeStubAssembler::kFindExisting,
        );
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::GotoIfNot(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5416e.p() }),
            )),
            failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                m as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(
                    m,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index)),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5f2b.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, passed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, failed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let expect_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNameDictionaryLookup_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNameDictionaryLookup_Result__kNotFound as i32).base),
        isolate,
    );
    let mut dictionary = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_New_Isolate_Isolate_ptr_i32_AllocationType_MinimumCapacity__463f2(isolate, 40, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
    let fake_details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let factory = Isolate::factory(isolate);
    let mut keys: [Handle<Name>; 9] = [
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"0".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"42".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-153".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"0.0".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"4.2".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < rt::len(&raw const keys) {
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<PropertyCell>(Factory::NewPropertyCell(
            factory,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut keys as *mut Handle<Name>).add(i)),
            fake_details,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(*(&raw mut keys as *mut Handle<Name>).add(i)),
            allocation_type::kOld,
        ));
        dictionary = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::Add_Handle_Handle_GlobalDictionary(
            isolate,
            dictionary,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut keys as *mut Handle<Name>).add(i)),
            value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandleChecked();
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < rt::len(&raw const keys) {
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::FindEntry_Isolate_DirectHandle_Name(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut keys as *mut Handle<Name>).add(i)),
        );
        let name_index = HashTable::<GlobalDictionary, GlobalDictionaryShape>::EntryToIndex::<
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
        >(entry)
        .wrapping_add(kEntryKeyIndex);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let expected_name_index = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(name_index).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
            ft,
            Handle::<Object>::new_T_172::<GlobalDictionary>(dictionary),
            Handle::<Object>::new_T_172::<Name>(*(&raw mut keys as *mut Handle<Name>).add(i)),
            expect_found,
            expected_name_index,
        );
        i = i.wrapping_add(1);
    }
    let mut non_existing_keys: [Handle<Name>; 9] = [
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"1".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-42".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"153".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-1.0".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"1.3".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"boom".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < rt::len(&raw const non_existing_keys) {
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::FindEntry_Isolate_DirectHandle_Name(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut non_existing_keys as *mut Handle<Name>).add(i)),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<GlobalDictionary>(dictionary),
            Handle::<Object>::new_T_172::<Name>(*(&raw mut non_existing_keys as *mut Handle<Name>).add(i)),
            expect_not_found,
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn TestNameDictionaryLookup_NameDictionary() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let mut dictionary = CodeAssembler::Parameter_NameDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24ab2.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70c1c.p() }),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afb2a.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            m as *mut CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e742.p() }),
        );
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_name_index,
            m as *mut CodeAssembler,
        );
        let _var_name_index = rt::guard(var_name_index);
        CodeStubAssembler::NameDictionaryLookup_NameDictionary(
            m,
            dictionary,
            unique_name,
            if_found,
            var_name_index,
            if_not_found,
            CodeStubAssembler::kFindExisting,
        );
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::GotoIfNot(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94c2b.p() }),
            )),
            failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                m as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(
                    m,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index)),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestNameDictionaryLookup_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55ddc.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, passed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, failed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let expect_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNameDictionaryLookup_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNameDictionaryLookup_Result__kNotFound as i32).base),
        isolate,
    );
    let mut dictionary =
        NameDictionary::New_Isolate(isolate, 40, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
    let fake_details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let factory = Isolate::factory(isolate);
    let mut keys: [Handle<Name>; 9] = [
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"0".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"42".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-153".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"0.0".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"4.2".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < rt::len(&raw const keys) {
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<PropertyCell>(Factory::NewPropertyCell(
            factory,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut keys as *mut Handle<Name>).add(i)),
            fake_details,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(*(&raw mut keys as *mut Handle<Name>).add(i)),
            allocation_type::kOld,
        ));
        dictionary = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
            isolate,
            dictionary,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut keys as *mut Handle<Name>).add(i)),
            value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandleChecked();
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < rt::len(&raw const keys) {
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut keys as *mut Handle<Name>).add(i)),
        );
        let name_index = HashTable::<NameDictionary, NameDictionaryShape>::EntryToIndex::<
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(entry)
        .wrapping_add(kEntryKeyIndex);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let expected_name_index = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(name_index).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
            ft,
            Handle::<Object>::new_T_172::<NameDictionary>(dictionary),
            Handle::<Object>::new_T_172::<Name>(*(&raw mut keys as *mut Handle<Name>).add(i)),
            expect_found,
            expected_name_index,
        );
        i = i.wrapping_add(1);
    }
    let mut non_existing_keys: [Handle<Name>; 9] = [
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"1".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-42".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"153".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-1.0".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"1.3".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"boom".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut i: usize = 0;
    while i < rt::len(&raw const non_existing_keys) {
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*(&raw mut non_existing_keys as *mut Handle<Name>).add(i)),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<NameDictionary>(dictionary),
            Handle::<Object>::new_T_172::<Name>(*(&raw mut non_existing_keys as *mut Handle<Name>).add(i)),
            expect_not_found,
        );
        i = i.wrapping_add(1);
    }
}

pub type TestNameDictionaryLookup_Result_ = u32;
pub const TestNameDictionaryLookup_Result__kFound: TestNameDictionaryLookup_Result_ = 0;
pub const TestNameDictionaryLookup_Result__kNotFound: TestNameDictionaryLookup_Result_ = 1;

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
    rt::at_exit!(register_test_NameDictionaryLookup.p());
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
    rt::at_exit!(register_test_GlobalDictionaryLookup.p());
}

pub unsafe fn TestNumberDictionaryLookup() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let mut dictionary = CodeAssembler::Parameter_NumberDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a80d0.p() }),
        );
        let key = CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d3d0.p() }),
            ),
        );
        let expected_result = CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_227a3.p() }),
        );
        let expected_arg = CodeAssembler::Parameter_Object(
            m as *mut CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1bee6.p() }),
        );
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(var_entry, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_entry,
            m as *mut CodeAssembler,
        );
        let _var_entry = rt::guard(var_entry);
        CodeStubAssembler::NumberDictionaryLookup(m, dictionary, key, if_found, var_entry, if_not_found);
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::GotoIfNot(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestNumberDictionaryLookup_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf77c.p() }),
            )),
            failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                m as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(
                    m,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry)),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestNumberDictionaryLookup_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55deb.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, passed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, failed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let expect_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNumberDictionaryLookup_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestNumberDictionaryLookup_Result__kNotFound as i32).base),
        isolate,
    );
    let kKeysCount: i32 = 1000;
    let mut dictionary = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(isolate, kKeysCount as u32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
    rt::local!(keys, [u32; 1000]);
    let fake_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
        isolate,
    );
    let fake_details = PropertyDetails::Empty(property_cell_type::kNoCell);
    rt::local!(rand_gen, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    for i in 0..kKeysCount {
        let random_key = RandomNumberGenerator::NextInt_i32(rand_gen, Smi::kMaxValue);
        *(keys as *mut u32).offset(i as isize) = random_key as u32;
        if HashTable::<NumberDictionary, NumberDictionaryShape>::FindEntry::<
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            *(keys as *mut u32).offset(i as isize),
        )
        .is_found()
        {
            continue;
        }
        dictionary = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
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
        let entry = HashTable::<NumberDictionary, NumberDictionaryShape>::FindEntry::<
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            *(keys as *mut u32).offset(i as isize),
        );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(*(keys as *mut u32).offset(i as isize) as i32).base),
            isolate,
        );
        let expected_entry = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(entry.as_int()).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
            ft,
            Handle::<Object>::new_T_172::<NumberDictionary>(dictionary),
            key,
            expect_found,
            expected_entry,
        );
    }
    // Now try querying random keys which do not exist in the dictionary.
    let mut i: i32 = 0;
    while i < kKeysCount {
        let random_key = RandomNumberGenerator::NextInt_i32(rand_gen, Smi::kMaxValue);
        let entry = HashTable::<NumberDictionary, NumberDictionaryShape>::FindEntry::<
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            random_key as u32,
        );
        if entry.is_found() {
            continue;
        }
        i = i.wrapping_add(1);
        let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(random_key).base),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<NumberDictionary>(dictionary),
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
    rt::at_exit!(register_test_NumberDictionaryLookup.p());
}

pub type TestNumberDictionaryLookup_Result_ = u32;
pub const TestNumberDictionaryLookup_Result__kFound: TestNumberDictionaryLookup_Result_ = 0;
pub const TestNumberDictionaryLookup_Result__kNotFound: TestNumberDictionaryLookup_Result_ = 1;

pub unsafe fn TestTransitionLookup() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 4;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::temp!(t_1, TestTransitionLookup_TempAssembler);
        TestTransitionLookup_TempAssembler::ctor(t_1.p(), CodeAssemblerTester::state(asm_tester));
        TestTransitionLookup_TempAssembler::Generate(t_1.live());
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let expect_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTransitionLookup_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTransitionLookup_Result__kNotFound as i32).base),
        isolate,
    );
    let ATTRS_COUNT = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
    let kKeysCount: i32 = 300;
    let root_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    rt::local!(keys, [Handle<Name>; 300]);
    rt::construct_array(keys as *mut Handle<Name>, rt::len(keys), |e_2| *e_2 = Handle::<Name>::new());
    rt::local!(rand_gen, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    let factory = Isolate::factory(isolate);
    let any = FieldType::Any_Isolate_ptr(isolate);
    for i in 0..kKeysCount {
        let name: Handle<Name> = if i % 30 == 0 {
            Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld))
        } else if i % 10 == 0 {
            Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld))
        } else {
            let random_key = RandomNumberGenerator::NextInt_i32(rand_gen, Smi::kMaxValue);
            Handle::<Name>::new_T_172::<String_>(CcTest::MakeName(c"p".as_ptr(), random_key))
        };
        *(keys as *mut Handle<Name>).offset(i as isize) = name;
        let is_private = Name::IsAnyPrivate(name.internal_op_arrow_const_e867b().op_arrow());
        let base_attributes: PropertyAttributes = if is_private { DONT_ENUM } else { NONE };
        // Ensure that all the combinations of cases are covered:
        // 1) there is a "base" attributes transition
        // 2) there are other non-base attributes transitions
        if (i & 1) == 0 {
            rt::check!(!Map::CopyWithField(isolate, root_map, DirectHandle::<Name>::internal_new_T_674_f08ef(name), any, base_attributes, property_constness::kMutable, Representation::Tagged(), INSERT_TRANSITION).base.is_null(), V8_Fatal, c"!Map::CopyWithField(isolate, root_map, name, any, base_attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
        }
        if (i & 2) == 0 {
            for j in 0..ATTRS_COUNT {
                let attributes = PropertyAttributesFromInt(j);
                if attributes == base_attributes {
                    continue;
                }
                // Don't add private symbols with enumerable attributes.
                if is_private && (attributes & DONT_ENUM) == 0 {
                    continue;
                }
                rt::check!(!Map::CopyWithField(isolate, root_map, DirectHandle::<Name>::internal_new_T_674_f08ef(name), any, attributes, property_constness::kMutable, Representation::Tagged(), INSERT_TRANSITION).base.is_null(), V8_Fatal, c"!Map::CopyWithField(isolate, root_map, name, any, attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
            }
        }
    }
    rt::check!(
        IsTransitionArray(
            Map::raw_transitions(root_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .GetHeapObjectAssumeStrong()
        ),
        V8_Fatal,
        c"IsTransitionArray( root_map->raw_transitions().GetHeapObjectAssumeStrong())"
    );
    let transitions = Handle::<TransitionArray>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TransitionArray>(
            Map::raw_transitions(root_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .GetHeapObjectAssumeStrong(),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Ensure we didn't overflow transition array and therefore all the
    // combinations of cases are covered.
    rt::check!(
        TransitionsAccessor::CanHaveMoreTransitions(isolate, root_map),
        V8_Fatal,
        c"TransitionsAccessor::CanHaveMoreTransitions(isolate, root_map)"
    );
    // Now try querying keys.
    let mut positive_lookup_tested = false;
    let mut negative_lookup_tested = false;
    for i in 0..kKeysCount {
        let name = *(keys as *mut Handle<Name>).offset(i as isize);
        let transition_number = TransitionArray::SearchNameForTesting(
            transitions.internal_op_arrow_const_e867b().op_arrow(),
            name.internal_op_deref_const_a21ff(),
            std::ptr::null_mut::<i32>(),
        );
        if transition_number != TransitionArray::kNotFound {
            let expected_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(TransitionArray::ToKeyIndex(transition_number)),
                isolate,
            );
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
                ft,
                Handle::<Object>::new_T_172::<TransitionArray>(transitions),
                Handle::<Object>::new_T_172::<Name>(name),
                expect_found,
                Handle::<Object>::new_T_172::<Smi>(expected_value),
            );
            positive_lookup_tested = true;
        } else {
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
                ft,
                Handle::<Object>::new_T_172::<TransitionArray>(transitions),
                Handle::<Object>::new_T_172::<Name>(name),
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
    rt::at_exit!(register_test_TransitionLookup.p());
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
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(var_transition_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_transition_index,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_transition_index = rt::guard(var_transition_index);
        CodeStubAssembler::TransitionLookup(
            this as *mut CodeStubAssembler,
            name,
            transitions,
            if_found,
            var_transition_index,
            if_not_found,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_found);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                    &raw mut (*this).base.base_CodeAssembler,
                    TestTransitionLookup_Result__kFound,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60785.p() }),
            )),
            failed,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(expected_arg),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_transition_index),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6180.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                    &raw mut (*this).base.base_CodeAssembler,
                    TestTransitionLookup_Result__kNotFound,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56caa.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(
                &raw mut (*this).base.base_CodeAssembler,
                true,
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(
                &raw mut (*this).base.base_CodeAssembler,
                false,
            )),
        );
    }
}

pub unsafe fn AddProperties(object: DirectHandle<JSObject>, names: *mut Handle<Name>, count: usize) {
    let isolate = Isolate::Current();
    for i in 0..count {
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42usize.wrapping_add(i) as i32).base),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle::<Name>::internal_new_T_674_f08ef(*names.add(i)),
            value,
            NONE,
        );
    }
}

pub unsafe fn CreateAccessorPair(
    ft: *mut FunctionTester,
    getter_body: *const i8,
    setter_body: *const i8,
) -> Handle<AccessorPair> {
    let pair = FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
        Isolate::factory((*ft).isolate) as *mut FactoryBase<Factory>
    );
    if !getter_body.is_null() {
        AccessorPair::set_getter(
            pair.internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTester::NewFunction(ft, getter_body).internal_op_deref_const_a21ff().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    if !setter_body.is_null() {
        AccessorPair::set_setter(
            pair.internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTester::NewFunction(ft, setter_body).internal_op_deref_const_a21ff().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

pub unsafe fn AddProperties_Handle_Object_ptr(
    object: DirectHandle<JSObject>,
    names: *mut Handle<Name>,
    names_count: usize,
    values: *mut Handle<Object>,
    values_count: usize,
    seed: i32,
) {
    let isolate = Isolate::Current();
    for i in 0..names_count {
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
            *values.add(rt::rem((seed as usize).wrapping_add(i), values_count)),
        );
        if IsAccessorPair(value.internal_op_deref_const_1a7e3()) {
            let pair = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                value,
                SourceLocation::CurrentIfDebug(),
            );
            let getter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                AccessorPair::getter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let setter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                AccessorPair::setter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
                object,
                DirectHandle::<Name>::internal_new_T_674_f08ef(*names.add(i)),
                getter,
                setter,
                NONE,
            )
            .Check();
        } else {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                object,
                DirectHandle::<Name>::internal_new_T_674_f08ef(*names.add(i)),
                value,
                NONE,
            );
        }
    }
}

pub unsafe fn TestTryHasOwnProperty() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let object = CodeAssembler::Parameter_HeapObject(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0806a.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70ad3.p() }),
        );
        let expected_result = CodeAssembler::UncheckedParameter::<MaybeObject>(m as *mut CodeAssembler, 3);
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(if_bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bailout, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bailout = rt::guard(if_bailout);
        let map = CodeStubAssembler::LoadMap(m, object);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(m, map);
        CodeStubAssembler::TryHasOwnProperty(
            m,
            object,
            map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            unique_name,
            if_found,
            if_not_found,
            if_bailout,
        );
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryHasOwnProperty_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1883.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryHasOwnProperty_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d9e40.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_bailout);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryHasOwnProperty_Result__kBailout as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65fb0.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, passed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, failed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let expect_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryHasOwnProperty_Result__kFound as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryHasOwnProperty_Result__kNotFound as i32).base),
        isolate,
    );
    let expect_bailout = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryHasOwnProperty_Result__kBailout as i32).base),
        isolate,
    );
    let factory = Isolate::factory(isolate);
    let deleted_property_name = Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"deleted".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ));
    let mut names: [Handle<Name>; 9] = [
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bb".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ccc".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dddd".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"eeeee".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut objects = vector_Handle_JSObject::new();
    let _objects = rt::guard(&raw mut objects);
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inobject_properties,
        Map::GetInObjectProperties(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Fast object, all inobject properties.
    let inobject_properties = (rt::len(&raw const names) * 2) as i32;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inobject_properties,
        Map::GetInObjectProperties(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Fast object, half inobject properties.
    let inobject_properties = (rt::len(&raw const names) / 2) as i32;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inobject_properties,
        Map::GetInObjectProperties(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Dictionary mode object.
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
        factory,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
    ));
    let object = Factory::NewJSObject(
        factory,
        function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
    );
    JSObject::NormalizeProperties(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".as_ptr(),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(object),
        NONE,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Global object.
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
        factory,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
    ));
    JSFunction::EnsureHasInitialMap(isolate, function);
    Map::set_instance_type(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        instance_types::JS_GLOBAL_OBJECT_TYPE,
    );
    Map::set_instance_size(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        JSGlobalObject::kHeaderSize,
    );
    Map::SetInObjectUnusedPropertyFields(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        0,
    );
    Map::SetInObjectPropertiesStartInWords_i32(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        Map::instance_size_in_words(
            JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ),
    );
    Map::set_is_prototype_map(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        true,
    );
    Map::set_is_dictionary_map(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        true,
    );
    Map::set_may_have_interesting_properties(
        JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        true,
    );
    let object = Handle::<JSObject>::new_T_172::<JSGlobalObject>(Factory::NewJSGlobalObject(factory, function));
    AddProperties(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(object),
        NONE,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    for object in rt::values(
        vector_Handle_JSObject::begin(&raw mut objects).__i_,
        vector_Handle_JSObject::end(&raw mut objects).__i_,
    ) {
        let mut name_index: usize = 0;
        while name_index < rt::len(&raw const names) {
            let name = *(&raw mut names as *mut Handle<Name>).add(name_index);
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
                    DirectHandle::<Name>::internal_new_T_674_f08ef(name)
                )),
                V8_Fatal,
                c"JSReceiver::HasProperty(isolate, object, name).FromJust()"
            );
            FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
                ft,
                Handle::<Object>::new_T_172::<JSObject>(object),
                Handle::<Object>::new_T_172::<Name>(name),
                expect_found,
            );
            name_index = name_index.wrapping_add(1);
        }
    }
    {
        let mut non_existing_names: [Handle<Name>; 7] = [
            Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_a".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_bb".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_ccc".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_dddd".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            )),
            deleted_property_name,
        ];
        for object in rt::values(
            vector_Handle_JSObject::begin(&raw mut objects).__i_,
            vector_Handle_JSObject::end(&raw mut objects).__i_,
        ) {
            let mut key_index: usize = 0;
            while key_index < rt::len(&raw const non_existing_names) {
                let name = *(&raw mut non_existing_names as *mut Handle<Name>).add(key_index);
                rt::check!(
                    !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty_Isolate_ptr(
                        isolate,
                        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
                        DirectHandle::<Name>::internal_new_T_674_f08ef(name)
                    )),
                    V8_Fatal,
                    c"!JSReceiver::HasProperty(isolate, object, name).FromJust()"
                );
                FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
                    ft,
                    Handle::<Object>::new_T_172::<JSObject>(object),
                    Handle::<Object>::new_T_172::<Name>(name),
                    expect_not_found,
                );
                key_index = key_index.wrapping_add(1);
            }
        }
    }
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
        factory,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
    ));
    let object = Factory::NewJSProxy(
        factory,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(function),
        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(*vector_Handle_JSObject::op_index(
            &raw mut objects,
            0,
        )),
        false,
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_PROXY_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSProxy>(object),
        Handle::<Object>::new_T_172::<Name>(names[0]),
        expect_bailout,
    );
    let object = Handle::<JSObject>::new_T_172::<JSGlobalProxy>(Isolate::global_proxy(isolate));
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        Handle::<Object>::new_T_172::<Name>(names[0]),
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
    rt::at_exit!(register_test_TryHasOwnProperty.p());
}

pub type TestTryHasOwnProperty_Result_ = u32;
pub const TestTryHasOwnProperty_Result__kFound: TestTryHasOwnProperty_Result_ = 0;
pub const TestTryHasOwnProperty_Result__kNotFound: TestTryHasOwnProperty_Result_ = 1;
pub const TestTryHasOwnProperty_Result__kBailout: TestTryHasOwnProperty_Result_ = 2;

pub unsafe fn TestTryGetOwnProperty() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let not_found_symbol = Factory::NewSymbol(factory, allocation_type::kOld);
    let bailout_symbol = Factory::NewSymbol(factory, allocation_type::kOld);
    {
        let object = CodeAssembler::Parameter_JSReceiver(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ce5b6.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23146.p() }),
        );
        let context = CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler);
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            m as *mut CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(if_bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bailout, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bailout = rt::guard(if_bailout);
        let map = CodeStubAssembler::LoadMap(m, TNode::<HeapObject>::new_T::<JSReceiver>(object));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(m, map);
        CodeStubAssembler::TryGetOwnProperty(
            m,
            context,
            TNode::<JSAny>::new_T::<JSReceiver>(object),
            object,
            map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            unique_name,
            if_found,
            var_value,
            if_not_found,
            if_bailout,
            CodeStubAssembler::kExpectingAnyReceiver,
        );
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            CodeAssembler::UncheckedCast::<Object, Object>(
                m as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
            ),
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Symbol>(CodeAssembler::HeapConstantNoHole::<Symbol>(
                m as *mut CodeAssembler,
                not_found_symbol,
            )),
        );
        CodeStubAssembler::Bind(m, if_bailout);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Symbol>(CodeAssembler::HeapConstantNoHole::<Symbol>(
                m as *mut CodeAssembler,
                bailout_symbol,
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let deleted_property_name = Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"deleted".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ));
    let mut names: [Handle<Name>; 17] = [
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bb".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ccc".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"esajefe".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"eeeee".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p1".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"acshw23e".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dddd".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p2".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p3".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p4".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut values: [Handle<Object>; 14] = [
        Handle::<Object>::new_T_172::<JSFunction>(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        )),
        Handle::<Object>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Object>::new_T_172::<AccessorPair>(CreateAccessorPair(
            ft,
            c"() => 188;".as_ptr(),
            c"() => 199;".as_ptr(),
        )),
        Handle::<Object>::new_T_172::<JSFunction>(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"bb".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            )),
        )),
        Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ccc".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Object>::new_T_172::<AccessorPair>(CreateAccessorPair(
            ft,
            c"() => 88;".as_ptr(),
            std::ptr::null::<i8>(),
        )),
        Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(1), isolate)),
        Handle::<Object>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Object>::new_T_172::<AccessorPair>(CreateAccessorPair(
            ft,
            std::ptr::null::<i8>(),
            c"() => 99;".as_ptr(),
        )),
        Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
            factory as *mut FactoryBase<Factory>,
            4.2,
        )),
        Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(153), isolate)),
        Handle::<Object>::new_T_172::<JSObject>(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
                factory,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
                ),
            )),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )),
        Handle::<Object>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    rt::local!(rand_gen, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    let mut objects = vector_Handle_JSObject::new();
    let _objects = rt::guard(&raw mut objects);
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
        &raw mut values as *mut Handle<Object>,
        rt::len(&raw const values),
        RandomNumberGenerator::NextInt(rand_gen),
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inobject_properties,
        Map::GetInObjectProperties(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Fast object, all inobject properties.
    let inobject_properties = (rt::len(&raw const names) * 2) as i32;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
        &raw mut values as *mut Handle<Object>,
        rt::len(&raw const values),
        RandomNumberGenerator::NextInt(rand_gen),
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inobject_properties,
        Map::GetInObjectProperties(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Fast object, half inobject properties.
    let inobject_properties = (rt::len(&raw const names) / 2) as i32;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, inobject_properties));
    let object = Factory::NewJSObjectFromMap(
        factory,
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
        &raw mut values as *mut Handle<Object>,
        rt::len(&raw const values),
        RandomNumberGenerator::NextInt(rand_gen),
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inobject_properties,
        Map::GetInObjectProperties(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"inobject_properties == object->map()->GetInObjectProperties()");
    rt::check!(
        !Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"!object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Dictionary mode object.
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
        factory,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
    ));
    let object = Factory::NewJSObject(
        factory,
        function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    AddProperties_Handle_Object_ptr(
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
        &raw mut values as *mut Handle<Object>,
        rt::len(&raw const values),
        RandomNumberGenerator::NextInt(rand_gen),
    );
    JSObject::NormalizeProperties(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".as_ptr(),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(object),
        NONE,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_7444b(&raw mut objects, object);
    // Global object.
    let object = Isolate::global_object(isolate);
    AddProperties_Handle_Object_ptr(
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSGlobalObject>(object),
        &raw mut names as *mut Handle<Name>,
        rt::len(&raw const names),
        &raw mut values as *mut Handle<Object>,
        rt::len(&raw const values),
        RandomNumberGenerator::NextInt(rand_gen),
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSGlobalObject>(object),
        DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSGlobalObject>(object),
        NONE,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::DeleteProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSGlobalObject>(object),
            DirectHandle::<Name>::internal_new_T_674_f08ef(deleted_property_name),
            language_mode::kSloppy
        )),
        V8_Fatal,
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    rt::check!(
        Map::is_dictionary_map(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
        ),
        V8_Fatal,
        c"object->map()->is_dictionary_map()"
    );
    vector_Handle_JSObject::__Cr_push_back_T_780bf(
        &raw mut objects,
        Handle::<JSObject>::new_T_172::<JSGlobalObject>(object),
    );
    // TODO(ishell): test proxy and interceptors when they are supported.

    for object in rt::values(
        vector_Handle_JSObject::begin(&raw mut objects).__i_,
        vector_Handle_JSObject::end(&raw mut objects).__i_,
    ) {
        let mut name_index: usize = 0;
        while name_index < rt::len(&raw const names) {
            let name = *(&raw mut names as *mut Handle<Name>).add(name_index);
            let expected_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                JSReceiver::GetProperty_DirectHandle_Name(
                    isolate,
                    DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
                    DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                )
                .ToHandleChecked(),
            );
            let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                FunctionTester::Call_T_T_37::<JSObject, Name>(ft, object, name).ToHandleChecked(),
            );
            rt::check!(
                Object::SameValue(
                    expected_value.internal_op_deref_const_1a7e3(),
                    value.internal_op_deref_const_1a7e3()
                ),
                V8_Fatal,
                c"Object::SameValue(*expected_value, *value)"
            );
            name_index = name_index.wrapping_add(1);
        }
    }
    {
        let mut non_existing_names: [Handle<Name>; 7] = [
            Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_a".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_bb".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_ccc".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ne_dddd".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            )),
            deleted_property_name,
        ];
        for object in rt::values(
            vector_Handle_JSObject::begin(&raw mut objects).__i_,
            vector_Handle_JSObject::end(&raw mut objects).__i_,
        ) {
            let mut key_index: usize = 0;
            while key_index < rt::len(&raw const non_existing_names) {
                let name = *(&raw mut non_existing_names as *mut Handle<Name>).add(key_index);
                let expected_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    JSReceiver::GetProperty_DirectHandle_Name(
                        isolate,
                        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
                        DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    IsUndefined(expected_value.internal_op_deref_const_1a7e3()),
                    V8_Fatal,
                    c"IsUndefined(*expected_value)"
                );
                let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    FunctionTester::Call_T_T_37::<JSObject, Name>(ft, object, name).ToHandleChecked(),
                );
                let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<Symbol>(
                    not_found_symbol.internal_op_deref_const_a21ff(),
                    value.internal_op_deref_const_1a7e3(),
                );
                rt::check!(_cmp, V8_Fatal, c"*not_found_symbol == *value");
                key_index = key_index.wrapping_add(1);
            }
        }
    }
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
        factory,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
    ));
    let object = Factory::NewJSProxy(
        factory,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(function),
        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(*vector_Handle_JSObject::op_index(
            &raw mut objects,
            0,
        )),
        false,
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_PROXY_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_37::<JSProxy, Name>(ft, object, names[0]).ToHandleChecked(),
    );
    // Proxies are not supported yet.
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<Symbol>(
        bailout_symbol.internal_op_deref_const_a21ff(),
        value.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"*bailout_symbol == *value");
    let object = Handle::<JSObject>::new_T_172::<JSGlobalProxy>(Isolate::global_proxy(isolate));
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    // Global proxies are not supported yet.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_37::<JSObject, Name>(ft, object, names[0]).ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<Symbol>(
        bailout_symbol.internal_op_deref_const_a21ff(),
        value.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_TryGetOwnProperty.p());
}

pub unsafe fn AddElement(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    index: u32,
    value: DirectHandle<Object>,
    attributes: PropertyAttributes,
) {
    JSObject::AddDataElement(isolate, object, index, value, attributes);
}

pub unsafe fn TestTryLookupElement() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let object = CodeAssembler::Parameter_HeapObject(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8a4f1.p() }),
        );
        let index = CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cea29.p() }),
            ),
        );
        let expected_result = CodeAssembler::UncheckedParameter::<MaybeObject>(m as *mut CodeAssembler, 3);
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(if_bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bailout, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bailout = rt::guard(if_bailout);
        rt::local!(if_absent, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_absent, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_absent = rt::guard(if_absent);
        let map = CodeStubAssembler::LoadMap(m, object);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(m, map);
        CodeStubAssembler::TryLookupElement(
            m,
            object,
            map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            index,
            if_found,
            if_absent,
            if_not_found,
            if_bailout,
        );
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryLookupElement_Result__kFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ac70.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_absent);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(kAbsent as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44574.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryLookupElement_Result__kNotFound as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28c60.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_bailout);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
                    m as *mut CodeAssembler,
                    Smi::FromInt(TestTryLookupElement_Result__kBailout as i32),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30cb5.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, passed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, failed);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let factory = Isolate::factory(isolate);
    let smi0 = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        isolate,
    );
    let smi1 = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
        isolate,
    );
    let smi7 = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(7).base),
        isolate,
    );
    let smi13 = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(13).base),
        isolate,
    );
    let smi42 = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
        isolate,
    );
    let expect_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryLookupElement_Result__kFound as i32).base),
        isolate,
    );
    let expect_absent = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kAbsent as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryLookupElement_Result__kNotFound as i32).base),
        isolate,
    );
    let expect_bailout = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(TestTryLookupElement_Result__kBailout as i32).base),
        isolate,
    );
    let object = Factory::NewJSArray(factory, 0, PACKED_SMI_ELEMENTS, allocation_type::kYoung);
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        1,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        PACKED_SMI_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            1
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            7
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            13
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi13,
        expect_not_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            42
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi42,
        expect_not_found,
    );
    let object = Factory::NewJSArray(factory, 0, HOLEY_SMI_ELEMENTS, allocation_type::kYoung);
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        13,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        HOLEY_SMI_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"HOLEY_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            1
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi1,
        expect_not_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            7
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            13
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            42
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi42,
        expect_not_found,
    );
    let object = Factory::NewJSArray(factory, 0, PACKED_ELEMENTS, allocation_type::kYoung);
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        1,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        PACKED_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"PACKED_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            1
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            7
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            13
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi13,
        expect_not_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            42
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi42,
        expect_not_found,
    );
    let object = Factory::NewJSArray(factory, 0, HOLEY_ELEMENTS, allocation_type::kYoung);
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        0,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(object),
        13,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        HOLEY_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            1
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi1,
        expect_not_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            7
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            13
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
            42
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSArray>(object),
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
        Utils::OpenDirectHandle_ArrayBuffer_ptr(Local::<ArrayBuffer>::op_deref(&raw const buffer), false),
        0,
        2,
        false,
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        INT32_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"INT32_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSTypedArray>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            1
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSTypedArray>(object),
        smi1,
        expect_found,
    );
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(-10), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(42), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let _backing_store = rt::scoped(ArrayBufferBase::GetBackingStore(Local::<ArrayBuffer>::op_arrow(
            &raw const buffer,
        ) as *mut ArrayBufferBase));
        ArrayBuffer::Detach_Local_Value(Local::<ArrayBuffer>::op_arrow(&raw const buffer), Local::<Value>::new())
            .Check();
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(0), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(-10), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    {
        let smi = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(42), isolate);
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Smi>(key, isolate, smi);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSTypedArray>(object),
            *key,
            LookupIterator::DEFAULT,
        );
        rt::check!(
            !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasProperty(it)),
            V8_Fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSTypedArray>(object),
            Handle::<Object>::new_T_172::<Smi>(smi),
            expect_absent,
        );
    }
    let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::string_function(isolate));
    let object = Factory::NewJSObject(
        factory,
        constructor,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> { __data_: c"ab".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ));
    JSPrimitiveWrapper::set_value(
        internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
            object,
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_arrow_const_e867b()
        .op_arrow(),
        internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<String_>(
            str_.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        13,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        FAST_STRING_WRAPPER_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"FAST_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            1
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            7
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            13
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            42
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi42,
        expect_not_found,
    );
    let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::string_function(isolate));
    let object = Factory::NewJSObject(
        factory,
        constructor,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> { __data_: c"ab".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ));
    JSPrimitiveWrapper::set_value(
        internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
            object,
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_arrow_const_e867b()
        .op_arrow(),
        internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<String_>(
            str_.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    AddElement(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        13,
        DirectHandle::<Object>::internal_new_T_674_f08ef(smi0),
        NONE,
    );
    JSObject::NormalizeElements(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(object));
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        SLOW_STRING_WRAPPER_ELEMENTS,
        Map::elements_kind(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"SLOW_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            0
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi0,
        expect_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            1
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi1,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            7
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi7,
        expect_not_found,
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            13
        )),
        V8_Fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi13,
        expect_found,
    );
    rt::check!(
        !Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::HasElement(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            42
        )),
        V8_Fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi42,
        expect_not_found,
    );
    // TODO(ishell): uncomment once NO_ELEMENTS kind is supported.
    //  {
    //    Handle<Map> map = Map::Create(isolate, 0);
    //    map->set_elements_kind(NO_ELEMENTS);
    //    Handle<JSObject> object = factory->NewJSObjectFromMap(map);
    //    CHECK_EQ(NO_ELEMENTS, object->map()->elements_kind());
    //
    //    CHECK_NOT_FOUND(object, 0);
    //    CHECK_NOT_FOUND(object, 1);
    //    CHECK_NOT_FOUND(object, 7);
    //    CHECK_NOT_FOUND(object, 13);
    //    CHECK_NOT_FOUND(object, 42);
    //  }

    let handler = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
        factory,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
    ));
    let object = Factory::NewJSProxy(
        factory,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(function),
        DirectHandle::<JSReceiver>::new_T_669::<JSArray>(handler),
        false,
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_PROXY_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSProxy>(object),
        smi0,
        expect_bailout,
    );
    let object = Handle::<JSObject>::new_T_172::<JSGlobalObject>(Isolate::global_object(isolate));
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
        smi0,
        expect_bailout,
    );
    let object = Handle::<JSObject>::new_T_172::<JSGlobalProxy>(Isolate::global_proxy(isolate));
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        ft,
        Handle::<Object>::new_T_172::<JSObject>(object),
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
    rt::at_exit!(register_test_TryLookupElement.p());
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let map = CodeAssembler::Parameter_Map(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fb9d.p() }),
        );
        let properties = CodeAssembler::Parameter_HeapObject(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29480.p() }),
        );
        let elements = CodeAssembler::Parameter_FixedArray(
            m as *mut CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67a0f.p() }),
        );
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            m,
            map,
            __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_T_389_124fd(properties),
            __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_T_389_124fd(elements),
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::GotoIfNot(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSArrayMap(m, map)),
            done,
            goto_hint::kNone,
        );
        // JS array verification requires the length field to be set.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            m,
            TNode::<HeapObject>::new_T::<JSObject>(result),
            offset_of!(JSArray, length_) as i32,
            CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0),
        );
        CodeAssembler::Goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(m, done);
        CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<JSObject>(result));
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut maps: [Handle<Map>; 2] = [
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            JSFunction::initial_map(Isolate::object_function(isolate).internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            JSFunction::initial_map(Isolate::array_function(isolate).internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
    ];
    let empty_fixed_array =
        FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>);
    let empty_property_array = DirectHandle::<PropertyArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_empty_property_array_3d890(factory as *mut FactoryBase<Factory>),
    );
    let mut i: usize = 0;
    while i < rt::len(&raw const maps) {
        let map = *(&raw mut maps as *mut Handle<Map>).add(i);
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSObject,
        >(
            FunctionTester::Call_T_T_T_37::<Map, FixedArray, FixedArray>(ft, map, empty_fixed_array, empty_fixed_array)
                .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            map.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"result->map() == *map");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<PropertyArray, PropertyArray>(
            JSReceiver::property_array(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            empty_property_array.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"result->property_array() == *empty_property_array");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<FixedArrayBase, FixedArray>(
            JSObject::elements(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            empty_fixed_array.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"result->elements() == *empty_fixed_array");
        rt::check!(
            JSReceiver::HasFastProperties(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"result->HasFastProperties()"
        );
        i = i.wrapping_add(1);
    }
    // TODO(cbruni): handle in-object properties
    let object = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&CompileRun(c"var object = {a:1,b:2, 1:1, 2:2}; object".as_ptr())) as *const Data,
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    JSObject::NormalizeProperties(isolate, object, KEEP_INOBJECT_PROPERTIES, 0, c"Normalize".as_ptr());
    let properties =
        Handle::<HeapObject>::new_T_172::<NameDictionary>(internal_handle_T_Isolate_ptr_72_3c72b::<NameDictionary>(
            JSReceiver::property_dictionary(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            isolate,
        ));
    let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        Object,
        JSObject,
    >(
        FunctionTester::Call_T_T_T_37::<Map, HeapObject, FixedArrayBase>(
            ft,
            internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                isolate,
            ),
            properties,
            internal_handle_T_Isolate_ptr_72_3c72b::<FixedArrayBase>(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        HeapObject::map(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
    );
    rt::check!(_cmp, V8_Fatal, c"result->map() == object->map()");
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<NameDictionary, NameDictionary>(
        JSReceiver::property_dictionary(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ),
        JSReceiver::property_dictionary(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"result->property_dictionary() == object->property_dictionary()");
    rt::check!(
        !JSReceiver::HasFastProperties(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ),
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
    rt::at_exit!(register_test_AllocateJSObjectFromMap.p());
}

pub unsafe fn TestAllocationFoldingCSA() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    let kNumArrays: u32 = 7;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let length = CodeStubAssembler::SmiUntag(
        m,
        CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1638e.p() }),
        ),
    );
    let result = CodeAssembler::UncheckedCast::<FixedArrayBase, FixedArray>(
        m as *mut CodeAssembler,
        CodeStubAssembler::AllocateFixedArray_IntPtrT(
            m,
            PACKED_ELEMENTS,
            length,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        ),
    );
    let mut i: u32 = 1;
    while i <= kNumArrays {
        let array_length = (i as i32).wrapping_mul(kTaggedSize);
        let array = CodeStubAssembler::AllocateByteArray(
            m,
            CodeAssembler::UintPtrConstant(m as *mut CodeAssembler, array_length as usize),
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            m,
            result,
            i.wrapping_sub(1) as i32,
            TNode::<Object>::new_T::<ByteArray>(array),
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        i = i.wrapping_add(1);
    }
    CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<FixedArray>(result));
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let fixed_array_length = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromUInt(kNumArrays), isolate);
    let result = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        Object,
        FixedArray,
    >(
        FunctionTester::Call_T_37::<Smi>(ft, fixed_array_length).ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )),
        kNumArrays,
    );
    rt::check!(_cmp, V8_Fatal, c"result->length().value() == kNumArrays");
    rt::check!(
        IsAligned_usize_i32(
            HeapObject::address(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            kTaggedSize
        ),
        V8_Fatal,
        c"IsAligned(result->address(), kTaggedSize)"
    );
    let mut prev_array = <internal_Tagged_c3d49<ByteArray>>::new();
    let mut i: u32 = 1;
    while i <= kNumArrays {
        let current_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ByteArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i.wrapping_sub(1),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            IsAligned_usize_i32(current_array.base.address(), kTaggedSize),
            V8_Fatal,
            c"IsAligned(current_array.address(), kTaggedSize)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                current_array.op_arrow() as *const FixedArrayBase,
            )),
            i.wrapping_mul(kTaggedSize as u32),
        );
        rt::check!(_cmp, V8_Fatal, c"current_array->length().value() == i * kTaggedSize");
        if i != 1 {
            // TODO(v8:13070): Align prev_array.AllocatedSize() to the allocation
            // size.
            let _cmp = CmpEQImpl_usize_usize(
                prev_array.base.address().wrapping_add(
                    <PrimitiveArrayBase<ByteArray, u8>>::internal_AllocatedSize_const_5c2e7(
                        prev_array.op_arrow() as *const PrimitiveArrayBase<ByteArray, u8>
                    ) as usize,
                ),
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
    rt::at_exit!(register_test_AllocationFoldingCSA.p());
}

/// Tests that allocation code emitted by {csa_alloc} yields ordered hash tables
/// identical to those produced by {alloc}.
pub unsafe fn TestDictionaryAllocation_NameDictionary(
    csa_alloc: *const __Cr_function_fn_f97b0,
    alloc_: *const __Cr_function_fn_01326,
    max_capacity: i32,
) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let capacity = CodeAssembler::Parameter_Smi(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_467ea.p() }),
    );
    let result =
        __Cr_function_fn_f97b0::__Cr_call_T_T_const_7d45f(csa_alloc, m, CodeStubAssembler::SmiUntag(m, capacity));
    CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<NameDictionary>(result));
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            HeapObject,
        >(
            FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(
            __Cr_function_fn_01326::__Cr_call_T_T_const_041fd(alloc_, isolate, i),
        );
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                HeapObject::address(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()) as *mut rt::c_void,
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let capacity = CodeAssembler::Parameter_Smi(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee50e.p() }),
    );
    let result =
        __Cr_function_fn_54b69::__Cr_call_T_T_const_7d45f(csa_alloc, m, CodeStubAssembler::SmiUntag(m, capacity));
    CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<OrderedHashMap>(result));
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            HeapObject,
        >(
            FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle::<OrderedHashMap>::internal_new_T_674_f08ef(
            __Cr_function_fn_42d1d::__Cr_call_T_T_const_041fd(alloc_, isolate, i),
        );
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                HeapObject::address(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()) as *mut rt::c_void,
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let capacity = CodeAssembler::Parameter_Smi(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a8a0.p() }),
    );
    let result =
        __Cr_function_fn_9cf59::__Cr_call_T_T_const_7d45f(csa_alloc, m, CodeStubAssembler::SmiUntag(m, capacity));
    CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<OrderedHashSet>(result));
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            HeapObject,
        >(
            FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle::<OrderedHashSet>::internal_new_T_674_f08ef(
            __Cr_function_fn_66bd4::__Cr_call_T_T_const_041fd(alloc_, isolate, i),
        );
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                HeapObject::address(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()) as *mut rt::c_void,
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let capacity = CodeAssembler::Parameter_Smi(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6d35.p() }),
    );
    let result =
        __Cr_function_fn_f4560::__Cr_call_T_T_const_7d45f(csa_alloc, m, CodeStubAssembler::SmiUntag(m, capacity));
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<OrderedNameDictionary>(result),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            HeapObject,
        >(
            FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(i), isolate)).ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        let dict = DirectHandle::<OrderedNameDictionary>::internal_new_T_674_f08ef(
            __Cr_function_fn_9d78a::__Cr_call_T_T_const_041fd(alloc_, isolate, i),
        );
        // Both dictionaries should be memory equal.
        let size = HeapObject::Size(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                HeapObject::address(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as *mut rt::c_void,
                HeapObject::address(result.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()) as *mut rt::c_void,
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
        rt::temp!(t_1, __Cr_function_fn_f97b0);
        rt::temp!(t_2, __Cr_function_fn_01326);
        __Cr_function_fn_f97b0::__Cr_ctor_Lambda_void_Lambda_647_4db01(t_1.p(), csa_alloc);
        TestDictionaryAllocation_NameDictionary(
            t_1.live(),
            {
                __Cr_function_fn_01326::__Cr_ctor_Lambda_void_Lambda_647_2268f(t_2.p(), alloc_);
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
    rt::at_exit!(register_test_AllocateNameDictionary.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateNameDictionary_Lambda_2159 {
    pub _empty: u8,
}

impl TestAllocateNameDictionary_Lambda_2159 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<NameDictionary> {
        CodeStubAssembler::AllocateNameDictionary_TNode_IntPtrT(
            m,
            cap,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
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
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<NameDictionary> {
        NameDictionary::New_Isolate(isolate, capacity, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
    }
}

pub unsafe fn TestAllocateOrderedNameDictionary() {
    let csa_alloc = TestAllocateOrderedNameDictionary_Lambda_2169 { _empty: 0 };
    let alloc_ = TestAllocateOrderedNameDictionary_Lambda_2172 { _empty: 0 };
    {
        rt::temp!(t_1, __Cr_function_fn_f4560);
        rt::temp!(t_2, __Cr_function_fn_9d78a);
        __Cr_function_fn_f4560::__Cr_ctor_Lambda_void_Lambda_647_49b4f(t_1.p(), csa_alloc);
        TestDictionaryAllocation_OrderedNameDictionary(
            t_1.live(),
            {
                __Cr_function_fn_9d78a::__Cr_ctor_Lambda_void_Lambda_647_9c29c(t_2.p(), alloc_);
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
    rt::at_exit!(register_test_AllocateOrderedNameDictionary.p());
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
        cap: TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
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
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedNameDictionary> {
        OrderedNameDictionary::Allocate(isolate, capacity, allocation_type::kYoung).ToHandleChecked()
    }
}

pub unsafe fn TestAllocateOrderedHashSet() {
    // ignoring capacitites, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashSet_Lambda_2180 { _empty: 0 };
    let alloc_ = TestAllocateOrderedHashSet_Lambda_2183 { _empty: 0 };
    {
        rt::temp!(t_1, __Cr_function_fn_9cf59);
        rt::temp!(t_2, __Cr_function_fn_66bd4);
        __Cr_function_fn_9cf59::__Cr_ctor_Lambda_void_Lambda_647_b9717(t_1.p(), csa_alloc);
        TestDictionaryAllocation_OrderedHashSet(
            t_1.live(),
            {
                __Cr_function_fn_66bd4::__Cr_ctor_Lambda_void_Lambda_647_79ee8(t_2.p(), alloc_);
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
    rt::at_exit!(register_test_AllocateOrderedHashSet.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashSet_Lambda_2180 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashSet_Lambda_2180 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedHashSet> {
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
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedHashSet> {
        OrderedHashSet::Allocate_Isolate(isolate, kInitialCapacity, allocation_type::kYoung).ToHandleChecked()
    }
}

pub unsafe fn TestAllocateOrderedHashMap() {
    // ignoring capacities, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashMap_Lambda_2192 { _empty: 0 };
    let alloc_ = TestAllocateOrderedHashMap_Lambda_2195 { _empty: 0 };
    {
        rt::temp!(t_1, __Cr_function_fn_54b69);
        rt::temp!(t_2, __Cr_function_fn_42d1d);
        __Cr_function_fn_54b69::__Cr_ctor_Lambda_void_Lambda_647_e2828(t_1.p(), csa_alloc);
        TestDictionaryAllocation_OrderedHashMap(
            t_1.live(),
            {
                __Cr_function_fn_42d1d::__Cr_ctor_Lambda_void_Lambda_647_9107d(t_2.p(), alloc_);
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
    rt::at_exit!(register_test_AllocateOrderedHashMap.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashMap_Lambda_2192 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashMap_Lambda_2192 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedHashMap> {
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
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedHashMap> {
        OrderedHashMap::Allocate_Isolate(isolate, kInitialCapacity, allocation_type::kYoung).ToHandleChecked()
    }
}

pub unsafe fn TestPopAndReturnFromJSBuiltinWithStackParameters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumStackParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumStackParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        CodeAssembler::PopAndReturn(
            m as *mut CodeAssembler,
            CodeStubAssembler::SmiUntag(
                m,
                CodeAssembler::Parameter_Smi(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14407.p() }),
                ),
            )
            .to_Node_ptr(),
            CodeAssembler::SmiConstant_Tagged_Smi(m as *mut CodeAssembler, Smi::FromInt(1234)).to_Node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    CodeAssemblerTester::GenerateCode(asm_tester);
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
    rt::at_exit!(register_test_PopAndReturnFromJSBuiltinWithStackParameters.p());
}

pub unsafe fn TestPopAndReturnFromTFCBuiltinWithStackParameters() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFC-style builtin with stack arguments.
    // For the testing purposes we need any interface descriptor that has at
    // least one argument passed on stack.
    let _cmp = CmpLTImpl_i32_i32(
        0,
        StaticCallInterfaceDescriptor::<FlattenIntoArrayWithMapFnDescriptor>::internal_GetStackParameterCount_aa171::<
            { FlattenIntoArrayWithMapFnDescriptor::kParameterCount },
            { FlattenIntoArrayWithMapFnDescriptor::kMaxRegisterParams },
        >(),
    );
    rt::check!(_cmp, V8_Fatal, c"0 < Descriptor::GetStackParameterCount()");
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        asm_tester,
        isolate,
        &FlattenIntoArrayWithMapFnDescriptor::new().base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        CodeAssembler::PopAndReturn(
            m as *mut CodeAssembler,
            CodeStubAssembler::SmiUntag(
                m,
                CodeAssembler::Parameter_Smi(
                    m as *mut CodeAssembler,
                    0,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a854c.p() }),
                ),
            )
            .to_Node_ptr(),
            CodeAssembler::SmiConstant_Tagged_Smi(m as *mut CodeAssembler, Smi::FromInt(1234)).to_Node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    CodeAssemblerTester::GenerateCode(asm_tester);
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
    rt::at_exit!(register_test_PopAndReturnFromTFCBuiltinWithStackParameters.p());
}

pub unsafe fn MakeConstantNode_Object(m: *mut CodeStubAssembler, value: Handle<Object>) -> TNode<Object> {
    if Is_Smi_Object(value) {
        return TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            Smi::ToInt(value.internal_op_deref_const_2e33d()),
        ));
    }
    TNode::<Object>::new_T::<HeapObject>(CodeAssembler::HeapConstantNoHole_HeapObject(
        m as *mut CodeAssembler,
        internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(value, SourceLocation::CurrentIfDebug()),
    ))
}

pub unsafe fn MakeConstantNode_Smi(m: *mut CodeStubAssembler, value: Handle<Smi>) -> TNode<Smi> {
    CodeAssembler::SmiConstant(
        m as *mut CodeAssembler,
        Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_dc0a4().base)),
    )
}

pub unsafe fn MakeConstantNode_JSAny(m: *mut CodeStubAssembler, value: Handle<JSAny>) -> TNode<JSAny> {
    if Is_Smi_JSAny(value) {
        return TNode::<JSAny>::new_T::<Smi>(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            Smi::ToInt(value.internal_op_deref_const_fd519().base),
        ));
    }
    TNode::<JSAny>::new_T::<JSAnyNotSmi>(CodeAssembler::HeapConstantNoHole::<JSAnyNotSmi>(
        m as *mut CodeAssembler,
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSAnyNotSmi>(value, SourceLocation::CurrentIfDebug()),
    ))
}

/// Builds a CSA function that calls |target| function with given arguments
/// |number_of_iterations| times and checks that the stack pointer values before
/// the calls and after the calls are the same.
/// Then this new function is called multiple times.
pub unsafe fn CallFunctionWithStackPointerChecks_Handle_Smi_490e(
    isolate: *mut Isolate,
    mut expected_result: Handle<Object>,
    mut target: Handle<JSAny>,
    mut receiver: Handle<JSAny>,
    mut args: Handle<Smi>,
    mut args_6: Handle<Smi>,
    mut args_7: Handle<Smi>,
    mut args_8: Handle<Smi>,
) {
    // Setup CSA for creating TFJ-style builtin.
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let mut context = CodeAssembler::Parameter_Context(
            m as *mut CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4bff5.p() }),
        );
        // GetStackPointer is available only when V8_CC_GNU is defined.
        let get_stack_ptr = CodeAssembler::ExternalConstant(
            m as *mut CodeAssembler,
            ExternalReference::Create_usize(
                rt::fn_address(GetStackPointer as unsafe fn() -> usize),
                ExternalReference::BUILTIN_CALL,
            ),
        );
        // CSA doesn't have instructions for reading current stack pointer value,
        // so we use a C function that returns address of its local variable.
        // This is a good-enough approximation for the stack pointer.
        let type_intptr = MachineType::IntPtr();
        let stack_pointer0 = CodeAssembler::UncheckedCast_Node_ptr::<WordT>(
            m as *mut CodeAssembler,
            CodeAssembler::CallCFunction(
                m as *mut CodeAssembler,
                get_stack_ptr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
            ),
        );
        // CSA::CallCFunction() aligns stack pointer before the call, so off-by one
        // errors will not be detected. In order to handle this we do the calls in a
        // loop in order to exaggerate the effect of potentially broken stack
        // pointer so that the GetStackPointer function will be able to notice it.
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                m,
                CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 0),
                CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 153),
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_81114(
                        t_1.p(),
                        CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda {
                            m,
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
        let stack_pointer1 = CodeAssembler::UncheckedCast_Node_ptr::<WordT>(
            m as *mut CodeAssembler,
            CodeAssembler::CallCFunction(
                m as *mut CodeAssembler,
                get_stack_ptr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
            ),
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeAssembler::WordEqual(m as *mut CodeAssembler, stack_pointer0, stack_pointer1),
        );
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 42)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        1,
    );
    let _ft = rt::guard(ft);
    let mut result = DirectHandle::<Object>::new();
    for _ in 0..100i32 {
        result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(42), result.internal_op_deref_const_1a7e3());
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == *result");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda {
    pub m: *mut CodeStubAssembler,
    pub context: *mut TNode<Context>,
    pub target: *mut Handle<JSAny>,
    pub receiver: *mut Handle<JSAny>,
    pub args_4: *mut Handle<Smi>,
    pub args_5: *mut Handle<Smi>,
    pub args_6: *mut Handle<Smi>,
    pub args_7: *mut Handle<Smi>,
    pub expected_result: *mut Handle<Object>,
}

impl CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let result =
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call_TNode_Context_TNode_JSAny_TNode_JSAny_T_T_T_T_5::<
                Smi,
            >(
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
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(result),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(MakeConstantNode_Object(
                    (*this).m,
                    *(*this).expected_result,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4885.p() }),
            ),
        );
    }
}

pub unsafe fn TestPopAndReturnConstant() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(asm_tester);
    let kFormalParams: i32 = 0;
    let kActualParams: i32 = 4 + kJSArgcReceiverSlots;
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                m as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(argc),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, kActualParams)),
            ),
        );
        let pop_count = kActualParams;
        CodeAssembler::PopAndReturn(
            m as *mut CodeAssembler,
            CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, pop_count as isize).to_Node_ptr(),
            CodeAssembler::SmiConstant(m as *mut CodeAssembler, 1234).to_Node_ptr(),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kFormalParams,
    );
    let _ft = rt::guard(ft);
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle::<JSAny>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let expected_result = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1234), isolate);
    // Pass kActualParams arguments.
    CallFunctionWithStackPointerChecks_Handle_Smi_490e(
        isolate,
        Handle::<Object>::new_T_172::<Smi>(expected_result),
        Handle::<JSAny>::new_T_172::<JSFunction>((*ft).function),
        receiver,
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(3), isolate),
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(4), isolate),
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
    rt::at_exit!(register_test_PopAndReturnConstant.p());
}

pub unsafe fn TestPopAndReturnVariable() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(asm_tester);
    let kFormalParams: i32 = 0;
    let kActualParams: i32 = 4 + kJSArgcReceiverSlots;
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                m as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(argc),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, kActualParams)),
            ),
        );
        let pop_count = kActualParams;
        CodeAssembler::PopAndReturn(
            m as *mut CodeAssembler,
            CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, pop_count as isize).to_Node_ptr(),
            CodeAssembler::SmiConstant(m as *mut CodeAssembler, 1234).to_Node_ptr(),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kFormalParams,
    );
    let _ft = rt::guard(ft);
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle::<JSAny>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let expected_result = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1234), isolate);
    // Pass kActualParams arguments.
    CallFunctionWithStackPointerChecks_Handle_Smi_490e(
        isolate,
        Handle::<Object>::new_T_172::<Smi>(expected_result),
        Handle::<JSAny>::new_T_172::<JSFunction>((*ft).function),
        receiver,
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(3), isolate),
        Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(4), isolate),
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
    rt::at_exit!(register_test_PopAndReturnVariable.p());
}

pub unsafe fn TestOneToTwoByteStringCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        m,
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84d1e.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8be56.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 5),
        String_::ONE_BYTE_ENCODING,
        String_::TWO_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*m).base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let string1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"abcde".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    let mut array: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2 = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        base_ArrayVector_T_243_ac2ff::<u16, 5>(&raw mut array).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call_T_T_37::<String_, String_>(ft, string1, string2);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _cmp = CmpEQImpl_u8_u16(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(2),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(3),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(4),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
    rt::at_exit!(register_test_OneToTwoByteStringCopy.p());
}

pub unsafe fn TestOneToOneByteStringCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        m,
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_493b5.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_22abf.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 5),
        String_::ONE_BYTE_ENCODING,
        String_::ONE_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*m).base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let string1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"abcde".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2 = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        base_ArrayVector_T_243_ac2ff::<u8, 5>(&raw mut array).to_Vector_const_u8_u8(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call_T_T_37::<String_, String_>(ft, string1, string2);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(2),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(3),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(4),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
    rt::at_exit!(register_test_OneToOneByteStringCopy.p());
}

pub unsafe fn TestOneToOneByteStringCopyNonZeroStart() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        m,
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6add1.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_412b7.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 3),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 2),
        String_::ONE_BYTE_ENCODING,
        String_::ONE_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*m).base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let string1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"abcde".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2 = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        base_ArrayVector_T_243_ac2ff::<u8, 5>(&raw mut array).to_Vector_const_u8_u8(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call_T_T_37::<String_, String_>(ft, string1, string2);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_16181(
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(_cmp, V8_Fatal, c"100 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]");
    let _cmp = CmpEQImpl_i32_u8(
        101,
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(_cmp, V8_Fatal, c"101 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]");
    let _cmp = CmpEQImpl_i32_u8(
        102,
        *SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
    rt::at_exit!(register_test_OneToOneByteStringCopyNonZeroStart.p());
}

pub unsafe fn TestTwoToTwoByteStringCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, StringBuiltinsAssembler);
    StringBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    StringBuiltinsAssembler::CopyStringCharacters_String_(
        m,
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1f5d4.p() }),
        ),
        CodeAssembler::Parameter_String_(
            &raw mut (*m).base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0146f.p() }),
        ),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 0),
        CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 5),
        String_::TWO_BYTE_ENCODING,
        String_::TWO_BYTE_ENCODING,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*m).base.base_CodeAssembler,
            Smi::FromInt(0),
        )),
    );
    let mut array1: [u16; 5] = [2000, 2001, 2002, 2003, 2004];
    let string1 = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        base_ArrayVector_T_243_ac2ff::<u16, 5>(&raw mut array1).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut array2: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2 = Factory::NewStringFromTwoByte(
        Isolate::factory(isolate),
        base_ArrayVector_T_243_ac2ff::<u16, 5>(&raw mut array2).to_Vector_const_u16_u16(),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call_T_T_37::<String_, String_>(ft, string1, string2);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(2),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(3),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = base_CmpEQImpl_T_T_424_eb435(
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string1,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        )
        .add(4),
        *SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                string2,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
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
    rt::at_exit!(register_test_TwoToTwoByteStringCopy.p());
}

pub unsafe fn TestArguments() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        rt::local!(arguments, CodeStubArguments);
        CodeStubArguments::ctor(arguments, m, argc);
        CodeStubAssembler::FastCheck(
            m,
            CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<JSAny>(CodeStubArguments::AtIndex(arguments, 0)),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 12)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f367.p() }),
            ),
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<JSAny>(CodeStubArguments::AtIndex(arguments, 1)),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 13)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_837e0.p() }),
            ),
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<JSAny>(CodeStubArguments::AtIndex(arguments, 2)),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 14)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e848a.p() }),
            ),
        );
        CodeStubArguments::PopAndReturn(arguments, CodeStubArguments::GetReceiver(arguments));
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_T_37::<Smi, Smi, Smi>(
            ft,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
        )
        .ToHandleChecked(),
    );
    // When calling with undefined object as the receiver, the CallFunction
    // builtin swaps it to the global proxy object.
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<JSGlobalProxy>(
        Isolate::global_proxy(isolate).internal_op_deref_const_a21ff(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_Handle_Smi_9e0b(
            ft,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<JSGlobalProxy>(
        Isolate::global_proxy(isolate).internal_op_deref_const_a21ff(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_Handle_Smi_87ec(
            ft,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(16), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(17), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(18), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(19), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<JSGlobalProxy>(
        Isolate::global_proxy(isolate).internal_op_deref_const_a21ff(),
        result.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_Arguments.p());
}

pub unsafe fn TestArgumentsForEach() {
    let isolate = CcTest::InitIsolateOnce();
    // Setup CSA for creating TFJ-style builtin.
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallInterfaceDescriptor_ref(
        asm_tester,
        isolate,
        &JSTrampolineDescriptor::new().base.base.base,
        c"test".as_ptr(),
    );
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        rt::local!(arguments, CodeStubArguments);
        CodeStubArguments::ctor(arguments, m, argc);
        rt::local!(sum, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(sum, m as *mut CodeAssembler);
        let _sum = rt::guard(sum);
        let list = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[sum as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(m as *const CodeAssembler),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(sum, CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0));
        {
            rt::temp!(t_1, __Cr_function_fn_12ddf);
            __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_4fcd0(
                t_1.p(),
                TestArgumentsForEach_Lambda { sum, m },
            );
            CodeStubArguments::ForEach_ZoneVector_CodeAssemblerVariable_ptr_ref(
                arguments,
                &raw const list,
                t_1.live(),
                TNode::<IntPtrT>::new(),
                TNode::<IntPtrT>::new(),
            );
        }
        CodeStubArguments::PopAndReturn(
            arguments,
            TNode::<JSAny>::new_T::<Smi>(TypedCodeAssemblerVariable::<Smi>::value(sum)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_T_37::<Smi, Smi, Smi>(
            ft,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp =
        CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(Smi::FromInt(12 + 13 + 14), result.internal_op_deref_const_1a7e3());
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(12 + 13 + 14) == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_Handle_Smi_9e0b(
            ft,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
        Smi::FromInt(12 + 13 + 14 + 15),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(12 + 13 + 14 + 15) == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_Handle_Smi_87ec(
            ft,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(12), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(13), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(14), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(15), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(16), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(17), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(18), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(19), isolate),
        )
        .ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
        Smi::FromInt(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19),
        result.internal_op_deref_const_1a7e3(),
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
    rt::at_exit!(register_test_ArgumentsForEach.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArgumentsForEach_Lambda {
    pub sum: *mut TypedCodeAssemblerVariable<Smi>,
    pub m: *mut CodeStubAssembler,
}

impl TestArgumentsForEach_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            (*this).sum,
            CodeStubAssembler::SmiAdd(
                (*this).m,
                TypedCodeAssemblerVariable::<Smi>::value((*this).sum),
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    rt::local!(if_active, CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(if_active, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _if_active = rt::guard(if_active);
    rt::local!(if_not_active, CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(if_not_active, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _if_not_active = rt::guard(if_not_active);
    CodeAssembler::Branch_TNode_IntegralT(
        m as *mut CodeAssembler,
        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDebugActive(m)),
        if_active,
        if_not_active,
        branch_hint::kNone,
    );
    CodeStubAssembler::Bind(m, if_active);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(m)),
    );
    CodeStubAssembler::Bind(m, if_not_active);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(m)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    rt::check!(!Debug::is_active(Isolate::debug(isolate)), V8_Fatal, c"!isolate->debug()->is_active()");
    let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    let debug_is_active = ExternalReference::address(&ExternalReference::debug_is_active_address(isolate)) as *mut bool;
    // Cheat to enable debug (TODO: do this properly).
    *debug_is_active = true;
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<True>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(),
        result.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_IsDebugActive.p());
}

/// Ensure that the kShortBuiltinCallsOldSpaceSizeThreshold constant can be used
/// for detecting whether the machine has >= 4GB of physical memory by checking
/// the max old space size.
///
/// Not on Android as short builtins do not depend on RAM on this platform, see
/// comment in isolate.cc.
pub unsafe fn TestShortBuiltinCallsThreshold() {
    let kPhysicalMemoryThreshold: usize = 4 * GB as usize;
    // If the physical memory is < kPhysicalMemoryThreshold then the old space
    // size must be below the kShortBuiltinCallsOldSpaceThreshold.
    let physical_memory = kPhysicalMemoryThreshold.wrapping_sub(MB as usize);
    let mut old = Heap::OldGenerationSizeFromPhysicalMemory(physical_memory);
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
    rt::at_exit!(register_test_ShortBuiltinCallsThreshold.p());
}

pub unsafe fn TestCallBuiltin() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let receiver = CodeAssembler::Parameter_Object(
        &raw mut (*m).base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41452.p() }),
    );
    let name = CodeAssembler::Parameter_Name(
        &raw mut (*m).base.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_317e2.p() }),
    );
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let value = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Name, Object>(
        &raw mut (*m).base.base_CodeAssembler,
        builtin::GetProperty,
        TNode::<Object>::new_T::<Context>(context),
        receiver,
        name,
    );
    CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, value);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let factory = Isolate::factory(isolate);
    let name = Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ));
    let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    let object = Factory::NewJSObjectWithNullProto(factory);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        DirectHandle::<Name>::internal_new_T_674_f08ef(name),
        value,
        NONE,
    );
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_37::<JSObject, Name>(ft, object, name).ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_5af9(value.internal_op_deref_const_1a7e3(), result.internal_op_deref_const_1a7e3());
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
    rt::at_exit!(register_test_CallBuiltin.p());
}

pub unsafe fn TestTailCallBuiltin() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let receiver = CodeAssembler::Parameter_Object(
        &raw mut (*m).base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db616.p() }),
    );
    let name = CodeAssembler::Parameter_Name(
        &raw mut (*m).base.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f132a.p() }),
    );
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<Object, Name>(
        &raw mut (*m).base.base_CodeAssembler,
        builtin::GetProperty,
        TNode::<Object>::new_T::<Context>(context),
        receiver,
        name,
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let factory = Isolate::factory(isolate);
    let name = Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ));
    let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(153).base),
        isolate,
    );
    let object = Factory::NewJSObjectWithNullProto(factory);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        DirectHandle::<Name>::internal_new_T_674_f08ef(name),
        value,
        NONE,
    );
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_37::<JSObject, Name>(ft, object, name).ToHandleChecked(),
    );
    let _cmp = CmpEQImpl_5af9(value.internal_op_deref_const_1a7e3(), result.internal_op_deref_const_1a7e3());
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
    rt::at_exit!(register_test_TailCallBuiltin.p());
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
        o1: Handle<Object>,
        o2: Handle<Object>,
        o3: Handle<Object>,
        o4: Handle<Object>,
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
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSArray>(array),
            0,
            DirectHandle::<Object>::new_T_669::<Smi>(DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(1),
                isolate,
            )),
            kDontThrow,
        )
        .Check();
        Object::SetElement(
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSArray>(array),
            1,
            DirectHandle::<Object>::new_T_669::<Smi>(DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(2),
                isolate,
            )),
            kDontThrow,
        )
        .Check();
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            args,
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                (Self::kNumParams + kJSArgcReceiverSlots) as isize,
            ),
        );
        rt::local!(arg_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            arg_index,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _arg_index = rt::guard(arg_index);
        rt::local!(bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(bailout, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _bailout = rt::guard(bailout);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            arg_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        let length = CodeStubAssembler::BuildAppendJSArray_CodeStubArguments_ptr(
            this as *mut CodeStubAssembler,
            (*this).kind_,
            CodeAssembler::HeapConstantNoHole::<JSArray>(&raw mut (*this).base.base_CodeAssembler, array),
            args,
            arg_index,
            bailout,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(length),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, bailout);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                this as *mut CodeStubAssembler,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(arg_index),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                ),
            )),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(csa_tester)),
            Self::kNumParams,
        );
        let _ft = rt::guard(ft);
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_Handle_Object_22b1(ft, o1, o2, o3, o4).ToHandleChecked(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            (*this).kind_,
            JSObject::GetElementsKind(array.internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
        );
        rt::check!(_cmp, V8_Fatal, c"kind_ == array->GetElementsKind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            result_size,
            Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size == i::Cast<Smi>(*result).value()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            result_size,
            Smi::ToInt(JSArray::length(array.internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size == Smi::ToInt(array->length())");
        let mut obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetElement(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(array), 2)
                .ToHandleChecked(),
        );
        let undefined_value = DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base,
            isolate,
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 3 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.internal_op_deref_const_e170f().base)
            } else {
                o1.internal_op_deref_const_2e33d()
            },
            obj.internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 3 ? *undefined_value : *o1 == *obj");
        obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetElement(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(array), 3)
                .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 4 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.internal_op_deref_const_e170f().base)
            } else {
                o2.internal_op_deref_const_2e33d()
            },
            obj.internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 4 ? *undefined_value : *o2 == *obj");
        obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetElement(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(array), 4)
                .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 5 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.internal_op_deref_const_e170f().base)
            } else {
                o3.internal_op_deref_const_2e33d()
            },
            obj.internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"result_size < 5 ? *undefined_value : *o3 == *obj");
        obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetElement(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(array), 5)
                .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_5af9(
            if result_size < 6 {
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.internal_op_deref_const_e170f().base)
            } else {
                o4.internal_op_deref_const_2e33d()
            },
            obj.internal_op_deref_const_1a7e3(),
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
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, Self);
        Self::ctor(m, CodeAssemblerTester::state(asm_tester), kind);
        let _m = rt::guard(m);
        Self::TestAppendJSArrayImpl(
            m,
            isolate,
            asm_tester,
            Handle::<Object>::new_Tagged_Object_Isolate_ptr(o1, isolate),
            Handle::<Object>::new_Tagged_Object_Isolate_ptr(o2, isolate),
            Handle::<Object>::new_Tagged_Object_Isolate_ptr(o3, isolate),
            Handle::<Object>::new_Tagged_Object_Isolate_ptr(o4, isolate),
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastElement.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastElementGrow.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastSmiElement.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastSmiElementGrow.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastSmiElementObject.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastSmiElementObjectGrow.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastDoubleElements.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastDoubleElementsGrow.p());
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
    rt::at_exit!(register_test_BuildAppendJSArrayFastDoubleElementsObject.p());
}

pub unsafe fn CustomPromiseHook_plain(p0: PromiseHookType, p1: usize, p2: usize) {
    CustomPromiseHook(p0, rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn CustomPromiseHook(type_: PromiseHookType, promise: Local<Promise>, parentPromise: Local<Value>) {}

pub unsafe fn TestIsPromiseHookEnabled() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(
            m,
            CodeStubAssembler::IsIsolatePromiseHookEnabledOrHasAsyncEventDelegate(m),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    Isolate::SetPromiseHook(isolate, Some(CustomPromiseHook_plain));
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<True>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    Isolate::SetPromiseHook(isolate, None);
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_IsPromiseHookEnabled.p());
}

pub unsafe fn TestNewJSPromise() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<JSPromise>(promise),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsJSPromise(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsJSPromise(*result)");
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
    rt::at_exit!(register_test_NewJSPromise.p());
}

pub unsafe fn TestNewJSPromise2() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_PromiseState(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        Promise::kRejected,
        TNode::<JSAny>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, 1)),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<JSPromise>(promise),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsJSPromise(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsJSPromise(*result)");
    let js_promise =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSPromise>(result, SourceLocation::CurrentIfDebug());
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        Promise::kRejected,
        JSPromise::status(js_promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::Promise::kRejected == js_promise->status()");
    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
        Smi::FromInt(1),
        JSPromise::result(js_promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(1) == js_promise->result()");
    rt::check!(
        !JSPromise::has_handler(js_promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
    rt::at_exit!(register_test_NewJSPromise2.p());
}

pub unsafe fn TestIsSymbol() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let symbol = CodeAssembler::Parameter_HeapObject(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_73018.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(
            m,
            TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
                symbol,
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Symbol>(ft, Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld))
            .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<True>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<InternalizedString>(
            ft,
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_IsSymbol.p());
}

pub unsafe fn TestIsPrivateSymbol() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let symbol = CodeAssembler::Parameter_HeapObject(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7d878.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(
            m,
            TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
                symbol,
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Symbol>(ft, Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld))
            .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<InternalizedString>(
            ft,
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Symbol>(
            ft,
            Factory::NewPrivateSymbol(Isolate::factory(isolate), allocation_type::kOld),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<True>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).true_value(),
        result.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_IsPrivateSymbol.p());
}

pub unsafe fn TestPromiseHasHandler() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(
            m as *mut CodeStubAssembler,
            TorqueGeneratedExportedMacrosAssembler::PromiseHasHandler(
                &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
                promise,
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        result.internal_op_deref_const_1a7e3(),
    );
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
    rt::at_exit!(register_test_PromiseHasHandler.p());
}

pub unsafe fn TestCreatePromiseResolvingFunctionsContext() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(m as *mut CodeStubAssembler, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    let promise_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctionsContext(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        promise,
        CodeAssembler::BooleanConstant(&raw mut (*m).base.base_CodeAssembler, false),
        native_context,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Context>(promise_context),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
    rt::check!(IsContext(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsContext(*result)");
    let context_js =
        internal_Cast_T_SourceLocation_520_cef79::<Object, Context>(result, SourceLocation::CurrentIfDebug());
    let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_c2ac7::<ScopeInfo>(
        Isolate::root(isolate, root_index::kEmptyScopeInfo),
        Context::scope_info(context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<NativeContext, NativeContext>(
        Isolate::native_context(isolate).internal_op_deref_const_a21ff(),
        Context::native_context(context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->native_context() == context_js->native_context()");
    rt::check!(
        IsJSPromise(Context::GetNoCell(
            context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kPromiseIfNotResolvedSlot as i32
        )),
        V8_Fatal,
        c"IsJSPromise( context_js->GetNoCell(PromiseBuiltins::kPromiseIfNotResolvedSlot))"
    );
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_636df::<False>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value(),
        Context::GetNoCell(
            context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kDebugEventSlot as i32,
        ),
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
    rt::at_exit!(register_test_CreatePromiseResolvingFunctionsContext.p());
}

pub unsafe fn TestCreatePromiseResolvingFunctions() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(m as *mut CodeStubAssembler, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    let funcs = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctions(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        promise,
        CodeAssembler::BooleanConstant(&raw mut (*m).base.base_CodeAssembler, false),
        native_context,
    );
    let resolve = funcs.resolve;
    let reject = funcs.reject;
    let kSize = CodeAssembler::IntPtrConstant(&raw mut (*m).base.base_CodeAssembler, 2);
    let arr = <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
        FixedArrayBase,
    >(
        &raw mut (*m).base.base_CodeAssembler,
        CodeStubAssembler::AllocateFixedArray_IntPtrT(
            m as *mut CodeStubAssembler,
            PACKED_ELEMENTS,
            kSize,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        ),
        rt::EMPTY.as_ptr(),
    ));
    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
        m as *mut CodeStubAssembler,
        arr,
        0,
        TNode::<Object>::new_T::<JSFunction>(resolve),
        UPDATE_WRITE_BARRIER,
        check_bounds::kAlways,
    );
    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
        m as *mut CodeStubAssembler,
        arr,
        1,
        TNode::<Object>::new_T::<JSFunction>(reject),
        UPDATE_WRITE_BARRIER,
        check_bounds::kAlways,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<FixedArray>(arr),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsFixedArray(result_obj.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsFixedArray(*result_obj)");
    let result_arr =
        internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(result_obj, SourceLocation::CurrentIfDebug());
    rt::check!(
        IsJSFunction(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result_arr.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            0
        )),
        V8_Fatal,
        c"IsJSFunction(result_arr->get(0))"
    );
    rt::check!(
        IsJSFunction(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result_arr.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_CreatePromiseResolvingFunctions.p());
}

pub unsafe fn TestNewElementsCapacity() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
            m,
            CodeStubAssembler::CalculateNewElementsCapacity_IntPtrT(
                m,
                CodeStubAssembler::SmiUntag(
                    m,
                    CodeAssembler::Parameter_Smi(
                        m as *mut CodeAssembler,
                        1,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_229a6.p(),
                        }),
                    ),
                ),
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    let mut result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1025), isolate);
    result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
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
    rt::at_exit!(register_test_NewElementsCapacity.p());
}

pub unsafe fn TestNewElementsCapacitySmi() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::CalculateNewElementsCapacity_Smi(
            m,
            CodeAssembler::UncheckedParameter::<Smi>(m as *mut CodeAssembler, 1),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(0), isolate);
    let mut result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1025), isolate);
    result_obj = FunctionTester::CallChecked::<Smi>(ft, test_value).internal_op_deref_const_d0b72();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        result_obj.value(),
        JSObject::NewElementsCapacity(test_value.internal_op_deref_const_dc0a4().value() as u32) as i32,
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
    rt::at_exit!(register_test_NewElementsCapacitySmi.p());
}

pub unsafe fn TestAllocateRootFunctionWithContext() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(m as *mut CodeStubAssembler, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    let promise_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctionsContext(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        context,
        promise,
        CodeAssembler::BooleanConstant(&raw mut (*m).base.base_CodeAssembler, false),
        native_context,
    );
    let resolve = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
        m as *mut CodeStubAssembler,
        root_index::kPromiseCapabilityDefaultResolveSharedFun,
        promise_context,
        __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<JSFunction>(resolve),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsJSFunction(result_obj.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsJSFunction(*result_obj)");
    let fun =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(result_obj, SourceLocation::CurrentIfDebug());
    let _cmp = base_CmpEQImpl_T_T_424_7c839::<PropertyArray, PropertyArray>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_property_array(),
        JSReceiver::property_array(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).empty_property_array() == fun->property_array()");
    let _cmp = base_CmpEQImpl_T_T_424_7c839::<FixedArray, FixedArrayBase>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
        JSObject::elements(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
    );
    rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(isolate).empty_fixed_array() == fun->elements()");
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<FeedbackCell, FeedbackCell>(
        FactoryBase::<Factory>::internal_many_closures_cell_60126(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )
        .internal_op_deref_const_a21ff(),
        JSFunction::raw_feedback_cell(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->factory()->many_closures_cell() == fun->raw_feedback_cell()");
    rt::check!(
        !JSFunction::has_prototype_slot(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!fun->has_prototype_slot()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
        Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate))
            .internal_op_deref_const_a21ff(),
        JSFunction::shared(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == fun->shared()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Code, Code>(
        SharedFunctionInfo::GetCode(
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        ),
        JSFunction::code(
            fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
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
    rt::at_exit!(register_test_AllocateRootFunctionWithContext.p());
}

pub unsafe fn TestCreatePromiseGetCapabilitiesExecutorContext() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, PromiseBuiltinsAssembler);
    PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let native_context = CodeStubAssembler::LoadNativeContext(m as *mut CodeStubAssembler, context);
    let capability = TorqueGeneratedExportedMacrosAssembler::CreatePromiseCapability(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        TNode_Union_JSReceiver_Undefined::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
        TNode_Union_JSFunction_Undefined::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
        TNode_Union_JSFunction_Undefined::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    let executor_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseCapabilitiesExecutorContext(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        native_context,
        capability,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Context>(executor_context),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Undefined>(
            ft,
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
        .ToHandleChecked(),
    );
    rt::check!(IsContext(result_obj.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsContext(*result_obj)");
    let context_js =
        internal_Cast_T_SourceLocation_520_cef79::<Object, Context>(result_obj, SourceLocation::CurrentIfDebug());
    let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
        PromiseBuiltins::kCapabilitiesContextLength,
        Context::length(context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"PromiseBuiltins::kCapabilitiesContextLength == context_js->length()");
    let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_c2ac7::<ScopeInfo>(
        Isolate::root(isolate, root_index::kEmptyScopeInfo),
        Context::scope_info(context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<NativeContext, NativeContext>(
        Isolate::native_context(isolate).internal_op_deref_const_a21ff(),
        Context::native_context(context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"*isolate->native_context() == context_js->native_context()");
    rt::check!(
        IsPromiseCapability(Context::GetNoCell(
            context_js.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
    rt::at_exit!(register_test_CreatePromiseGetCapabilitiesExecutorContext.p());
}

pub unsafe fn TestNewPromiseCapability() {
    let isolate = CcTest::InitIsolateOnce();
    {
        // Builtin Promise
        let kNumParams: i32 = 0;
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, PromiseBuiltinsAssembler);
        PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
        let native_context = CodeStubAssembler::LoadNativeContext(m as *mut CodeStubAssembler, context);
        let promise_constructor = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::PROMISE_FUNCTION_INDEX as i32,
        );
        let debug_event =
            TNode::<True>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(m as *mut CodeStubAssembler));
        let capability = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, True, Object>(
            &raw mut (*m).base.base_CodeAssembler,
            builtin::NewPromiseCapability,
            TNode::<Object>::new_T::<Context>(context),
            promise_constructor,
            debug_event,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, capability);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let _ft = rt::guard(ft);
        let result_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
        rt::check!(
            IsPromiseCapability(result_obj.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsPromiseCapability(*result_obj)"
        );
        let result = internal_Cast_T_SourceLocation_520_cef79::<Object, PromiseCapability>(
            result_obj,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            IsJSPromise_Tagged_HeapObject(
                PromiseCapability::promise(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsJSPromise(result->promise())"
        );
        rt::check!(
            IsJSFunction(PromiseCapability::resolve(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->resolve())"
        );
        rt::check!(
            IsJSFunction(PromiseCapability::reject(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->reject())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
            Factory::promise_capability_default_reject_shared_fun(Isolate::factory(isolate))
                .internal_op_deref_const_a21ff(),
            JSFunction::shared(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSFunction>(
                    PromiseCapability::reject(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*isolate->factory()->promise_capability_default_reject_shared_fun() == Cast<JSFunction>(result->reject())->shared()");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate))
                .internal_op_deref_const_a21ff(),
            JSFunction::shared(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSFunction>(
                    PromiseCapability::resolve(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == Cast<JSFunction>(result->resolve())->shared()");
        let mut callbacks: [Handle<JSFunction>; 2] = [
            internal_handle_T_Isolate_ptr_72_3c72b::<JSFunction>(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSFunction>(
                    PromiseCapability::resolve(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            internal_handle_T_Isolate_ptr_72_3c72b::<JSFunction>(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSFunction>(
                    PromiseCapability::reject(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        ];
        for callback in rt::each_in(&raw mut callbacks) {
            let callback_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<Context, Context>(
                    JSFunction::context((*callback).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_c2ac7::<ScopeInfo>(
                Isolate::root(isolate, root_index::kEmptyScopeInfo),
                Context::scope_info(callback_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == callback_context->scope_info()");
            let _cmp = base_CmpEQImpl_T_T_424_f628d::<NativeContext, NativeContext>(
                Isolate::native_context(isolate).internal_op_deref_const_a21ff(),
                Context::native_context(callback_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"*isolate->native_context() == callback_context->native_context()");
            let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                PromiseBuiltins::kPromiseContextLength,
                Context::length(callback_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"PromiseBuiltins::kPromiseContextLength == callback_context->length()");
            let _cmp = CmpEQImpl_ca60(
                Context::GetNoCell(
                    callback_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    PromiseBuiltins::kPromiseIfNotResolvedSlot as i32,
                ),
                PromiseCapability::promise(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"callback_context->GetNoCell( PromiseBuiltins::kPromiseIfNotResolvedSlot) == result->promise()"
            );
        }
    }
    {
        // Custom Promise
        let kNumParams: i32 = 1;
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester_2 = rt::guard(asm_tester);
        rt::local!(m, PromiseBuiltinsAssembler);
        PromiseBuiltinsAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m_2 = rt::guard(m);
        let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
        let constructor = CodeAssembler::Parameter_Object(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ed77.p() }),
        );
        let debug_event =
            TNode::<True>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(m as *mut CodeStubAssembler));
        let capability = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, True, Object>(
            &raw mut (*m).base.base_CodeAssembler,
            builtin::NewPromiseCapability,
            TNode::<Object>::new_T::<Context>(context),
            constructor,
            debug_event,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, capability);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let _ft_2 = rt::guard(ft);
        let constructor_fn = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(Utils::OpenHandle_Data_ptr(Local::<Value>::op_deref(&CompileRun(c"(function FakePromise(executor) {  var self = this;  function resolve(value) { self.resolvedValue = value; }  function reject(reason) { self.rejectedReason = reason; }  executor(resolve, reject);})".as_ptr())) as *const Data, false), SourceLocation::CurrentIfDebug());
        let result_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(
            FunctionTester::Call_T_37::<JSFunction>(ft, constructor_fn).ToHandleChecked(),
        );
        rt::check!(
            IsPromiseCapability(result_obj.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsPromiseCapability(*result_obj)"
        );
        let result = internal_Cast_T_SourceLocation_520_cef79::<Object, PromiseCapability>(
            result_obj,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            IsJSObject_Tagged_HeapObject(
                PromiseCapability::promise(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsJSObject(result->promise())"
        );
        let promise = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Undefined>, JSObject>(
                PromiseCapability::promise(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let _cmp = CmpEQImpl_cfbb(
            JSFunction::prototype_or_initial_map(
                constructor_fn.internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
            HeapObject::map(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        rt::check!(_cmp, V8_Fatal, c"constructor_fn->prototype_or_initial_map(kAcquireLoad) == promise->map()");
        rt::check!(
            IsJSFunction(PromiseCapability::resolve(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->resolve())"
        );
        rt::check!(
            IsJSFunction(PromiseCapability::reject(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
            V8_Fatal,
            c"IsJSFunction(result->reject())"
        );
        let resolved_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"resolvedStr".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let rejected_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"rejectedStr".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let mut argv1: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<String_>(resolved_str)];
        let mut ret_ = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Execution::Call(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    PromiseCapability::resolve(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                )),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut argv1)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .ToHandleChecked(),
        );
        let prop1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(promise),
                c"resolvedValue".as_ptr(),
            )
            .ToHandleChecked(),
        );
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<String_>(
            resolved_str.internal_op_deref_const_6bcd5(),
            prop1.internal_op_deref_const_1a7e3(),
        );
        rt::check!(_cmp, V8_Fatal, c"*resolved_str == *prop1");
        let mut argv2: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<String_>(rejected_str)];
        ret_ = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Execution::Call(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    PromiseCapability::reject(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                )),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut argv2)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .ToHandleChecked(),
        );
        let prop2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(promise),
                c"rejectedReason".as_ptr(),
            )
            .ToHandleChecked(),
        );
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_242ab::<String_>(
            rejected_str.internal_op_deref_const_6bcd5(),
            prop2.internal_op_deref_const_1a7e3(),
        );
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
    rt::at_exit!(register_test_NewPromiseCapability.p());
}

pub unsafe fn TestDirectMemoryTest8BitWord32Immediate() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let mut buffer: [i8; 8] = [1, 2, 4, 8, 17, 33, 65, 127];
    let element_count: i32 = 8;
    rt::local!(bad, CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(bad, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(bad);
    let buffer_node = CodeAssembler::PointerConstant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::LoadBufferData_Uint8T(m, buffer_node, i as i32);
            let masked = TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                m as *mut CodeAssembler,
                TNode::<Int32T>::new_T::<Uint8T>(loaded),
                CodeAssembler::Int32Constant(m as *mut CodeAssembler, *(&raw mut buffer as *mut i8).add(j) as i32),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(m, bad);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, FunctionTester::CallChecked_Smi(ft).internal_op_deref_const_d0b72().value());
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
    rt::at_exit!(register_test_DirectMemoryTest8BitWord32Immediate.p());
}

pub unsafe fn TestDirectMemoryTest16BitWord32Immediate() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let mut buffer: [i16; 8] = [156, 2234, 4544, 8444, 1723, 3888, 658, 1278];
    let element_count: i32 = 8;
    rt::local!(bad, CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(bad, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(bad);
    let buffer_node = CodeAssembler::PointerConstant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded =
                CodeStubAssembler::LoadBufferData_Uint16T(m, buffer_node, i.wrapping_mul(size_of::<i16>()) as i32);
            let masked = TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                m as *mut CodeAssembler,
                TNode::<Int32T>::new_T::<Uint16T>(loaded),
                CodeAssembler::Int32Constant(m as *mut CodeAssembler, *(&raw mut buffer as *mut i16).add(j) as i32),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(m, bad);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, FunctionTester::CallChecked_Smi(ft).internal_op_deref_const_d0b72().value());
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
    rt::at_exit!(register_test_DirectMemoryTest16BitWord32Immediate.p());
}

pub unsafe fn TestDirectMemoryTest8BitWord32() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let mut buffer: [i8; 10] = [1, 2, 4, 8, 17, 33, 65, 127, 67, 38];
    let element_count: i32 = 10;
    rt::local!(bad, CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(bad, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(bad);
    rt::local!(constants, [TNode<Uint32T>; 10]);
    rt::construct_array(constants as *mut TNode<Uint32T>, rt::len(constants), |e_1| *e_1 = TNode::<Uint32T>::new());
    let buffer_node = CodeAssembler::PointerConstant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        *(constants as *mut TNode<Uint32T>).add(i) =
            TNode::<Uint32T>::new_T::<Uint8T>(CodeStubAssembler::LoadBufferData_Uint8T(m, buffer_node, i as i32));
    }
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::LoadBufferData_Uint8T(m, buffer_node, i as i32);
            let mut masked = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                m as *mut CodeAssembler,
                TNode::<Uint32T>::new_T::<Uint8T>(loaded),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
            masked = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                m as *mut CodeAssembler,
                *(constants as *mut TNode<Uint32T>).add(i),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(m, bad);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, FunctionTester::CallChecked_Smi(ft).internal_op_deref_const_d0b72().value());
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
    rt::at_exit!(register_test_DirectMemoryTest8BitWord32.p());
}

pub unsafe fn TestDirectMemoryTest16BitWord32() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let mut buffer: [i16; 10] = [1, 2, 4, 8, 12345, 33, 65, 255, 67, 3823];
    let element_count: i32 = 10;
    rt::local!(bad, CodeAssemblerLabel);
    CodeAssemblerLabel::ctor(bad, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    let _bad = rt::guard(bad);
    rt::local!(constants, [TNode<Uint32T>; 10]);
    rt::construct_array(constants as *mut TNode<Uint32T>, rt::len(constants), |e_1| *e_1 = TNode::<Uint32T>::new());
    let buffer_node1 = CodeAssembler::PointerConstant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        *(constants as *mut TNode<Uint32T>).add(i) = TNode::<Uint32T>::new_T::<Uint16T>(
            CodeStubAssembler::LoadBufferData_Uint16T(m, buffer_node1, i.wrapping_mul(size_of::<i16>()) as i32),
        );
    }
    let buffer_node2 = CodeAssembler::PointerConstant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let mut loaded =
                CodeStubAssembler::LoadBufferData_Uint16T(m, buffer_node1, i.wrapping_mul(size_of::<i16>()) as i32);
            let mut masked = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                m as *mut CodeAssembler,
                TNode::<Uint32T>::new_T::<Uint16T>(loaded),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
            // Force a memory access relative to a high-number register.
            loaded =
                CodeStubAssembler::LoadBufferData_Uint16T(m, buffer_node2, i.wrapping_mul(size_of::<i16>()) as i32);
            masked = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                m as *mut CodeAssembler,
                TNode::<Uint32T>::new_T::<Uint16T>(loaded),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
            masked = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                m as *mut CodeAssembler,
                *(constants as *mut TNode<Uint32T>).add(i),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            } else {
                CodeAssembler::GotoIf(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(m as *mut CodeAssembler, 0)),
                    )),
                    bad,
                    goto_hint::kNone,
                );
            }
        }
    }
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::Bind(m, bad);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, FunctionTester::CallChecked_Smi(ft).internal_op_deref_const_d0b72().value());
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
    rt::at_exit!(register_test_DirectMemoryTest16BitWord32.p());
}

pub unsafe fn TestLoadJSArrayElementsMap() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let context = CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler);
        let native_context = CodeStubAssembler::LoadNativeContext(m, context);
        let mut kind = CodeStubAssembler::SmiToInt32(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba70d.p() }),
            ),
        );
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadJSArrayElementsMap_TNode_Int32T(
                m,
                kind,
                native_context,
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut kind: i32 = 0;
    while kind <= HOLEY_DOUBLE_ELEMENTS as i32 {
        let csa_result = FunctionTester::CallChecked::<Map>(ft, handle_Smi(Smi::FromInt(kind), isolate));
        let elements_kind = kind as ElementsKind;
        let result = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::GetInitialJSArrayMap(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                elements_kind,
            ),
            isolate,
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            csa_result.internal_op_deref_const_6bcd5(),
            result.internal_op_deref_const_6bcd5(),
        );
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
    rt::at_exit!(register_test_LoadJSArrayElementsMap.p());
}

pub unsafe fn TestIsWhiteSpaceOrLineTerminator() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        // Returns true if whitespace, false otherwise.
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsWhiteSpaceOrLineTerminator(
                &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler::UncheckedCast::<Int32T, Uint16T>(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::SmiToInt32(
                        m,
                        CodeAssembler::Parameter_Smi(
                            m as *mut CodeAssembler,
                            1,
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_27baa.p(),
                            }),
                        ),
                    ),
                ),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, if_true);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(m)),
        );
        CodeStubAssembler::Bind(m, if_false);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(m)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut true_value = FunctionTester::true_value(ft);
    let mut false_value = FunctionTester::false_value(ft);
    for c in 0..0xFFFFu16 {
        let expected_value =
            DirectHandle::<Object>::internal_new_T_674_f08ef(*if IsWhiteSpaceOrLineTerminator(c as u32) {
                &raw mut true_value
            } else {
                &raw mut false_value
            });
        FunctionTester::CheckCall_DirectHandle_Object_Handle_Object(
            ft,
            expected_value,
            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(c as i32), isolate)),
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
    rt::at_exit!(register_test_IsWhiteSpaceOrLineTerminator.p());
}

pub unsafe fn TestBranchIfNumberRelationalComparison() {
    let isolate = CcTest::InitIsolateOnce();
    let f = Isolate::factory(isolate);
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        rt::local!(return_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(return_true, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _return_true = rt::guard(return_true);
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(return_false, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _return_false = rt::guard(return_false);
        CodeStubAssembler::BranchIfNumberRelationalComparison(
            m,
            operation::kGreaterThanOrEqual,
            CodeAssembler::Parameter_Number(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e84b.p() }),
            ),
            CodeAssembler::Parameter_Number(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_faac2.p() }),
            ),
            return_true,
            return_false,
        );
        CodeStubAssembler::Bind(m, return_true);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(m, return_false);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(m as *mut CodeAssembler, false)),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckTrue(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
    );
    FunctionTester::CheckTrue(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
    );
    FunctionTester::CheckTrue(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
    );
    FunctionTester::CheckFalse(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
    );
    FunctionTester::CheckFalse(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
    );
    FunctionTester::CheckTrue(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
    );
    FunctionTester::CheckTrue(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
    );
    FunctionTester::CheckFalse(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
    );
    FunctionTester::CheckTrue(
        ft,
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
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
    rt::at_exit!(register_test_BranchIfNumberRelationalComparison.p());
}

pub unsafe fn TestIsNumberArrayIndex() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let number = CodeAssembler::Parameter_Number(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_543b9.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                m,
                CodeAssembler::UncheckedCast::<BoolT, Int32T>(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::IsNumberArrayIndex(m, number),
                ),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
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
    while i < rt::len(&raw const indices) {
        let index = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                *(&raw mut indices as *mut f64).add(i),
            ),
        );
        let mut array_index: u32 = 0;
        let _cmp = CmpEQImpl_bool_bool(
            Object::ToArrayIndex(index.internal_op_deref_const_2e33d(), &raw mut array_index),
            FunctionTester::CallChecked_Smi_Handle_Object(ft, index).internal_op_deref_const_d0b72().value() == 1,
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
    rt::at_exit!(register_test_IsNumberArrayIndex.p());
}

pub unsafe fn TestNumberMinMax() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester_min, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester_min, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_min = rt::guard(asm_tester_min);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester_min));
        let _m = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::NumberMin(
                m,
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8482b.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36458.p() }),
                ),
            )),
        );
    }
    rt::local!(ft_min, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft_min,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester_min)),
        kNumParams,
    );
    let _ft_min = rt::guard(ft_min);
    rt::local!(asm_tester_max, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester_max, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_max = rt::guard(asm_tester_max);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester_max));
        let _m_2 = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::NumberMax(
                m,
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23d9a.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_18657.p() }),
                ),
            )),
        );
    }
    rt::local!(ft_max, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft_max,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester_max)),
        kNumParams,
    );
    let _ft_max = rt::guard(ft_max);
    // Test smi values.
    let smi_1 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    let smi_2 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    let smi_5 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(5), isolate);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FunctionTester::CallChecked_Handle_Smi::<Smi>(ft_min, smi_1, smi_2).internal_op_deref_const_d0b72().value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_min.CallChecked<Smi>(smi_1, smi_2)).value() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FunctionTester::CallChecked_Handle_Smi::<Smi>(ft_min, smi_2, smi_1).internal_op_deref_const_d0b72().value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_min.CallChecked<Smi>(smi_2, smi_1)).value() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FunctionTester::CallChecked_Handle_Smi::<Smi>(ft_max, smi_1, smi_2).internal_op_deref_const_d0b72().value(),
        2,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_max.CallChecked<Smi>(smi_1, smi_2)).value() == 2");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FunctionTester::CallChecked_Handle_Smi::<Smi>(ft_max, smi_2, smi_1).internal_op_deref_const_d0b72().value(),
        2,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_max.CallChecked<Smi>(smi_2, smi_1)).value() == 2");
    // Test double values.
    let double_a = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 2.5),
    );
    let double_b = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 3.5),
    );
    let nan = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, f64::NAN),
    );
    let infinity = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, f64::INFINITY),
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_min, double_a, double_b)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_a, double_b)->value() == 2.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_min, double_b, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_b, double_a)->value() == 2.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_min, infinity, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(infinity, double_a)->value() == 2.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_min, double_a, infinity)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(double_a, infinity)->value() == 2.5");
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_min, nan, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_min.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_min, double_a, nan)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_min.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_max, double_a, double_b)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(double_a, double_b)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_max, double_b, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(double_b, double_a)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_max, infinity, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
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
            FunctionTester::CallChecked_HeapNumber_5e13(ft_max, double_a, infinity)
                .op_arrow()
                .internal_op_arrow_const_e867b()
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
            FunctionTester::CallChecked_HeapNumber_5e13(ft_max, nan, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_max.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    rt::check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_max, double_a, nan)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow()
        )),
        V8_Fatal,
        c"std::isnan(ft_max.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    // Mixed smi/double values.
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(ft_max, smi_1, double_b)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(smi_1, double_b)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(ft_max, double_b, smi_1)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_max.CallChecked<HeapNumber>(double_b, smi_1)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(ft_min, smi_5, double_b)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_min.CallChecked<HeapNumber>(smi_5, double_b)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(ft_min, double_b, smi_5)
                .op_arrow()
                .internal_op_arrow_const_e867b()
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
    rt::at_exit!(register_test_NumberMinMax.p());
}

pub unsafe fn TestNumberAddSub() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester_add, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester_add, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_add = rt::guard(asm_tester_add);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester_add));
        let _m = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::NumberAdd(
                m,
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_273ac.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_321d2.p() }),
                ),
            )),
        );
    }
    rt::local!(ft_add, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft_add,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester_add)),
        kNumParams,
    );
    let _ft_add = rt::guard(ft_add);
    rt::local!(asm_tester_sub, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester_sub, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester_sub = rt::guard(asm_tester_sub);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester_sub));
        let _m_2 = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::NumberSub(
                m,
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1defc.p() }),
                ),
                CodeAssembler::Parameter_Number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f1fa.p() }),
                ),
            )),
        );
    }
    rt::local!(ft_sub, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft_sub,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester_sub)),
        kNumParams,
    );
    let _ft_sub = rt::guard(ft_sub);
    // Test smi values.
    let smi_1 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
    let smi_2 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FunctionTester::CallChecked_Handle_Smi::<Smi>(ft_add, smi_1, smi_2).internal_op_deref_const_d0b72().value(),
        3,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_add.CallChecked<Smi>(smi_1, smi_2)).value() == 3");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        FunctionTester::CallChecked_Handle_Smi::<Smi>(ft_sub, smi_2, smi_1).internal_op_deref_const_d0b72().value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*ft_sub.CallChecked<Smi>(smi_2, smi_1)).value() == 1");
    // Test double values.
    let double_a = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 2.5),
    );
    let double_b = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 3.0),
    );
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_add, double_a, double_b)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        5.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_add.CallChecked<HeapNumber>(double_a, double_b)->value() == 5.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_5e13(ft_sub, double_a, double_b)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        -0.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_sub.CallChecked<HeapNumber>(double_a, double_b)->value() == -.5");
    // Test overflow.
    let smi_max = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(Smi::kMaxValue), isolate);
    let smi_min = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(Smi::kMinValue), isolate);
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_Handle_Smi::<HeapNumber>(ft_add, smi_max, smi_1)
                .op_arrow()
                .internal_op_arrow_const_e867b()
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
            FunctionTester::CallChecked_Handle_Smi::<HeapNumber>(ft_sub, smi_min, smi_1)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        Smi::kMinValue as f64 - 1.0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"ft_sub.CallChecked<HeapNumber>(smi_min, smi_1)->value() == static_cast<double>(Smi::kMinValue) - 1"
    );
    // Test mixed smi/double values.
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(ft_add, smi_1, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_add.CallChecked<HeapNumber>(smi_1, double_a)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(ft_add, double_a, smi_1)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_add.CallChecked<HeapNumber>(double_a, smi_1)->value() == 3.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_f264(ft_sub, smi_1, double_a)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        -1.5,
    );
    rt::check!(_cmp, V8_Fatal, c"ft_sub.CallChecked<HeapNumber>(smi_1, double_a)->value() == -1.5");
    let _cmp = CmpEQImpl_f64_f64(
        HeapNumber::value(
            FunctionTester::CallChecked_HeapNumber_c78c(ft_sub, double_a, smi_1)
                .op_arrow()
                .internal_op_arrow_const_e867b()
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
    rt::at_exit!(register_test_NumberAddSub.p());
}

pub unsafe fn TestCloneEmptyFixedArray() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::CloneFixedArray(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1c07.p() }),
                ),
                <Flags<i32>>::base_new_T_a7beb(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArraysDontCopyCOW,
                ),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == result->length().value()");
    let _cmp =
        base_CmpEQImpl_T_T_424_f628d::<FixedArray, FixedArray>(
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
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
    rt::at_exit!(register_test_CloneEmptyFixedArray.p());
}

pub unsafe fn TestCloneFixedArray() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::CloneFixedArray(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d609.p() }),
                ),
                <Flags<i32>>::base_new_T_a7beb(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArraysDontCopyCOW,
                ),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        5,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"5u == result->length().value()");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        )),
        V8_Fatal,
        c"IsTheHole(result->get(0))"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(1)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2
        )),
        V8_Fatal,
        c"IsTheHole(result->get(2))"
    );
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3
        )),
        V8_Fatal,
        c"IsTheHole(result->get(3))"
    );
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_CloneFixedArray.p());
}

pub unsafe fn TestCloneFixedArrayCOW() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::CloneFixedArray(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34d3e.p() }),
                ),
                <Flags<i32>>::base_new_T_a7beb(
                    code_stub_assembler_extract_fixed_array_flag::kAllFixedArraysDontCopyCOW,
                ),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    HeapObject::set_map(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
        isolate,
        <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map(),
        ),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<FixedArray, FixedArray>(source.internal_op_deref_const_a21ff(), result);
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
    rt::at_exit!(register_test_CloneFixedArrayCOW.p());
}

pub unsafe fn TestExtractFixedArrayCOWForceCopy() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let mut flags = <Flags<i32>>::base_new_c6769();
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        let constant = __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_T_389_124fd(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            0,
        ));
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::ExtractFixedArray_Smi(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4502a.p() }),
                ),
                constant,
                __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    HeapObject::set_map(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
        isolate,
        <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map(),
        ),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpNEImpl_0ad5(source.internal_op_deref_const_a21ff(), result);
    rt::check!(_cmp, V8_Fatal, c"*source != result");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        5,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"5u == result->length().value()");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        )),
        V8_Fatal,
        c"IsTheHole(result->get(0))"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(1)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2
        )),
        V8_Fatal,
        c"IsTheHole(result->get(2))"
    );
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3
        )),
        V8_Fatal,
        c"IsTheHole(result->get(3))"
    );
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_ExtractFixedArrayCOWForceCopy.p());
}

pub unsafe fn TestExtractFixedArraySimple() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let mut flags = <Flags<i32>>::base_new_c6769();
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kDontCopyCOW,
        );
        let p1_untagged = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4b67.p() }),
            ),
        ));
        let p2_untagged = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                3,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fb26.p() }),
            ),
        ));
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdf5c.p() }),
                ),
                p1_untagged,
                p2_untagged,
                __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_T_37::<FixedArray, Smi, Smi>(
            ft,
            source,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        )
        .ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_ExtractFixedArraySimple.p());
}

pub unsafe fn TestExtractFixedArraySimpleSmiConstant() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let mut flags = <Flags<i32>>::base_new_c6769();
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kDontCopyCOW,
        );
        let constant_1 = __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_T_389_124fd(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            1,
        ));
        let constant_2 = __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_T_389_124fd(CodeAssembler::SmiConstant(
            m as *mut CodeAssembler,
            2,
        ));
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::ExtractFixedArray_Smi(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a291.p() }),
                ),
                constant_1,
                constant_2,
                __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_ExtractFixedArraySimpleSmiConstant.p());
}

pub unsafe fn TestExtractFixedArraySimpleIntPtrConstant() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let mut flags = <Flags<i32>>::base_new_c6769();
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays,
        );
        <Flags<i32>>::base_op_or_assign_T_4c4fb(
            &raw mut flags,
            code_stub_assembler_extract_fixed_array_flag::kDontCopyCOW,
        );
        let constant_1 = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeAssembler::IntPtrConstant(
            m as *mut CodeAssembler,
            1,
        ));
        let constant_2 = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeAssembler::IntPtrConstant(
            m as *mut CodeAssembler,
            2,
        ));
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f758b.p() }),
                ),
                constant_1,
                constant_2,
                __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_ExtractFixedArraySimpleIntPtrConstant.p());
}

pub unsafe fn TestExtractFixedArraySimpleIntPtrConstantNoDoubles() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let constant_1 = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeAssembler::IntPtrConstant(
            m as *mut CodeAssembler,
            1,
        ));
        let constant_2 = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeAssembler::IntPtrConstant(
            m as *mut CodeAssembler,
            2,
        ));
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1b13.p() }),
                ),
                constant_1,
                constant_2,
                __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                <Flags<i32>>::base_new_T_a7beb(code_stub_assembler_extract_fixed_array_flag::kFixedArrays),
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<FixedArray>(ft, source).ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
    rt::at_exit!(register_test_ExtractFixedArraySimpleIntPtrConstantNoDoubles.p());
}

pub unsafe fn TestExtractFixedArraySimpleIntPtrParameters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let p1_untagged = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8d4c.p() }),
            ),
        ));
        let p2_untagged = __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                3,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45bee.p() }),
            ),
        ));
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<FixedArrayBase>(CodeStubAssembler::ExtractFixedArray_IntPtrT(
                m,
                CodeAssembler::Parameter_FixedArrayBase(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3487.p() }),
                ),
                p1_untagged,
                p2_untagged,
                __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                <Flags<i32>>::base_new_T_a7beb(code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays),
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let source = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        allocation_type::kYoung,
    );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        source.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::FromInt(1234),
    );
    let result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_T_37::<FixedArray, Smi, Smi>(
            ft,
            source,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        )
        .ToHandleChecked(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
        result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            result.op_arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == result->length().value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value(),
        1234,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(result->get(0)).value() == 1234");
    rt::check!(
        IsTheHole(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            result.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        V8_Fatal,
        c"IsTheHole(result->get(1))"
    );
    let source_double = internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedDoubleArray>(
        FactoryBase::<Factory>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            5,
            allocation_type::kYoung,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    FixedDoubleArray::set(source_double.internal_op_arrow_const_e867b().op_arrow(), 0, 1e01);
    FixedDoubleArray::set(source_double.internal_op_arrow_const_e867b().op_arrow(), 1, 11.0);
    FixedDoubleArray::set(source_double.internal_op_arrow_const_e867b().op_arrow(), 2, 12.0);
    FixedDoubleArray::set(source_double.internal_op_arrow_const_e867b().op_arrow(), 3, 13.0);
    FixedDoubleArray::set(source_double.internal_op_arrow_const_e867b().op_arrow(), 4, 14.0);
    let double_result_raw = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_T_T_37::<FixedDoubleArray, Smi, Smi>(
            ft,
            source_double,
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate),
            Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate),
        )
        .ToHandleChecked(),
    );
    let double_result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedDoubleArray>(
        double_result_raw.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            double_result.op_arrow() as *const FixedArrayBase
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
    rt::at_exit!(register_test_ExtractFixedArraySimpleIntPtrParameters.p());
}

pub unsafe fn TestSingleInputPhiElimination() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        rt::local!(temp1, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(temp1, m as *mut CodeAssembler);
        let _temp1 = rt::guard(temp1);
        rt::local!(temp2, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(temp2, m as *mut CodeAssembler);
        let _temp2 = rt::guard(temp2);
        rt::local!(temp_label, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            temp_label,
            m as *mut CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[temp1 as *mut CodeAssemblerVariable, temp2 as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _temp_label = rt::guard(temp_label);
        rt::local!(end_label, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            end_label,
            m as *mut CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[temp1 as *mut CodeAssemblerVariable, temp2 as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end_label = rt::guard(end_label);
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            temp1,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fb4dd.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            temp2,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ed4b4.p() }),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeAssembler::Parameter_Object(
                    m as *mut CodeAssembler,
                    0,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d83c6.p() }),
                )),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeAssembler::Parameter_Object(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b654.p() }),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afd8b.p() }),
            )),
            end_label,
            temp_label,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m, temp_label);
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            temp1,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0491c.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            temp2,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee624.p() }),
            ),
        );
        CodeAssembler::Goto(m as *mut CodeAssembler, end_label);
        CodeStubAssembler::Bind(m, end_label);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            CodeAssembler::UncheckedCast::<Smi, Object>(
                m as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(temp1),
            ),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Generating code without an assert is enough to make sure that the
    // single-input phi is properly eliminated.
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
    rt::at_exit!(register_test_SingleInputPhiElimination.p());
}

pub unsafe fn TestIsDoubleElementsKind() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(ft_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(ft_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _ft_tester = rt::guard(ft_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(ft_tester));
        let _m = rt::guard(m);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                m,
                CodeAssembler::UncheckedCast::<BoolT, Int32T>(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::IsDoubleElementsKind_TNode_Int32T(
                        m,
                        CodeStubAssembler::SmiToInt32(
                            m,
                            CodeAssembler::Parameter_Smi(
                                m as *mut CodeAssembler,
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
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(ft_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(PACKED_DOUBLE_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
        .value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(HOLEY_DOUBLE_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
        .value(),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(HOLEY_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
        .value(),
        0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(PACKED_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
        .value(),
        0,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(PACKED_SMI_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
        .value(),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(PACKED_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(HOLEY_SMI_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
        .value(),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Smi>(
            FunctionTester::Call_T_37::<Smi>(
                ft,
                Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(DICTIONARY_ELEMENTS as i32), isolate),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_op_deref_const_dc0a4()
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
    rt::at_exit!(register_test_IsDoubleElementsKind.p());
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
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let str_ = CodeAssembler::Parameter_String_(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9184e.p() }),
    );
    let context = CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler);
    let index = CodeAssembler::SmiConstant(m as *mut CodeAssembler, 2);
    if mode == call_jump_mode::kCall {
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<String_, Smi, Object>(
                m as *mut CodeAssembler,
                builtin::StringRepeat,
                TNode::<Object>::new_T::<Context>(context),
                str_,
                index,
            ),
        );
    } else {
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<String_, Smi>(
            m as *mut CodeAssembler,
            builtin::StringRepeat,
            TNode::<Object>::new_T::<Context>(context),
            str_,
            index,
        );
    }
    let mut options = AssemblerOptions::Default_(isolate);
    options.builtin_call_jump_mode = builtin_call_jump_mode;
    options.isolate_independent_code = false;
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = FunctionTester::Call_T_37::<String_>(ft, CcTest::MakeString(c"abcdef".as_ptr()));
    rt::check!(
        String_::Equals_Isolate_ptr(
            isolate,
            DirectHandle::<String_>::internal_new_T_674_f08ef(CcTest::MakeString(c"abcdefabcdef".as_ptr())),
            DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                String_,
            >(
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
    rt::at_exit!(register_test_TestCallBuiltinAbsolute.p());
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
    rt::at_exit!(register_test_TestCallBuiltinPCRelative.p());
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
    rt::at_exit!(register_test_TestCallBuiltinIndirect.p());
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
    rt::at_exit!(register_test_TestTailCallBuiltinAbsolute.p());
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
    rt::at_exit!(register_test_TestTailCallBuiltinPCRelative.p());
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
    rt::at_exit!(register_test_TestTailCallBuiltinIndirect.p());
}

pub unsafe fn TestInstructionSchedulingCallerSavedRegisters() {
    // This is a regression test for v8:9775, where TF's instruction scheduler
    // incorrectly moved pure operations in between an ArchSaveCallerRegisters and
    // an ArchRestoreCallerRegisters instruction.
    let old_turbo_instruction_scheduling = (*v8_flags.p()).turbo_instruction_scheduling.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbo_instruction_scheduling, true);
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let x = CodeStubAssembler::SmiUntag(
        m,
        CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_11a08.p() }),
        ),
    );
    let y = TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
        m as *mut CodeAssembler,
        CodeAssembler::WordShr_TNode_IntPtrT(m as *mut CodeAssembler, x, 1),
        CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 1),
    ));
    let isolate_ptr = CodeAssembler::ExternalConstant(m as *mut CodeAssembler, ExternalReference::isolate_address());
    CodeAssembler::CallCFunctionWithCallerSavedRegisters_T::<ExternalReference, Smi, Smi>(
        m as *mut CodeAssembler,
        CodeAssembler::ExternalConstant(
            m as *mut CodeAssembler,
            ExternalReference::smi_lexicographic_compare_function(),
        )
        .to_Node_ptr(),
        MachineType::Int32(),
        save_fp_regs_mode::kSave,
        __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
        __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Smi>>(
            MachineType::TaggedSigned(),
            CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0),
        ),
        __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Smi>>(
            MachineType::TaggedSigned(),
            CodeAssembler::SmiConstant(m as *mut CodeAssembler, 0),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
            m,
            CodeAssembler::Signed(
                m as *mut CodeAssembler,
                CodeAssembler::WordOr(m as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(x), y),
            ),
        )),
    );
    let options = AssemblerOptions::Default_(isolate);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let input = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 8.0),
    );
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call_Handle_Object(ft, input));
    rt::check!(
        IsSmi_Tagged_Object(result.ToHandleChecked().internal_op_deref_const_1a7e3()),
        V8_Fatal,
        c"IsSmi(*result.ToHandleChecked())"
    );
    let _cmp = CmpEQImpl_f64_i32(
        Object::NumberValue_Tagged_Object(result.ToHandleChecked().internal_op_deref_const_1a7e3()),
        13,
    );
    rt::check!(_cmp, V8_Fatal, c"Object::NumberValue(*result.ToHandleChecked()) == 13");
    FlagValue::<bool>::Set_bool(
        &raw mut (*v8_flags.p()).turbo_instruction_scheduling,
        old_turbo_instruction_scheduling,
    );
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
    rt::at_exit!(register_test_InstructionSchedulingCallerSavedRegisters.p());
}

pub unsafe fn TestWasmInt32ToHeapNumber() {
    let isolate = CcTest::InitIsolateOnce();
    // Smi values.
    // Test integers that can't be Smis (only possible if Smis are 31 bits).
    let mut test_values: [i32; 7] = [1, 0, -1, kSmiMaxValue, kSmiMinValue, kSmiMaxValue + 1, kSmiMinValue - 1];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let kNumParams: i32 = 1;
    let mut i: usize = 0;
    while i < rt::len(&raw const test_values) {
        {
            let test_value = *(&raw mut test_values as *mut i32).add(i);
            rt::local!(asm_tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
            let _asm_tester = rt::guard(asm_tester);
            rt::local!(m, CodeStubAssembler);
            CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
            let _m = rt::guard(m);
            let arg = CodeAssembler::Int32Constant(m as *mut CodeAssembler, test_value);
            let call_result = CodeAssembler::CallBuiltin::<Int32T>(
                m as *mut CodeAssembler,
                builtin::WasmInt32ToHeapNumber,
                TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(m)),
                arg,
            );
            CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, call_result);
            rt::local!(ft, FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(
                ft,
                DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
                kNumParams,
            );
            let _ft = rt::guard(ft);
            let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
            rt::check!(IsNumber(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*result)");
            let expected = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    test_value as f64,
                ),
            );
            rt::check!(
                Object::StrictEquals(result.internal_op_deref_const_1a7e3(), expected.internal_op_deref_const_1a7e3()),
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
    rt::at_exit!(register_test_WasmInt32ToHeapNumber.p());
}

pub unsafe fn NumberToInt32(number: DirectHandle<Object>) -> i32 {
    if IsSmi_Tagged_Object(number.internal_op_deref_const_1a7e3()) {
        return Smi::ToInt(number.internal_op_deref_const_1a7e3());
    }
    if IsHeapNumber(number.internal_op_deref_const_1a7e3()) {
        let num = HeapNumber::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                number.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        return DoubleToInt32(num);
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn TestWasmTaggedNonSmiToInt32() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // No Smis here; the builtin can't handle them correctly.
    let mut test_values: [Handle<Object>; 8] =
        [
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -0.0),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.5),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -1.5),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 2.0 * kSmiMaxValue as f64),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 2.0 * kSmiMinValue as f64),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, f64::INFINITY),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -f64::INFINITY),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -f64::NAN),
            ),
        ];
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler);
    let arg = CodeAssembler::Parameter_Object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aae39.p() }),
    );
    let mut result: i32 = 0;
    let base = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, &raw mut result as usize as isize).to_Node_ptr();
    let value = CodeAssembler::CallBuiltin::<Object>(
        m as *mut CodeAssembler,
        builtin::WasmTaggedNonSmiToInt32,
        TNode::<Object>::new_T::<Context>(context),
        arg,
    )
    .to_Node_ptr();
    CodeAssembler::StoreNoWriteBarrier(m as *mut CodeAssembler, machine_representation::kWord32, base, value);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut i: usize = 0;
    while i < rt::len(&raw const test_values) {
        let test_value = *(&raw mut test_values as *mut Handle<Object>).add(i);
        FunctionTester::Call_Handle_Object(ft, test_value);
        let expected = NumberToInt32(DirectHandle::<Object>::internal_new_T_674_f08ef(test_value));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(result, expected);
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
    rt::at_exit!(register_test_WasmTaggedNonSmiToInt32.p());
}

pub unsafe fn TestWasmFloat32ToNumber() {
    let isolate = CcTest::InitIsolateOnce();
    // Smi values.
    // Max and min Smis can't be represented as floats.
    // Non-Smi values.
    let mut test_values: [f32; 7] = [1.0, 0.0, -1.0, -0.0f64 as f32, 1.5f64 as f32, f32::NAN, f32::INFINITY];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let kNumParams: i32 = 1;
    let mut i: usize = 0;
    while i < rt::len(&raw const test_values) {
        {
            let test_value = *(&raw mut test_values as *mut f32).add(i) as f64;
            rt::local!(asm_tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
            let _asm_tester = rt::guard(asm_tester);
            rt::local!(m, CodeStubAssembler);
            CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
            let _m = rt::guard(m);
            let arg = CodeAssembler::Float32Constant(m as *mut CodeAssembler, test_value);
            let call_result = CodeAssembler::CallBuiltin::<Float32T>(
                m as *mut CodeAssembler,
                builtin::WasmFloat32ToNumber,
                TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(m)),
                arg,
            );
            CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, call_result);
            rt::local!(ft, FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(
                ft,
                DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
                kNumParams,
            );
            let _ft = rt::guard(ft);
            let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
            rt::check!(IsNumber(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*result)");
            let expected = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    test_value,
                ),
            );
            rt::check!(Object::StrictEquals(result.internal_op_deref_const_1a7e3(), expected.internal_op_deref_const_1a7e3()) || (isnan_f64(test_value) && isnan_f64(Object::NumberValue_Tagged_Object(result.internal_op_deref_const_1a7e3()))), V8_Fatal, c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            let _cmp = CmpEQImpl_bool_bool(
                IsSmi_Tagged_Object(result.internal_op_deref_const_1a7e3()),
                IsSmi_Tagged_Object(expected.internal_op_deref_const_1a7e3()),
            );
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
    rt::at_exit!(register_test_WasmFloat32ToNumber.p());
}

pub unsafe fn TestWasmFloat64ToNumber() {
    let isolate = CcTest::InitIsolateOnce();
    // Smi values.
    // Non-Smi values.
    let mut test_values: [f64; 9] =
        [1.0, 0.0, -1.0, kSmiMaxValue as f64, kSmiMinValue as f64, -0.0, 1.5, f64::NAN, f64::INFINITY];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let kNumParams: i32 = 1;
    let mut i: usize = 0;
    while i < rt::len(&raw const test_values) {
        {
            let test_value = *(&raw mut test_values as *mut f64).add(i);
            rt::local!(asm_tester, CodeAssemblerTester);
            CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
            let _asm_tester = rt::guard(asm_tester);
            rt::local!(m, CodeStubAssembler);
            CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
            let _m = rt::guard(m);
            let arg = CodeAssembler::Float64Constant(m as *mut CodeAssembler, test_value);
            let call_result = CodeAssembler::CallBuiltin::<Float64T>(
                m as *mut CodeAssembler,
                builtin::WasmFloat64ToNumber,
                TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(m)),
                arg,
            );
            CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, call_result);
            rt::local!(ft, FunctionTester);
            FunctionTester::ctor_DirectHandle_Code(
                ft,
                DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
                kNumParams,
            );
            let _ft = rt::guard(ft);
            let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
            rt::check!(IsNumber(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*result)");
            let expected = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    test_value,
                ),
            );
            rt::check!(Object::StrictEquals(result.internal_op_deref_const_1a7e3(), expected.internal_op_deref_const_1a7e3()) || (isnan_f64(test_value) && isnan_f64(Object::NumberValue_Tagged_Object(result.internal_op_deref_const_1a7e3()))), V8_Fatal, c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            let _cmp = CmpEQImpl_bool_bool(
                IsSmi_Tagged_Object(result.internal_op_deref_const_1a7e3()),
                IsSmi_Tagged_Object(expected.internal_op_deref_const_1a7e3()),
            );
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
    rt::at_exit!(register_test_WasmFloat64ToNumber.p());
}

pub unsafe fn NumberToFloat64(number: DirectHandle<Object>) -> f64 {
    if IsSmi_Tagged_Object(number.internal_op_deref_const_1a7e3()) {
        return Smi::ToInt(number.internal_op_deref_const_1a7e3()) as f64;
    }
    if IsHeapNumber(number.internal_op_deref_const_1a7e3()) {
        return HeapNumber::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                number.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn TestWasmTaggedToFloat64() {
    let isolate = CcTest::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Smi values.
    // Test some non-Smis.
    // Integer Overflows on platforms with 32 bit Smis.
    let mut test_values: [Handle<Object>; 13] =
        [
            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(1), isolate)),
            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(0), isolate)),
            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(-1), isolate)),
            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(kSmiMaxValue), isolate)),
            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(kSmiMinValue), isolate)),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -0.0),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.5),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -1.5),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, (2 * kSmiMaxValue) as f64),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, (2 * kSmiMinValue) as f64),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, f64::INFINITY),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -f64::INFINITY),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -f64::NAN),
            ),
        ];
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(m as *mut CodeAssembler);
    let arg = CodeAssembler::Parameter_Object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a14ae.p() }),
    );
    let mut result: f64 = 0.0;
    let base = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, &raw mut result as usize as isize).to_Node_ptr();
    let value = CodeAssembler::CallBuiltin::<Object>(
        m as *mut CodeAssembler,
        builtin::WasmTaggedToFloat64,
        TNode::<Object>::new_T::<Context>(context),
        arg,
    )
    .to_Node_ptr();
    CodeAssembler::StoreNoWriteBarrier(m as *mut CodeAssembler, machine_representation::kFloat64, base, value);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let mut i: usize = 0;
    while i < rt::len(&raw const test_values) {
        let test_value = *(&raw mut test_values as *mut Handle<Object>).add(i);
        FunctionTester::Call_Handle_Object(ft, test_value);
        let expected = NumberToFloat64(DirectHandle::<Object>::internal_new_T_674_f08ef(test_value));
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
    rt::at_exit!(register_test_WasmTaggedToFloat64.p());
}

pub unsafe fn TestSmiUntagLeftShiftOptimization() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let param = CodeAssembler::UncheckedParameter::<TaggedIndex>(m as *mut CodeAssembler, 0);
    let unoptimized = TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrMul_TNode_IntPtrT(
        m as *mut CodeAssembler,
        CodeStubAssembler::TaggedIndexToIntPtr(m, param),
        CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 8),
    ));
    let optimized = CodeAssembler::WordShl(
        m as *mut CodeAssembler,
        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
            m as *mut CodeAssembler,
            TNode::<Union_Smi_Object_aab6>::new_T::<TaggedIndex>(param),
        )),
        3 - kSmiTagSize,
    );
    CodeAssembler::StaticAssert(
        m as *mut CodeAssembler,
        CodeAssembler::WordEqual(m as *mut CodeAssembler, unoptimized, optimized),
        c"unknown position".as_ptr(),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    let options = AssemblerOptions::Default_(isolate);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(ft);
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
    rt::at_exit!(register_test_SmiUntagLeftShiftOptimization.p());
}

pub unsafe fn TestUnsignedSmiShiftLeft() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let shift_bits = base_kShift_20d63;
    let base: i32 = 1i32.wrapping_shl(kSmiValueSize.wrapping_sub(shift_bits).wrapping_sub(1) as u32);
    let target = if SmiValuesAre32Bits() {
        base.wrapping_shl(shift_bits as u32) as u32
    } else {
        (base.wrapping_shl(shift_bits as u32) | i32::MIN) as u32
    } as i32;
    let a = CodeAssembler::SmiConstant_Tagged_Smi(m as *mut CodeAssembler, Smi::FromInt(base));
    let enum_index = CodeStubAssembler::UnsignedSmiShl(m, a, shift_bits);
    let raw = CodeStubAssembler::TruncateIntPtrToInt32(m, CodeStubAssembler::SmiUntag(m, enum_index));
    let expected = CodeAssembler::Int32Constant(m as *mut CodeAssembler, target);
    CodeStubAssembler::FastCheck(
        m,
        CodeAssembler::Word32Equal_TNode_Word32T(
            m as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(raw),
            TNode::<Word32T>::new_T::<Int32T>(expected),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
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
    rt::at_exit!(register_test_UnsignedSmiShiftLeft.p());
}

pub unsafe fn TestSmiUntagComparisonOptimization() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let a = CodeAssembler::UncheckedParameter::<Smi>(m as *mut CodeAssembler, 0);
    let b = CodeAssembler::UncheckedParameter::<Smi>(m as *mut CodeAssembler, 1);
    let unoptimized = CodeAssembler::UintPtrLessThan(
        m as *mut CodeAssembler,
        TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(m, a)),
        TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(m, b)),
    );
    let optimized = CodeAssembler::Uint32LessThan(
        m as *mut CodeAssembler,
        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
            m,
            CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                m as *mut CodeAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(a),
            ),
        )),
        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
            m,
            CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(
                m as *mut CodeAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(b),
            ),
        )),
    );
    CodeAssembler::StaticAssert(
        m as *mut CodeAssembler,
        CodeAssembler::Word32Equal_TNode_Word32T(
            m as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<BoolT>(unoptimized),
            TNode::<Word32T>::new_T::<BoolT>(optimized),
        ),
        c"unknown position".as_ptr(),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    let options = AssemblerOptions::Default_(isolate);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode_AssemblerOptions_ref(
            asm_tester,
            &raw const options,
        )),
        kNumParams,
    );
    let _ft = rt::guard(ft);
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
    rt::at_exit!(register_test_SmiUntagComparisonOptimization.p());
}

pub unsafe fn TestPopCount() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    rt::local!(test_cases, vector_pair_const_UseCounterFeature_i32);
    vector_pair_const_UseCounterFeature_i32::__Cr_ctor_T_9a63f(
        test_cases,
        initializer_list_pair_const_UseCounterFeature_i32 {
            __begin_: &[
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(0, 0),
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(1, 1),
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(1 << 31, 1),
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(0b01010101010101010101010101010101, 16),
                pair::<u32, i32>::__Cr_new_T_T_155_a811d(0b10101010101010101010101010101010, 16),
                /* arbitrarily chosen */
                pair::<u32, i32>::__Cr_new_T_T_155_a811d(0b11100011100000011100011111000111, 17),
            ] as *const [pair<u32, i32>; 6] as *const pair<u32, i32>,
            __size_: 6,
        },
    );
    let _test_cases = rt::guard(test_cases);
    for test_case in rt::values(
        vector_pair_const_UseCounterFeature_i32::begin_const(test_cases).__i_,
        vector_pair_const_UseCounterFeature_i32::end_const(test_cases).__i_,
    ) {
        let value32 = test_case.first;
        let value64 = ((value32 as usize) << 32) | value32 as usize;
        let expected_pop32 = test_case.second;
        let expected_pop64: i32 = 2i32.wrapping_mul(expected_pop32);
        let pop32 = CodeStubAssembler::PopulationCount32(
            m,
            TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(m as *mut CodeAssembler, value32)),
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                m as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(pop32),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    m as *mut CodeAssembler,
                    expected_pop32,
                )),
            ),
        );
        if CodeAssembler::Is64(m as *const CodeAssembler) {
            // TODO(emrich): enable once 64-bit operations are supported on 32-bit
            // architectures.

            let pop64 = CodeStubAssembler::PopulationCount64(
                m,
                TNode::<Word64T>::new_T::<Uint64T>(CodeAssembler::Uint64Constant(m as *mut CodeAssembler, value64)),
            );
            CodeStubAssembler::FastCheck(
                m,
                CodeAssembler::Word64Equal(
                    m as *mut CodeAssembler,
                    TNode::<Word64T>::new_T::<Int64T>(pop64),
                    TNode::<Word64T>::new_T::<Int64T>(CodeAssembler::Int64Constant(
                        m as *mut CodeAssembler,
                        expected_pop64 as isize,
                    )),
                ),
            );
        }
    }
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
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
    rt::at_exit!(register_test_PopCount.p());
}

pub unsafe fn TestCountTrailingZeros() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    rt::local!(test_cases, vector_pair_const_UseCounterFeature_i32);
    vector_pair_const_UseCounterFeature_i32::__Cr_ctor_T_9a63f(
        test_cases,
        initializer_list_pair_const_UseCounterFeature_i32 {
            __begin_: &[
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(1, 0),
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(2, 1),
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(0b0101010_0000_0000, 9),
                pair::<u32, i32>::__Cr_new_i32_ref_T_155_236b9(1 << 31, 31),
                pair::<u32, i32>::__Cr_new_T_T_155_a811d(u32::MAX, 0),
            ] as *const [pair<u32, i32>; 5] as *const pair<u32, i32>,
            __size_: 5,
        },
    );
    let _test_cases = rt::guard(test_cases);
    for test_case in rt::values(
        vector_pair_const_UseCounterFeature_i32::begin_const(test_cases).__i_,
        vector_pair_const_UseCounterFeature_i32::end_const(test_cases).__i_,
    ) {
        let value32 = test_case.first;
        let value64 = (value32 as usize) << 32;
        let expected_ctz32 = test_case.second;
        let expected_ctz64 = expected_ctz32.wrapping_add(32);
        let pop32 = CodeStubAssembler::CountTrailingZeros32(
            m,
            TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(m as *mut CodeAssembler, value32)),
        );
        CodeStubAssembler::FastCheck(
            m,
            CodeAssembler::Word32Equal_TNode_Word32T(
                m as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(pop32),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    m as *mut CodeAssembler,
                    expected_ctz32,
                )),
            ),
        );
        if CodeAssembler::Is64(m as *const CodeAssembler) {
            // TODO(emrich): enable once 64-bit operations are supported on 32-bit
            // architectures.

            let pop64_ext = CodeStubAssembler::CountTrailingZeros64(
                m,
                TNode::<Word64T>::new_T::<Uint64T>(CodeAssembler::Uint64Constant(
                    m as *mut CodeAssembler,
                    value32 as usize,
                )),
            );
            let pop64 = CodeStubAssembler::CountTrailingZeros64(
                m,
                TNode::<Word64T>::new_T::<Uint64T>(CodeAssembler::Uint64Constant(m as *mut CodeAssembler, value64)),
            );
            CodeStubAssembler::FastCheck(
                m,
                CodeAssembler::Word64Equal(
                    m as *mut CodeAssembler,
                    TNode::<Word64T>::new_T::<Int64T>(pop64_ext),
                    TNode::<Word64T>::new_T::<Int64T>(CodeAssembler::Int64Constant(
                        m as *mut CodeAssembler,
                        expected_ctz32 as isize,
                    )),
                ),
            );
            CodeStubAssembler::FastCheck(
                m,
                CodeAssembler::Word64Equal(
                    m as *mut CodeAssembler,
                    TNode::<Word64T>::new_T::<Int64T>(pop64),
                    TNode::<Word64T>::new_T::<Int64T>(CodeAssembler::Int64Constant(
                        m as *mut CodeAssembler,
                        expected_ctz64 as isize,
                    )),
                ),
            );
        }
    }
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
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
    rt::at_exit!(register_test_CountTrailingZeros.p());
}

pub unsafe fn TestIntPtrMulHigh() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let a = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeStubAssembler::SmiUntag(
        m,
        CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d8c06.p() }),
        ),
    );
    let res = CodeAssembler::IntPtrMulHigh(m as *mut CodeAssembler, a, b);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, res)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -147694,
        FunctionTester::CallChecked::<Smi>(ft, handle_Smi(Smi::FromInt(295387), isolate))
            .internal_op_deref_const_d0b72()
            .value(),
    );
    rt::check!(_cmp, V8_Fatal, c"-147694 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(-147694, SignedMulHigh32(i32::MIN, 295387));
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
    rt::at_exit!(register_test_IntPtrMulHigh.p());
}

pub unsafe fn TestIntPtrMulHighConstantFoldable() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let a = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 295387);
    let res = CodeAssembler::IntPtrMulHigh(m as *mut CodeAssembler, a, b);
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, res)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -147694,
        FunctionTester::CallChecked_Smi(ft).internal_op_deref_const_d0b72().value(),
    );
    rt::check!(_cmp, V8_Fatal, c"-147694 == (*ft.CallChecked<Smi>()).value()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(-147694, SignedMulHigh32(i32::MIN, 295387));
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
    rt::at_exit!(register_test_IntPtrMulHighConstantFoldable.p());
}

pub unsafe fn TestUintPtrMulHigh() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let a = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeStubAssembler::SmiUntag(
        m,
        CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6edd6.p() }),
        ),
    );
    let res = CodeAssembler::Signed(
        m as *mut CodeAssembler,
        TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::UintPtrMulHigh(
            m as *mut CodeAssembler,
            CodeAssembler::Unsigned(m as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(a)),
            CodeAssembler::Unsigned(m as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(b)),
        )),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, res)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        147693,
        FunctionTester::CallChecked::<Smi>(ft, handle_Smi(Smi::FromInt(295387), isolate))
            .internal_op_deref_const_d0b72()
            .value(),
    );
    rt::check!(_cmp, V8_Fatal, c"147693 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(147693, UnsignedMulHigh32(i32::MIN as u32, 295387));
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
    rt::at_exit!(register_test_UintPtrMulHigh.p());
}

pub unsafe fn TestUintPtrMulHighConstantFoldable() {
    let isolate = CcTest::InitIsolateOnce();
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, CodeStubAssembler);
    CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let a = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 295387);
    let res = CodeAssembler::Signed(
        m as *mut CodeAssembler,
        TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::UintPtrMulHigh(
            m as *mut CodeAssembler,
            CodeAssembler::Unsigned(m as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(a)),
            CodeAssembler::Unsigned(m as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(b)),
        )),
    );
    CodeAssembler::Return_TNode_Object(
        m as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m, res)),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        147693,
        FunctionTester::CallChecked_Smi(ft).internal_op_deref_const_d0b72().value(),
    );
    rt::check!(_cmp, V8_Fatal, c"147693 == (*ft.CallChecked<Smi>()).value()");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(147693, UnsignedMulHigh32(i32::MIN as u32, 295387));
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
    rt::at_exit!(register_test_UintPtrMulHighConstantFoldable.p());
}

pub unsafe fn TestIntPtrMulWithOverflow() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    {
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let a = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, isize::MIN);
        let b = CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0c46.p() }),
            ),
        );
        let pair = CodeAssembler::IntPtrMulWithOverflow(m as *mut CodeAssembler, a, b);
        let overflow = CodeAssembler::Projection::<IntPtrT, BoolT, BoolT, 1>(m as *mut CodeAssembler, pair);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(m, overflow)),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let _ft = rt::guard(ft);
        rt::check!(
            IsTrue(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(-1), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
            ),
            V8_Fatal,
            c"IsTrue(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsFalse(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(1), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsTrue(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(2), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
            ),
            V8_Fatal,
            c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsFalse(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(0), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(0), isolate)).ToHandleChecked())"
        );
    }
    {
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
        let _asm_tester_2 = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m_2 = rt::guard(m);
        let a = CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, isize::MAX);
        let b = CodeStubAssembler::SmiUntag(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a6153.p() }),
            ),
        );
        let pair = CodeAssembler::IntPtrMulWithOverflow(m as *mut CodeAssembler, a, b);
        let overflow = CodeAssembler::Projection::<IntPtrT, BoolT, BoolT, 1>(m as *mut CodeAssembler, pair);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::SelectBooleanConstant(m, overflow)),
        );
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        let _ft_2 = rt::guard(ft);
        rt::check!(
            IsFalse(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(-1), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsFalse(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(1), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
            ),
            V8_Fatal,
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        rt::check!(
            IsTrue(
                FunctionTester::Call_T_37::<Smi>(ft, handle_Smi(Smi::FromInt(2), isolate))
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d()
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
    rt::at_exit!(register_test_IntPtrMulWithOverflow.p());
}
