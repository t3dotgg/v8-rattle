// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc

use crate::include::v8_internal::{GB, MB};
use crate::include::v8_local_handle::Local;
use crate::include::v8_promise::{Promise, PromiseHookType};
use crate::include::v8_value::Value;
use crate::lib::source_location::source_location_impl;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::common::globals::{AllocationType, MinimumCapacity, SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::{double_to_int32, number_to_int64, number_to_uint32};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_accessor_pair, is_heap_number};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{NONE, PropertyAttributes};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_NAME, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, LookupMode, SlackTrackingMode,
};
#[cfg(feature = "cctest")]
use crate::lib::functional::{function_21, function_23, function_24, function_25};
#[cfg(feature = "cctest")]
use crate::src::base::logging::{
    cmp_eq_impl_object_2, cmp_eq_impl_read_only_object, cmp_eq_impl_read_only_tagged, cmp_eq_impl_tagged_object_2,
};
#[cfg(feature = "cctest")]
use crate::src::gen_::intl_wasm::interface_descriptors::FlattenIntoArrayWithMapFnDescriptor;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::{CcTest, compile_run_str};
#[cfg(feature = "cctest")]
use crate::test_::cctest::compiler::function_tester::FunctionTester;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_100_VALUE, SOURCE_LOCATION_IMPL_101_VALUE, SOURCE_LOCATION_IMPL_102_VALUE,
    SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_104_VALUE, SOURCE_LOCATION_IMPL_105_VALUE,
    SOURCE_LOCATION_IMPL_107_VALUE, SOURCE_LOCATION_IMPL_108_VALUE, SOURCE_LOCATION_IMPL_109_VALUE,
    SOURCE_LOCATION_IMPL_10_VALUE, SOURCE_LOCATION_IMPL_110_VALUE, SOURCE_LOCATION_IMPL_111_VALUE,
    SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_113_VALUE, SOURCE_LOCATION_IMPL_116_VALUE,
    SOURCE_LOCATION_IMPL_118_VALUE, SOURCE_LOCATION_IMPL_119_VALUE, SOURCE_LOCATION_IMPL_120_VALUE,
    SOURCE_LOCATION_IMPL_121_VALUE, SOURCE_LOCATION_IMPL_122_VALUE, SOURCE_LOCATION_IMPL_123_VALUE,
    SOURCE_LOCATION_IMPL_124_VALUE, SOURCE_LOCATION_IMPL_125_VALUE, SOURCE_LOCATION_IMPL_126_VALUE,
    SOURCE_LOCATION_IMPL_127_VALUE, SOURCE_LOCATION_IMPL_128_VALUE, SOURCE_LOCATION_IMPL_129_VALUE,
    SOURCE_LOCATION_IMPL_130_VALUE, SOURCE_LOCATION_IMPL_136_VALUE, SOURCE_LOCATION_IMPL_137_VALUE,
    SOURCE_LOCATION_IMPL_138_VALUE, SOURCE_LOCATION_IMPL_13_VALUE, SOURCE_LOCATION_IMPL_140_VALUE,
    SOURCE_LOCATION_IMPL_141_VALUE, SOURCE_LOCATION_IMPL_142_VALUE, SOURCE_LOCATION_IMPL_143_VALUE,
    SOURCE_LOCATION_IMPL_144_VALUE, SOURCE_LOCATION_IMPL_146_VALUE, SOURCE_LOCATION_IMPL_151_VALUE,
    SOURCE_LOCATION_IMPL_152_VALUE, SOURCE_LOCATION_IMPL_157_VALUE, SOURCE_LOCATION_IMPL_158_VALUE,
    SOURCE_LOCATION_IMPL_159_VALUE, SOURCE_LOCATION_IMPL_15_VALUE, SOURCE_LOCATION_IMPL_164_VALUE,
    SOURCE_LOCATION_IMPL_165_VALUE, SOURCE_LOCATION_IMPL_16_VALUE, SOURCE_LOCATION_IMPL_17_VALUE,
    SOURCE_LOCATION_IMPL_18_VALUE, SOURCE_LOCATION_IMPL_19_VALUE, SOURCE_LOCATION_IMPL_20_VALUE,
    SOURCE_LOCATION_IMPL_21_VALUE, SOURCE_LOCATION_IMPL_25_VALUE, SOURCE_LOCATION_IMPL_26_VALUE,
    SOURCE_LOCATION_IMPL_29_VALUE, SOURCE_LOCATION_IMPL_33_VALUE, SOURCE_LOCATION_IMPL_35_VALUE,
    SOURCE_LOCATION_IMPL_36_VALUE, SOURCE_LOCATION_IMPL_38_VALUE, SOURCE_LOCATION_IMPL_3_VALUE,
    SOURCE_LOCATION_IMPL_40_VALUE, SOURCE_LOCATION_IMPL_42_VALUE, SOURCE_LOCATION_IMPL_43_VALUE,
    SOURCE_LOCATION_IMPL_45_VALUE, SOURCE_LOCATION_IMPL_47_VALUE, SOURCE_LOCATION_IMPL_48_VALUE,
    SOURCE_LOCATION_IMPL_49_VALUE, SOURCE_LOCATION_IMPL_50_VALUE, SOURCE_LOCATION_IMPL_51_VALUE,
    SOURCE_LOCATION_IMPL_52_VALUE, SOURCE_LOCATION_IMPL_54_VALUE, SOURCE_LOCATION_IMPL_55_VALUE,
    SOURCE_LOCATION_IMPL_57_VALUE, SOURCE_LOCATION_IMPL_58_VALUE, SOURCE_LOCATION_IMPL_59_VALUE,
    SOURCE_LOCATION_IMPL_60_VALUE, SOURCE_LOCATION_IMPL_61_VALUE, SOURCE_LOCATION_IMPL_62_VALUE,
    SOURCE_LOCATION_IMPL_63_VALUE, SOURCE_LOCATION_IMPL_64_VALUE, SOURCE_LOCATION_IMPL_65_VALUE,
    SOURCE_LOCATION_IMPL_66_VALUE, SOURCE_LOCATION_IMPL_67_VALUE, SOURCE_LOCATION_IMPL_68_VALUE,
    SOURCE_LOCATION_IMPL_6_VALUE, SOURCE_LOCATION_IMPL_70_VALUE, SOURCE_LOCATION_IMPL_71_VALUE,
    SOURCE_LOCATION_IMPL_72_VALUE, SOURCE_LOCATION_IMPL_73_VALUE, SOURCE_LOCATION_IMPL_77_VALUE,
    SOURCE_LOCATION_IMPL_79_VALUE, SOURCE_LOCATION_IMPL_80_VALUE, SOURCE_LOCATION_IMPL_82_VALUE,
    SOURCE_LOCATION_IMPL_83_VALUE, SOURCE_LOCATION_IMPL_84_VALUE, SOURCE_LOCATION_IMPL_85_VALUE,
    SOURCE_LOCATION_IMPL_87_VALUE, SOURCE_LOCATION_IMPL_89_VALUE, SOURCE_LOCATION_IMPL_8_VALUE,
    SOURCE_LOCATION_IMPL_90_VALUE, SOURCE_LOCATION_IMPL_91_VALUE, SOURCE_LOCATION_IMPL_92_VALUE,
    SOURCE_LOCATION_IMPL_93_VALUE, SOURCE_LOCATION_IMPL_94_VALUE, SOURCE_LOCATION_IMPL_95_VALUE,
    SOURCE_LOCATION_IMPL_96_VALUE, SOURCE_LOCATION_IMPL_99_VALUE, SOURCE_LOCATION_IMPL_9_VALUE,
    SOURCE_LOCATION_IMPL_VALUE,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::src::base::logging::{cmp_eq_impl_js_receiver, cmp_eq_impl_map};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_code_stub_assembler::{
    TestNameDictionaryLookupResult, call_function_with_stack_pointer_checks,
};
#[cfg(feature = "tests")]
use crate::imports::nan;
#[cfg(feature = "tests")]
use crate::src::base::logging::cmp_eq_impl_tagged_tagged_2;
#[cfg(feature = "tests")]
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::{
    cmp_eq_impl_i32, cmp_eq_impl_smi_object, cmp_eq_impl_smi_smi, cmp_ne_impl,
};
#[cfg(not(feature = "libv8.so"))]
use crate::instance_types;
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::{
    PlatformSmiTagging, SMI_MAX_VALUE, SMI_MIN_VALUE, SMI_TAG_SIZE, SMI_VALUE_SIZE, smi_values_are32_bits,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::PromiseState;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_storage, function, function_4};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::math::isnan_f64;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, optional_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::make_pair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorJSObjectHandle, VectorU32PairI32};
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_8, BitField};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bits::{signed_mul_high32, signed_mul_high64, unsigned_mul_high32, unsigned_mul_high64};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{
    check_eq_2, check_eq_3, check_eq_4, check_eq_5, check_lt, check_ne, cmp_eq_impl_9, cmp_le_impl_lhs_i32,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::{arraysize, arraysize_2, bit_cast};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::New;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::{array_vector, vector_of_2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_promise::PromiseBuiltins;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, LoadName, NameDictionaryLookupValue, NameDictionaryLookupValue_2, NameDictionaryLookupValue_3,
    NameDictionaryLookupValue_4, NameDictionaryLookupValue_5, extract_fixed_array_flag,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::interface_descriptors::{
    FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2, JSTrampolineDescriptor,
    JSTrampolineDescriptorParameterIndices, StaticCallInterfaceDescriptor,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{
    BoolT, Float32T, Float64T, Int32T, IntPtrT, MACHINE_REPRESENTATION_OF_VALUE, MachineRepresentationOf,
    MachineRepresentationOf_3, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint16T, Uint32T, Uint8T, UintPtrT,
    Word32T, Word64T, WordT,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::assert_scope::DisallowGarbageCollection;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, BranchHint, CallJumpMode, EXTERNAL_INT32_ARRAY, GotoHint, LanguageMode, MAX_INT,
    MAX_SAFE_INTEGER, NewJSObjectType, SaveFPRegsMode, ShouldThrow, TAGGED_SIZE, js_parameter_count,
    kJSArgcReceiverSlots,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::operation::Operation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_object_object, cmp_lt_impl_i32_u32};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::macros::is_aligned_usize_i32;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::execution::Execution;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{HandleScope, direct_handle_tagged, handle};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::ArrayStorageAllocationMode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory_base::NumberCacheMode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::numbers::hash_seed::HashSeed;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::dictionary;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::{Context, ContextField};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, DetailsAt, DetailsAtPut, Dictionary,
    GlobalDictionary, GlobalDictionaryShape, HAS_DETAILS, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryBaseShape, NumberDictionaryShape,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::field_type::FieldType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::hash_table::{
    BaseShape, ENTRY_KEY_INDEX, FirstProbe, HashTable, IsMatch, MAX_CAPACITY, MAX_CAPACITY_2, Unwrap,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::{
    HeapObject, is_context, is_fixed_array, is_heap_number_heap_object, is_internalized_string_heap_object,
    is_js_function, is_js_object_heap_object, is_js_promise, is_js_promise_heap_object, is_promise_capability,
    is_string, is_transition_array,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::internal_index::InternalIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::JSArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::{JSGlobalObject, JSPrimitiveWrapper, JSReceiver};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_promise::JSPromise;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::Symbol;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::object_predicates::is_number;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{Add, NewInternal, PropertyNormalizationMode, Rehash, TransitionFlag, WriteBarrierMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::{True, Undefined};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball_predicates::{is_false_object, is_the_hole_object, is_true_object, is_undefined_object};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::ordered_hash_table::{INITIAL_CAPACITY, OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::promise::PromiseCapability;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_array::PropertyArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, PropertyCellType, PropertyConstness, PropertyDetails, READ_ONLY, Representation,
    property_attributes_from_int,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String, StringEncoding};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{TaggedSmi, TaggedUnion};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_index::TaggedIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, MaybeObject, Number, Union};
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(not(feature = "libv8.so"))]
use crate::src::strings::char_predicates::is_white_space_or_line_terminator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::utils::compute_seeded_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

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

#[cfg(feature = "cctest")]
pub unsafe fn test_call_c_function() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let fun_constant = m.external_constant(ExternalReference::create_usize(
        rt::fn_address_with(
            sum10 as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
            rt::Signature::new(10, 0, false),
        ),
        ExternalReferenceType::BUILTIN_CALL,
    ));
    let type_intptr = MachineType::IntPtr();
    let result = m.unchecked_cast::<IntPtrT>(m.call_c_function_with_10_cargs(
        fun_constant.to_node_ptr(),
        optional_3::from_value_2(type_intptr),
        {
            let a = m.int_ptr_constant(0);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(1);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(2);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(3);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(4);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(5);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(6);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(7);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(8);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
        {
            let a = m.int_ptr_constant(9);
            make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
        },
    ));
    m.return_(TNode::from_t_node_smi(m.smi_tag(result)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
    check_eq!(
        45,
        cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(),
        c"45 == Cast<Smi>(*result).value()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CALL_C_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_call_c_function() {
    REGISTER_TEST_CALL_C_FUNCTION.p().construct(
        Some(test_call_c_function),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CallCFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CALL_C_FUNCTION.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_call_c_function_with_caller_saved_registers() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let fun_constant = m.external_constant(ExternalReference::create_usize(
        rt::fn_address(sum3 as unsafe fn(i32, i32, i32) -> i32),
        ExternalReferenceType::BUILTIN_CALL,
    ));
    let type_intptr = MachineType::IntPtr();
    let result = m.unchecked_cast::<IntPtrT>(
        m.call_c_function_with_caller_saved_registers_machine_type::<IntPtrT, IntPtrT, IntPtrT>(
            fun_constant.to_node_ptr(),
            type_intptr,
            SaveFPRegsMode::Save,
            {
                let a = m.int_ptr_constant(0);
                make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = m.int_ptr_constant(1);
                make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = m.int_ptr_constant(2);
                make_pair::<Ptr<MachineType>, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
        ),
    );
    m.return_(TNode::from_t_node_smi(m.smi_tag(result)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
    check_eq!(3, cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(), c"3 == Cast<Smi>(*result).value()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CALL_C_FUNCTION_WITH_CALLER_SAVED_REGISTERS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_call_c_function_with_caller_saved_registers() {
    REGISTER_TEST_CALL_C_FUNCTION_WITH_CALLER_SAVED_REGISTERS.p().construct(
        Some(test_call_c_function_with_caller_saved_registers),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CallCFunctionWithCallerSavedRegisters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CALL_C_FUNCTION_WITH_CALLER_SAVED_REGISTERS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_store_raw_argument() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let raw_arguments_count: u32 = 2;
    // clang-format off
    let mut inputs: [usize; 2] = [0x12345678_9abcdef1, 0xcafebaad_deadd00d];
    // clang-format on
    {
        let mode = m.smi_to_int32(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_58_VALUE.p() }),
        ));
        rt::object!(if_clear = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_float64 = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_intptr = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_int32 = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(unreachable = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(done = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        let mut labels: [Ptr<CodeAssemblerLabel>; 4] = [if_clear, if_float64, if_intptr, if_int32];
        let mut modes: [i32; 4] = [
            TestStoreRawArgumentMode::Clear as i32,
            TestStoreRawArgumentMode::InputAsFloat64 as i32,
            TestStoreRawArgumentMode::InputAsIntPtr as i32,
            TestStoreRawArgumentMode::InputAsInt32 as i32,
        ];
        const { assert!(TestStoreRawArgumentMode::ModesCount as usize == size_of::<[i8; 4]>()) };
        const { assert!(TestStoreRawArgumentMode::ModesCount as usize == size_of::<[i8; 4]>()) };
        m.switch_i32(
            mode.to_node_ptr(),
            unreachable,
            modes.p().cast(),
            labels.p().cast(),
            TestStoreRawArgumentMode::ModesCount as usize,
        );
        m.bind(if_clear);
        // Init with 64-bit zeros.
        for i in 0..raw_arguments_count {
            m.store_raw_argument::<_, { MachineRepresentationOf_3::<Float64T>::VALUE as u8 }>(
                i,
                m.float64_constant(bit_cast::<f64, usize>(Ptr::to(&mut 0))),
            );
        }
        m.goto(done);
        m.bind(if_float64);
        // Init with input[i] values as Float64T.
        for i in 0..raw_arguments_count {
            m.store_raw_argument::<_, { MachineRepresentationOf_3::<Float64T>::VALUE as u8 }>(
                i,
                m.float64_constant(bit_cast::<f64, _>(inputs.p().cast::<usize>().offset(i as isize))),
            );
        }
        m.goto(done);
        m.bind(if_intptr);
        // Init with input[i] values as IntPtrT.
        for i in 0..raw_arguments_count {
            m.store_raw_argument::<_, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
                i,
                m.int_ptr_constant(*inputs.p().cast::<usize>().offset(i as isize) as isize),
            );
        }
        m.goto(done);
        m.bind(if_int32);
        // Init with input[i] values as Int32T.
        for i in 0..raw_arguments_count {
            m.store_raw_argument::<_, { tnode::MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
                i,
                m.int32_constant(*inputs.p().cast::<usize>().offset(i as isize) as i32),
            );
        }
        m.goto(done);
        m.bind(unreachable);
        m.unreachable();
        m.bind(done);
        m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    for i in 0..raw_arguments_count {
        check_ne!(
            isolate.isolate_data_mut().get_raw_argument::<usize>(i),
            *inputs.p().cast::<usize>().offset(i as isize),
            c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) != inputs[i]"
        );
    }
    // Check clearing with zeros works.
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::Clear as u32 as f64))
        .to_handle_checked_2();
    for i in 0..raw_arguments_count {
        check_eq_3!(
            isolate.isolate_data_mut().get_raw_argument::<usize>(i),
            0,
            c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == 0"
        );
    }
    // Clear and set values as Float64.
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::Clear as u32 as f64))
        .to_handle_checked_2();
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::InputAsFloat64 as u32 as f64))
        .to_handle_checked_2();
    for i in 0..raw_arguments_count {
        check_eq!(
            isolate.isolate_data_mut().get_raw_argument::<usize>(i),
            *inputs.p().cast::<usize>().offset(i as isize),
            c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == inputs[i]"
        );
        check_eq!(
            isolate.isolate_data_mut().get_raw_argument::<f64>(i),
            bit_cast::<f64, _>(inputs.p().cast::<usize>().offset(i as isize)),
            c"isolate->isolate_data()->GetRawArgument<double>(i) == base::bit_cast<double>(inputs[i])"
        );
    }
    // Clear and set values as IntPtrT.
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::Clear as u32 as f64))
        .to_handle_checked_2();
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::InputAsIntPtr as u32 as f64))
        .to_handle_checked_2();
    for i in 0..raw_arguments_count {
        check_eq!(
            isolate.isolate_data_mut().get_raw_argument::<isize>(i),
            *inputs.p().cast::<usize>().offset(i as isize) as isize,
            c"isolate->isolate_data()->GetRawArgument<intptr_t>(i) == static_cast<intptr_t>(inputs[i])"
        );
    }
    // Clear and set values as Int32T.
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::Clear as u32 as f64))
        .to_handle_checked_2();
    ft.call_with_arg1_number(factory.new_number_young(TestStoreRawArgumentMode::InputAsInt32 as u32 as f64))
        .to_handle_checked_2();
    for i in 0..raw_arguments_count {
        check_eq!(
            isolate.isolate_data_mut().get_raw_argument::<i32>(i),
            *inputs.p().cast::<usize>().offset(i as isize) as i32,
            c"isolate->isolate_data()->GetRawArgument<int32_t>(i) == static_cast<int32_t>(inputs[i])"
        );
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_STORE_RAW_ARGUMENT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_store_raw_argument() {
    REGISTER_TEST_STORE_RAW_ARGUMENT.p().construct(
        Some(test_store_raw_argument),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"StoreRawArgument".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STORE_RAW_ARGUMENT.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestStoreRawArgumentMode {
    Clear,
    InputAsFloat64,
    InputAsIntPtr,
    InputAsInt32,
    ModesCount,
}

#[cfg(feature = "cctest")]
pub unsafe fn test_number_to_string() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let input = m.parameter::<Number>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_104_VALUE.p() }),
        );
        rt::object!(bailout = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        m.return_(TNode::from_t_node_string(m.number_to_string_with_bailout(input, bailout)));
        m.bind(bailout);
        m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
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

    let test_count = arraysize_2!(inputs);
    for i in 0..test_count {
        let smi_cache_length_before_addition = factory.smi_string_cache().capacity();
        let double_cache_length_before_addition = factory.double_string_cache().capacity();
        let input = Handle::<Object>::from_handle_number(
            factory.new_number_young(*inputs.p().cast::<f64>().offset(i as isize)),
        );
        let mut expected = <DirectHandle<String>>::from_handle(
            factory.number_to_string_with_number(DirectHandle::from_handle(input), NumberCacheMode::Both),
        );
        let mut result =
            DirectHandle::<Object, Handle<Object>>::from_handle(ft.call_with_arg1_object(input).to_handle_checked_2());
        if is_undefined_object(result.deref_object()) {
            // Query may fail if cache was resized, in which case the entry is not
            // added to the cache.
            if is_smi_object(input.deref_object()) {
                let _cmp = smi_cache_length_before_addition <= SmiStringCache::MAX_CAPACITY;
                rt::check!(_cmp, v8_fatal, c"smi_cache_length_before_addition <= SmiStringCache::kMaxCapacity");
                let _cmp = SmiStringCache::INITIAL_SIZE < factory.smi_string_cache().capacity();
                rt::check!(_cmp, v8_fatal, c"SmiStringCache::kInitialSize < factory->smi_string_cache()->capacity()");
            } else {
                let _cmp = cmp_le_impl_lhs_i32(double_cache_length_before_addition, DoubleStringCache::INITIAL_SIZE);
                rt::check!(_cmp, v8_fatal, c"double_cache_length_before_addition <= DoubleStringCache::kInitialSize");
                let _cmp =
                    cmp_lt_impl_i32_u32(DoubleStringCache::INITIAL_SIZE, factory.double_string_cache().capacity());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"DoubleStringCache::kInitialSize < factory->double_string_cache()->capacity()"
                );
            }
            expected = <DirectHandle<String>>::from_handle(
                factory.number_to_string_with_number(DirectHandle::from_handle(input), NumberCacheMode::Both),
            );
            result = DirectHandle::<Object, Handle<Object>>::from_handle(
                ft.call_with_arg1_object(input).to_handle_checked_2(),
            );
        }
        check!(!is_undefined_object(result.deref_object()), c"!IsUndefined(*result)");
        let _cmp = cmp_eq_impl_tagged_object_2(expected.deref(), result.deref_object());
        rt::check!(_cmp, v8_fatal, c"*expected == *result");
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NUMBER_TO_STRING: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_number_to_string() {
    REGISTER_TEST_NUMBER_TO_STRING.p().construct(
        Some(test_number_to_string),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NumberToString".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_TO_STRING.p());
}

pub unsafe fn check_to_uint32_result(expected: u32, result: DirectHandle<Object, Handle<Object>>) {
    let result_int64 = number_to_int64(result.deref_object());
    let result_uint32 = number_to_uint32(result.deref_object());
    check_eq!(result_uint32 as isize, result_int64, c"static_cast<int64_t>(result_uint32) == result_int64");
    check_eq!(expected, result_uint32, c"expected == result_uint32");
    // Ensure that the result is normalized to a Smi, i.e. a HeapNumber is only
    // returned if the result is not within Smi range.
    let expected_fits_into_intptr = expected as isize <= isize::MAX;
    if expected_fits_into_intptr && Smi::is_valid(expected as isize) {
        check!(is_smi_object(result.deref_object()), c"IsSmi(*result)");
    } else {
        check!(is_heap_number(result.deref_object()), c"IsHeapNumber(*result)");
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_to_uint32() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let input = m
        .parameter::<Object>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_138_VALUE.p() }));
    m.return_(TNode::from_t_node_number(m.to_uint32(context, input)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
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

    let test_count = arraysize_2!(inputs);
    for i in 0..test_count {
        let input_obj = Handle::<Object>::from_handle_number(
            factory.new_number_young(*inputs.p().cast::<f64>().offset(i as isize)),
        );
        // Check with Smi input.
        let input_num: Handle_2<HeapNumber> = if is_smi_object(input_obj.deref_object()) {
            let input_smi = cast::<Smi, Object, _, Handle<Smi>>(input_obj);
            let result = DirectHandle::<Object, Handle<Object>>::from_handle(
                ft.call_with_arg1_smi(input_smi).to_handle_checked_2(),
            );
            check_to_uint32_result(*expectations.p().cast::<u32>().offset(i as isize), result);
            factory.new_heap_number_young(*inputs.p().cast::<f64>().offset(i as isize))
        } else {
            cast::<HeapNumber, Object, _, Handle_2<HeapNumber>>(input_obj)
        };
        // Check with HeapNumber input.
        check!(is_heap_number_heap_object(input_num.deref().base), c"IsHeapNumber(*input_num)");
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            ft.call_with_arg1_heap_number(input_num).to_handle_checked_2(),
        );
        check_to_uint32_result(*expectations.p().cast::<u32>().offset(i as isize), result);
    }
    // A couple of final cases for ToNumber conversions.
    check_to_uint32_result(
        0,
        DirectHandle::from_handle(ft.call_with_arg1_undefined(factory.undefined_value()).to_handle_checked_2()),
    );
    check_to_uint32_result(
        0,
        DirectHandle::from_handle(ft.call_with_arg1_null(factory.null_value()).to_handle_checked_2()),
    );
    check_to_uint32_result(
        0,
        DirectHandle::from_handle(ft.call_with_arg1_false(factory.false_value()).to_handle_checked_2()),
    );
    check_to_uint32_result(
        1,
        DirectHandle::from_handle(ft.call_with_arg1_true(factory.true_value()).to_handle_checked_2()),
    );
    check_to_uint32_result(
        42,
        DirectHandle::from_handle(
            ft.call_with_arg1_string(factory.new_string_from_ascii_checked(c"0x2A".p(), AllocationType::Young))
                .to_handle_checked_2(),
        ),
    );
    ft.check_throws(Handle::from_handle(factory.match_symbol()));
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TO_UINT32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_to_uint32() {
    REGISTER_TEST_TO_UINT32.p().construct(
        Some(test_to_uint32),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ToUint32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TO_UINT32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn is_valid_positive_smi_case(isolate: Ptr<Isolate>, value: isize) {
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_boolean(
        m.select_boolean_constant(m.is_valid_positive_smi(m.int_ptr_constant(value))),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let maybe_handle = MaybeDirectHandle::from_maybe_handle(ft.call());
    let expected = PlatformSmiTagging::is_valid_smi_isize(value) && value >= 0;
    if expected {
        check!(
            is_true_object(maybe_handle.to_handle_checked_2().deref_object()),
            c"IsTrue(*maybe_handle.ToHandleChecked())"
        );
    } else {
        check!(
            is_false_object(maybe_handle.to_handle_checked_2().deref_object()),
            c"IsFalse(*maybe_handle.ToHandleChecked())"
        );
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_valid_positive_smi() {
    let isolate = CcTest::init_isolate_once();
    is_valid_positive_smi_case(isolate, -1);
    is_valid_positive_smi_case(isolate, 0);
    is_valid_positive_smi_case(isolate, 1);
    is_valid_positive_smi_case(isolate, 0x3FFFFFFF);
    is_valid_positive_smi_case(isolate, 0xC0000000);
    is_valid_positive_smi_case(isolate, 0x40000000);
    is_valid_positive_smi_case(isolate, 0xBFFFFFFF);
    is_valid_positive_smi_case(isolate, i32::MAX as isize);
    is_valid_positive_smi_case(isolate, i32::MIN as isize);
    is_valid_positive_smi_case(isolate, i32::MAX as isize + 1);
    is_valid_positive_smi_case(isolate, i32::MIN as isize - 1);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_VALID_POSITIVE_SMI: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_valid_positive_smi() {
    REGISTER_TEST_IS_VALID_POSITIVE_SMI.p().construct(
        Some(test_is_valid_positive_smi),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsValidPositiveSmi".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_VALID_POSITIVE_SMI.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_convert_and_clamp_relative_index() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let index = m
        .parameter::<Number>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_141_VALUE.p() }));
    let length_number =
        m.parameter::<Number>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_77_VALUE.p() }));
    let expected_relative_index = m
        .parameter::<Number>(3, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_143_VALUE.p() }));
    let length = m.base_torque_generated_exported_macros_assembler.ChangeUintPtrNumberToUintPtr(length_number);
    let expected =
        m.base_torque_generated_exported_macros_assembler.ChangeUintPtrNumberToUintPtr(expected_relative_index);
    let result = m.base_torque_generated_exported_macros_assembler.ConvertAndClampRelativeIndex_2(index, length);
    m.return_(TNode::from_t_node_boolean(m.select_boolean_constant(
        m.word_equal(TNode::from_t_node_uint_ptr_t(result), TNode::from_t_node_uint_ptr_t(expected)),
    )));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let max_smi = SMI_MAX_VALUE as f64;
    let max_int32 = i32::MAX as f64;
    let max_uint32 = u32::MAX as f64;
    let max_uint_ptr = usize::MAX as f64;
    // Simple Smi-range cases.
    // Beyond Smi-range index cases.
    // Beyond Smi-range length cases.
    let mut test_cases: [TestConvertAndClampRelativeIndexStruct; 41] = [
        TestConvertAndClampRelativeIndexStruct { index: 0.0, length: 0.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: 0.0, length: 42.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: 5.0, length: 42.0, expected_result: 5.0 },
        TestConvertAndClampRelativeIndexStruct { index: 1e02, length: 42.0, expected_result: 42.0 },
        TestConvertAndClampRelativeIndexStruct { index: -1e01, length: 153.0, expected_result: (153i32 - 10) as f64 },
        TestConvertAndClampRelativeIndexStruct { index: -2e02, length: 153.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: 0.0, length: max_smi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -153.0, length: max_smi, expected_result: max_smi - 153.0 },
        TestConvertAndClampRelativeIndexStruct { index: max_smi + 153.0, length: max_smi, expected_result: max_smi },
        TestConvertAndClampRelativeIndexStruct { index: max_smi * 33.0, length: max_smi, expected_result: max_smi },
        TestConvertAndClampRelativeIndexStruct { index: -max_smi, length: max_smi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_smi - 1.0, length: max_smi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_smi - 153.0, length: max_smi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_smi * 33.0, length: max_smi, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -f64::INFINITY, length: 153.0, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: f64::INFINITY, length: 424242.0, expected_result: 424242.0 },
        TestConvertAndClampRelativeIndexStruct {
            index: max_smi + 2.0,
            length: max_smi + 1.0,
            expected_result: max_smi + 1.0,
        },
        TestConvertAndClampRelativeIndexStruct { index: -max_smi + 2.0, length: max_smi + 1.0, expected_result: 3.0 },
        TestConvertAndClampRelativeIndexStruct {
            index: max_int32 + 1.0,
            length: max_int32,
            expected_result: max_int32,
        },
        TestConvertAndClampRelativeIndexStruct { index: -max_int32 + 1.0, length: max_int32, expected_result: 1.0 },
        TestConvertAndClampRelativeIndexStruct {
            index: max_uint32 + 1.0,
            length: max_uint32,
            expected_result: max_uint32,
        },
        TestConvertAndClampRelativeIndexStruct { index: -42.0, length: max_uint32, expected_result: max_uint32 - 42.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_uint32 - 1.0, length: max_uint32, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_uint32, length: max_uint32, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_uint32 + 1.0, length: max_uint32, expected_result: 1.0 },
        TestConvertAndClampRelativeIndexStruct { index: -max_uint32 + 5.0, length: max_uint32, expected_result: 5.0 },
        TestConvertAndClampRelativeIndexStruct {
            index: -max_uint32 + 5.0,
            length: max_uint32 + 1.0,
            expected_result: 6.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: -max_smi * 33.0,
            length: max_smi * 153.0,
            expected_result: max_smi * (153i32 - 33) as f64,
        },
        TestConvertAndClampRelativeIndexStruct { index: 0.0, length: MAX_SAFE_INTEGER, expected_result: 0.0 },
        TestConvertAndClampRelativeIndexStruct { index: max_smi, length: MAX_SAFE_INTEGER, expected_result: max_smi },
        TestConvertAndClampRelativeIndexStruct {
            index: max_smi * 153.0,
            length: MAX_SAFE_INTEGER,
            expected_result: max_smi * 153.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: -1e01,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER - 1e01,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: -MAX_SAFE_INTEGER,
            length: MAX_SAFE_INTEGER,
            expected_result: 0.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: -MAX_SAFE_INTEGER + 1.0,
            length: MAX_SAFE_INTEGER,
            expected_result: 1.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: -MAX_SAFE_INTEGER + 42.0,
            length: MAX_SAFE_INTEGER,
            expected_result: 42.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: MAX_SAFE_INTEGER - 153.0,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER - 153.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: MAX_SAFE_INTEGER - 1.0,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER - 1.0,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: MAX_SAFE_INTEGER,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: MAX_SAFE_INTEGER + 1.0,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: MAX_SAFE_INTEGER + 42.0,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER,
        },
        TestConvertAndClampRelativeIndexStruct {
            index: MAX_SAFE_INTEGER * 11.0,
            length: MAX_SAFE_INTEGER,
            expected_result: MAX_SAFE_INTEGER,
        },
    ];
    let factory = isolate.factory();
    let mut i: usize = 0;
    while i < arraysize!(test_cases) {
        'next: {
            if test_cases.p().cast::<TestConvertAndClampRelativeIndexStruct>().add(i).length > max_uint_ptr {
                // Test cases where length does not fit into uintptr are not valid, so
                // skip them instead of ifdef'ing the test cases above.
                break 'next;
            }
            let index = Handle::<Object>::from_handle_number(
                factory.new_number_young(test_cases.p().cast::<TestConvertAndClampRelativeIndexStruct>().add(i).index),
            );
            let length = Handle::<Object>::from_handle_number(
                factory.new_number_young(test_cases.p().cast::<TestConvertAndClampRelativeIndexStruct>().add(i).length),
            );
            let expected = Handle::<Object>::from_handle_number(factory.new_number_young(
                test_cases.p().cast::<TestConvertAndClampRelativeIndexStruct>().add(i).expected_result,
            ));
            ft.check_true_with_object(index, length, expected);
        }
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CONVERT_AND_CLAMP_RELATIVE_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_convert_and_clamp_relative_index() {
    REGISTER_TEST_CONVERT_AND_CLAMP_RELATIVE_INDEX.p().construct(
        Some(test_convert_and_clamp_relative_index),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ConvertAndClampRelativeIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONVERT_AND_CLAMP_RELATIVE_INDEX.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestConvertAndClampRelativeIndexStruct {
    pub index: f64,
    pub length: f64,
    pub expected_result: f64,
}

#[cfg(feature = "cctest")]
pub unsafe fn test_fixed_array_access_smi_index() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let array = isolate.factory().new_fixed_array(5, AllocationType::Young, AllocationHint::new());
    array.set(4, Smi::from_int(733));
    m.return_(m.load_fixed_array_element_t_node(
        m.heap_constant_no_hole::<FixedArray, Handle_2<FixedArray>>(array),
        m.smi_tag(m.int_ptr_constant(4)),
        0,
        CheckBounds::Always,
    ));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    let result = MaybeDirectHandle::from_maybe_handle(ft.call());
    check_eq!(
        733,
        cast::<Smi, Object, _, TaggedSmi>(result.to_handle_checked_2().deref_object()).value(),
        c"733 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_FIXED_ARRAY_ACCESS_SMI_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_fixed_array_access_smi_index() {
    REGISTER_TEST_FIXED_ARRAY_ACCESS_SMI_INDEX.p().construct(
        Some(test_fixed_array_access_smi_index),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"FixedArrayAccessSmiIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FIXED_ARRAY_ACCESS_SMI_INDEX.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_load_heap_number_value() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let number = isolate.factory().new_heap_number_young(1234.0);
    m.return_(TNode::from_t_node_smi(m.smi_from_int32(m.signed(TNode::from_t_node_uint32_t(
        m.change_float64_to_uint32(m.load_heap_number_value(TNode::from_t_node_heap_number(
            m.heap_constant_no_hole::<HeapNumber, Handle_2<HeapNumber>>(number),
        ))),
    )))));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    let result = MaybeDirectHandle::from_maybe_handle(ft.call());
    check_eq!(
        1234,
        cast::<Smi, Object, _, TaggedSmi>(result.to_handle_checked_2().deref_object()).value(),
        c"1234 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_LOAD_HEAP_NUMBER_VALUE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_load_heap_number_value() {
    REGISTER_TEST_LOAD_HEAP_NUMBER_VALUE.p().construct(
        Some(test_load_heap_number_value),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"LoadHeapNumberValue".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOAD_HEAP_NUMBER_VALUE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_load_instance_type() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let undefined = Handle_2::<HeapObject>::from_handle(isolate.factory().undefined_value());
    m.return_(TNode::from_t_node_smi(m.smi_from_int32(TNode::from_t_node_uint16_t(
        m.load_instance_type(m.heap_constant_no_hole_heap_object(undefined)),
    ))));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    let result = MaybeDirectHandle::from_maybe_handle(ft.call());
    let _cmp = cmp_eq_impl_9(
        instance_types::ODDBALL_TYPE,
        cast::<Smi, Object, _, TaggedSmi>(result.to_handle_checked_2().deref_object()).value(),
    );
    rt::check!(_cmp, v8_fatal, c"InstanceType::ODDBALL_TYPE == Cast<Smi>(*result.ToHandleChecked()).value()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_LOAD_INSTANCE_TYPE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_load_instance_type() {
    REGISTER_TEST_LOAD_INSTANCE_TYPE.p().construct(
        Some(test_load_instance_type),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"LoadInstanceType".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOAD_INSTANCE_TYPE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_decode_word_from_word32() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.smi_tag(m.signed_word_t(TNode::from_t_node_uint_ptr_t(
        m.decode_word_from_word32::<u32, 3, 3, u32, { BIT_FIELD_SHIFT_3 }, { BitField::<u32, 3, 3, u32>::MASK_U32 }>(
            TNode::from_t_node_int32_t(m.int32_constant(0x2F)),
        ),
    )))));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    let result = MaybeDirectHandle::from_maybe_handle(ft.call());
    // value  = 00101111
    // mask   = 00111000
    // result = 101
    check_eq!(
        5,
        cast::<Smi, Object, _, TaggedSmi>(result.to_handle_checked_2().deref_object()).value(),
        c"5 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DECODE_WORD_FROM_WORD32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_decode_word_from_word32() {
    REGISTER_TEST_DECODE_WORD_FROM_WORD32.p().construct(
        Some(test_decode_word_from_word32),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"DecodeWordFromWord32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DECODE_WORD_FROM_WORD32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_js_function() {
    let num_params: i32 = 2; // left, right.
    let isolate = CcTest::init_isolate_once();
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.smi_from_int32(m.int32_add(
        m.smi_to_int32(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() }),
        )),
        m.smi_to_int32(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_164_VALUE.p() }),
        )),
    ))));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = MaybeDirectHandle::from_maybe_handle(
        ft.call_with_arg1_with_arg_smi_2(handle(Smi::from_int(23), isolate), handle(Smi::from_int(34), isolate)),
    );
    check_eq!(
        57,
        cast::<Smi, Object, _, TaggedSmi>(result.to_handle_checked_2().deref_object()).value(),
        c"57 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_JS_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_js_function() {
    REGISTER_TEST_JS_FUNCTION.p().construct(
        Some(test_js_function),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"JSFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_FUNCTION.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_compute_integer_hash() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.smi_from_int32(m.unchecked_cast_t_node::<Int32T, Word32T>(
        m.compute_seeded_hash(m.smi_untag(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() }),
        ))),
    ))));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed(V8_FLAGS.random_seed.to_value() as isize));
    for _ in 0..1024i32 {
        let k = rand_gen.next_int_with_max(Smi::MAX_VALUE);
        let key = Handle::<Smi>::with_object_smi(Smi::from_int(k), isolate);
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle(ft.call_with_arg1_smi(key).to_handle_checked_2());
        let hash = compute_seeded_hash(k as u32, HashSeed::from_isolate(isolate).seed());
        let expected = Smi::from_int(hash as i32);
        let _cmp = cmp_eq_impl_smi_smi(expected, cast::<Smi, Object, _, TaggedSmi>(result.deref_object()));
        rt::check!(_cmp, v8_fatal, c"expected == Cast<Smi>(*result)");
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_COMPUTE_INTEGER_HASH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_compute_integer_hash() {
    REGISTER_TEST_COMPUTE_INTEGER_HASH.p().construct(
        Some(test_compute_integer_hash),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ComputeIntegerHash".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COMPUTE_INTEGER_HASH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_to_string() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_string(m.base_torque_generated_exported_macros_assembler.ToStringImpl(
        m.get_js_context_parameter(),
        m.parameter::<JSAny>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_113_VALUE.p() })),
    )));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let test_cases = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        5,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let smi_test = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    smi_test.set(0, Smi::from_int(42));
    let mut str_ =
        <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"42")));
    smi_test.set_value(1, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
    test_cases.set_value(0, TaggedObject::from_tagged_impl(smi_test.deref().base.base), DEFAULT_MODE);
    let number_test = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let num = <DirectHandle<HeapNumber>>::from_handle(isolate.factory().new_heap_number_young(3.14));
    number_test.set_value(0, TaggedObject::from_tagged_impl(num.deref().base.base), DEFAULT_MODE);
    str_ = <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"3.14")));
    number_test.set_value(1, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
    test_cases.set_value(1, TaggedObject::from_tagged_impl(number_test.deref().base.base), DEFAULT_MODE);
    let string_test = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    str_ = <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"test")));
    string_test.set_value(0, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
    string_test.set_value(1, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
    test_cases.set_value(2, TaggedObject::from_tagged_impl(string_test.deref().base.base), DEFAULT_MODE);
    let oddball_test = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    oddball_test.set_value(
        0,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        DEFAULT_MODE,
    );
    str_ =
        <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"undefined")));
    oddball_test.set_value(1, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
    test_cases.set_value(3, TaggedObject::from_tagged_impl(oddball_test.deref().base.base), DEFAULT_MODE);
    let tostring_test = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let js_array_storage = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    js_array_storage.set(0, Smi::from_int(1));
    js_array_storage.set(1, Smi::from_int(2));
    let js_array = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array(
        2,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    JSArray::set_content(isolate, js_array, DirectHandle::from_direct_handle_fixed_array(js_array_storage));
    tostring_test.set_value(0, TaggedObject::from_tagged_impl(js_array.deref().base.base), DEFAULT_MODE);
    str_ = <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"1,2")));
    tostring_test.set_value(1, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
    test_cases.set_value(4, TaggedObject::from_tagged_impl(tostring_test.deref().base.base), DEFAULT_MODE);
    for i in 0..5i32 {
        let test = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(test_cases.get(i as u32)),
            isolate,
        );
        let obj = Handle::<Object>::with_object_object(test.get(0), isolate);
        let expected =
            <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(test.get(1)), isolate);
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle(ft.call_with_arg1_object(obj).to_handle_checked_2());
        check!(is_string(result.deref_object()), c"IsString(*result)");
        check!(
            String::equals_isolate(isolate, cast::<String, Object, _, _>(result), expected),
            c"String::Equals(isolate, Cast<String>(result), expected)"
        );
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TO_STRING: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_to_string() {
    REGISTER_TEST_TO_STRING.p().construct(
        Some(test_to_string),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ToString".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TO_STRING.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_try_to_name() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let key = m.parameter::<Object>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_54_VALUE.p() }),
        );
        let expected_result = m.unchecked_parameter::<MaybeObject>(2);
        let expected_arg = m.parameter::<Object>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_152_VALUE.p() }),
        );
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_keyisindex = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_keyisunique = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_bailout = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(m.cast())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(m.cast())
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_expected = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(m.cast())
            );
            m.try_to_name(key, if_keyisindex, var_index, if_keyisunique, var_unique, if_bailout, Ptr::null());
            m.bind(if_keyisindex);
            m.goto_if_not(
                TNode::from_t_node(m.tagged_equal(
                    TNode::from_t_node_maybe_object(expected_result),
                    TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryToNameResult::KeyIsIndex as i32))),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_17_VALUE.p() }),
                )),
                failed,
                GotoHint::None,
            );
            rt::object!(
                if_expectedissmi = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_expectedisheapnumber = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(check_result = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
            m.branch_integral_t(
                TNode::from_t_node(m.tagged_is_smi(TNode::from_t_node_object(expected_arg))),
                if_expectedissmi,
                if_expectedisheapnumber,
                BranchHint::None,
            );
            m.bind(if_expectedissmi);
            var_expected.assign(m.smi_untag(
                Ptr::to(&mut (*m).cast_t_node::<Object>(expected_arg, Ptr::new(rt::EMPTY.as_ptr()))).to_t_node::<Smi>(),
            ));
            m.goto(check_result);
            m.bind(if_expectedisheapnumber);
            let value = m.load_heap_number_value(
                Ptr::to(&mut (*m).cast_t_node::<Object>(expected_arg, Ptr::new(rt::EMPTY.as_ptr())))
                    .to_t_node::<HeapObject>(),
            );
            // We know this to be safe as all expected values are in intptr
            // range.
            var_expected.assign(m.unchecked_cast_t_node::<IntPtrT, UintPtrT>(m.change_float64_to_uint_ptr(value)));
            m.goto(check_result);
            m.bind(check_result);
            m.branch_integral_t(
                TNode::from_t_node(m.int_ptr_equal(
                    TNode::from_t_node_int_ptr_t(var_expected.value()),
                    TNode::from_t_node_int_ptr_t(var_index.value()),
                )),
                passed,
                failed,
                BranchHint::None,
            );
            m.bind(if_keyisunique);
            m.goto_if_not(
                TNode::from_t_node(m.tagged_equal(
                    TNode::from_t_node_maybe_object(expected_result),
                    TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryToNameResult::KeyIsUnique as i32))),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_25_VALUE.p() }),
                )),
                failed,
                GotoHint::None,
            );
            m.branch_integral_t(
                TNode::from_t_node(m.tagged_equal(
                    TNode::from_t_node_object(expected_arg),
                    TNode::from_t_node_name(var_unique.value()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_38_VALUE.p() }),
                )),
                passed,
                failed,
                BranchHint::None,
            );
        }
        m.bind(if_bailout);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryToNameResult::Bailout as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_89_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(passed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(failed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let expect_index = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryToNameResult::KeyIsIndex as i32).base),
        isolate,
    );
    let expect_unique = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryToNameResult::KeyIsUnique as i32).base),
        isolate,
    );
    let expect_bailout = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryToNameResult::Bailout as i32).base),
        isolate,
    );
    // try_to_name(<zero smi>) => if_keyisindex: smi value.
    let key = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
    ft.check_true_with_object(key, expect_index, key);
    // try_to_name(<positive smi>) => if_keyisindex: smi value.
    let key = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    ft.check_true_with_object(key, expect_index, key);
    // try_to_name(<negative smi>) => if_keyisindex: smi value.
    // A subsequent bounds check needs to take care of this case.
    let key = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(-1).base), isolate);
    ft.check_true_with_object(key, expect_index, key);
    // try_to_name(<heap number with int value>) => if_keyisindex: number.
    let key = Handle::<Object>::from_handle(isolate.factory().new_heap_number_young(153.0));
    let index = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    ft.check_true_with_object(key, expect_index, index);
    // try_to_name(<true>) => if_keyisunique: "true".
    let key = Handle::<Object>::from_handle(isolate.factory().true_value());
    let unique = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"true")));
    ft.check_true_with_object(key, expect_unique, unique);
    // try_to_name(<false>) => if_keyisunique: "false".
    let key = Handle::<Object>::from_handle(isolate.factory().false_value());
    let unique = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"false")));
    ft.check_true_with_object(key, expect_unique, unique);
    // try_to_name(<null>) => if_keyisunique: "null".
    let key = Handle::<Object>::from_handle(isolate.factory().null_value());
    let unique = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"null")));
    ft.check_true_with_object(key, expect_unique, unique);
    // try_to_name(<undefined>) => if_keyisunique: "undefined".
    let key = Handle::<Object>::from_handle(isolate.factory().undefined_value());
    let unique =
        Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"undefined")));
    ft.check_true_with_object(key, expect_unique, unique);
    // try_to_name(<symbol>) => if_keyisunique: <symbol>.
    let key = Handle::<Object>::from_handle(isolate.factory().new_symbol(AllocationType::Old));
    ft.check_true_with_object(key, expect_unique, key);
    // try_to_name(<internalized string>) => if_keyisunique: <internalized string>
    let key = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"test")));
    ft.check_true_with_object(key, expect_unique, key);
    // try_to_name(<internalized number string>) => if_keyisindex: number.
    let key = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"153")));
    let index = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    ft.check_true_with_object(key, expect_index, index);
    // try_to_name(<internalized uncacheable number string greater than
    // array index but less than MAX_SAFE_INTEGER>) => 32-bit platforms
    // take the if_keyisunique path, 64-bit platforms bail out because they
    // let the runtime handle the string-to-size_t parsing.
    let key = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"4294967296")));
    ft.check_true(key, expect_bailout);
    // try_to_name(<internalized uncacheable number string greater than
    // INT_MAX but less than array index>) => bailout.
    let key = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"4294967294")));
    ft.check_true(key, expect_bailout);
    // try_to_name(<internalized uncacheable number string less than
    // INT_MAX>) => bailout
    let key = Handle::<Object>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"2147483647")));
    ft.check_true(key, expect_bailout);
    // try_to_name(<non-internalized number string>) => if_keyisindex: number.
    let key = isolate.factory().new_string_from_ascii_checked(c"153".p(), AllocationType::Young);
    let mut dummy: u32 = 0;
    check!(key.as_array_index(dummy.p()), c"key->AsArrayIndex(&dummy)");
    check!(key.has_hash_code(), c"key->HasHashCode()");
    check!(!is_internalized_string_heap_object(key.deref().base), c"!IsInternalizedString(*key)");
    let index = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    ft.check_true_with_object(Handle::from_handle(key), expect_index, index);
    // try_to_name(<number string without cached index>) => is_keyisindex: number.
    let key = isolate.factory().new_string_from_ascii_checked(c"153".p(), AllocationType::Young);
    check!(!key.has_hash_code(), c"!key->HasHashCode()");
    ft.check_true(Handle::from_handle(key), expect_bailout);
    // try_to_name(<non-internalized string>) => bailout.
    let key = Handle::<Object>::from_handle(
        isolate.factory().new_string_from_ascii_checked(c"test".p(), AllocationType::Young),
    );
    ft.check_true(key, expect_bailout);
    // try_to_name(<thin string>) => internalized version.
    let s = isolate.factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young);
    let internalized = isolate.factory().internalize_string_string(s);
    ft.check_true_with_object(Handle::from_handle(s), expect_unique, Handle::from_handle(internalized));
    // try_to_name(<thin two-byte string>) => internalized version.
    let mut array1: [u16; 3] = [2001, 2002, 2003];
    let s = isolate
        .factory()
        .new_string_from_two_byte(array_vector(array1.p()).to_vector(), AllocationType::Young)
        .to_handle_checked();
    let internalized = isolate.factory().internalize_string_string(s);
    ft.check_true_with_object(Handle::from_handle(s), expect_unique, Handle::from_handle(internalized));
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TRY_TO_NAME: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_try_to_name() {
    REGISTER_TEST_TRY_TO_NAME.p().construct(
        Some(test_try_to_name),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TryToName".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_TO_NAME.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestTryToNameResult {
    KeyIsIndex,
    KeyIsUnique,
    Bailout,
}

#[cfg(feature = "cctest")]
pub unsafe fn test_entry_to_index<Dictionary: Copy, const N: i32, const M: i32, const K: u32, T: Copy>()
where
    Dictionary: TestEntryToIndexValue,
{
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let mut entry = m.smi_untag(m.parameter_2::<Smi>(
        1,
        SourceLocation::current(source_location { __ptr: <Dictionary as TestEntryToIndexValue>::value().p() }),
    ));
    let result = m.entry_to_index::<N, M>(entry);
    m.return_(TNode::from_t_node_smi(m.smi_tag(result)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    // Test a wide range of entries but staying linear in the first 100 entries.
    let mut entry: u32 = 0;
    while entry < K {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            ft.call_with_arg1_smi(handle(Smi::from_int(entry as i32), isolate)).to_handle_checked_2(),
        );
        check_eq!(
            HashTable::<Dictionary, T>::entry_to_index::<N, M>(InternalIndex::new(entry as usize)),
            Smi::to_int(result.deref_object()),
            c"Dictionary::EntryToIndex(InternalIndex(entry)) == Smi::ToInt(*result)"
        );
        entry = rt::f64_to_u32(entry as f64 * 1.01 + 1.0);
    }
}

pub trait TestEntryToIndexValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "cctest")]
pub unsafe fn test_name_dictionary_entry_to_index() {
    test_entry_to_index::<
        NameDictionary,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { MAX_CAPACITY },
        NameDictionaryShape,
    >();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NAME_DICTIONARY_ENTRY_TO_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_name_dictionary_entry_to_index() {
    REGISTER_TEST_NAME_DICTIONARY_ENTRY_TO_INDEX.p().construct(
        Some(test_name_dictionary_entry_to_index),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NameDictionaryEntryToIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAME_DICTIONARY_ENTRY_TO_INDEX.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_global_dictionary_entry_to_index() {
    test_entry_to_index::<
        GlobalDictionary,
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
        { MAX_CAPACITY_2 },
        GlobalDictionaryShape,
    >();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_GLOBAL_DICTIONARY_ENTRY_TO_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_global_dictionary_entry_to_index() {
    REGISTER_TEST_GLOBAL_DICTIONARY_ENTRY_TO_INDEX.p().construct(
        Some(test_global_dictionary_entry_to_index),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"GlobalDictionaryEntryToIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_DICTIONARY_ENTRY_TO_INDEX.p());
}

pub trait Make<T, U, const N: u32, const M: i32>: Sized {
    unsafe fn make(
        isolate: Ptr<T>,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle_2<U>;
}

#[cfg(feature = "cctest")]
pub unsafe fn test_name_dictionary_lookup_as<
    Dictionary: Copy,
    const N: i32,
    const M: i32,
    const K: bool,
    T: Copy,
    const L: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: u32,
    Y: Copy,
>()
where
    Dictionary: TestNameDictionaryLookupValue_4
        + TestNameDictionaryLookupValue_6
        + TestNameDictionaryLookupValue_2
        + TestNameDictionaryLookupValue_3
        + NameDictionaryLookupValue_4
        + NameDictionaryLookupValue_2
        + NameDictionaryLookupValue_5
        + NameDictionaryLookupValue
        + NameDictionaryLookupValue_3
        + TestNameDictionaryLookupValue
        + TestNameDictionaryLookupValue_5,
    TNode<FixedArray>: New<TNode<Dictionary>, Dictionary>,
    CodeStubAssembler: LoadName<Dictionary>,
    T: Make<Isolate, Dictionary, 0, L>,
    V: Unwrap,
    dictionary::Dictionary<Dictionary, U>: DetailsAt + Add<Isolate, Handle_2<Dictionary>, DirectHandle<Name>, 0>,
    W: DetailsAtPut<Dictionary, X, N2, N2_2, N2_3>,
    HashTable<Dictionary, U>: NewInternal<Isolate, Dictionary> + Rehash<Dictionary> + FirstProbe,
    Y: IsMatch<DirectHandle<Name>>,
{
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 4;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let mut dictionary = m.parameter::<Dictionary>(
            1,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_4>::value().p(),
            }),
        );
        let unique_name = m.parameter::<Name>(
            2,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_6>::value().p(),
            }),
        );
        let expected_result = m.parameter_2::<Smi>(
            3,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_2>::value().p(),
            }),
        );
        let expected_arg = m.parameter::<Object>(
            4,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_3>::value().p(),
            }),
        );
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m.cast())
        );
        m.name_dictionary_lookup::<Dictionary, N, M, K>(
            dictionary,
            unique_name,
            if_found,
            var_name_index,
            if_not_found,
            LookupMode::FindExisting,
        );
        m.bind(if_found);
        m.goto_if_not(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_smi(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestNameDictionaryLookupResult::Found as i32))),
                SourceLocation::current(source_location {
                    __ptr: <Dictionary as TestNameDictionaryLookupValue>::value().p(),
                }),
            )),
            failed,
            GotoHint::None,
        );
        m.branch_integral_t(
            TNode::from_t_node(
                m.word_equal(
                    TNode::from_t_node_int_ptr_t(
                        m.smi_untag(
                            Ptr::to(&mut (*m).cast_t_node::<Object>(expected_arg, Ptr::new(rt::EMPTY.as_ptr())))
                                .to_t_node::<Smi>(),
                        ),
                    ),
                    TNode::from_t_node_int_ptr_t(var_name_index.value()),
                ),
            ),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_not_found);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_smi(expected_result),
                TNode::from_t_node_smi(
                    m.smi_constant_smi(Smi::from_int(TestNameDictionaryLookupResult::NotFound as i32)),
                ),
                SourceLocation::current(source_location {
                    __ptr: <Dictionary as TestNameDictionaryLookupValue_5>::value().p(),
                }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(passed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(failed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let expect_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestNameDictionaryLookupResult::Found as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestNameDictionaryLookupResult::NotFound as i32).base),
        isolate,
    );
    let mut dictionary = <T as Make<Isolate, Dictionary, 0, L>>::make(
        isolate,
        40,
        AllocationType::Young,
        MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
    );
    let fake_details = PropertyDetails::empty(PropertyCellType::NO_CELL);
    let factory = isolate.factory();
    let mut keys: [Handle_2<Name>; 9] = [
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"0"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"42"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"-153"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"0.0"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"4.2"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view {
            __data: Ptr::new(rt::EMPTY.as_ptr()),
            __size: 0,
            _of: PhantomData,
        })),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"name"))),
        Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
    ];
    let mut i: usize = 0;
    while i < arraysize!(keys) {
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_property_cell(factory.new_property_cell(
            DirectHandle::from_handle(*keys.p().cast::<Handle_2<Name>>().add(i)),
            fake_details,
            DirectHandle::<Object, Handle<Object>>::from_handle_name(*keys.p().cast::<Handle_2<Name>>().add(i)),
            AllocationType::Old,
        ));
        dictionary = BaseNameDictionary::<Dictionary, U>::add_handle::<N, M, V, W, X, N2, N2_2, N2_3, N2_4>(
            isolate,
            dictionary,
            DirectHandle::from_handle(*keys.p().cast::<Handle_2<Name>>().add(i)),
            value,
            fake_details,
            Ptr::null(),
        )
        .to_handle_checked();
        i += 1;
    }
    let mut i: usize = 0;
    while i < arraysize!(keys) {
        let entry = dictionary
            .arrow()
            .arrow()
            .cast::<HashTable<Dictionary, U>>()
            .find_entry::<Isolate, DirectHandle<Name>, N, M, K, Y, BaseNameDictionaryShape>(
                isolate,
                <DirectHandle<Name>>::from_handle(*keys.p().cast::<Handle_2<Name>>().add(i)),
            );
        let name_index = HashTable::<Dictionary, U>::entry_to_index::<N, M>(entry).wrapping_add(ENTRY_KEY_INDEX);
        check!(entry.is_found(), c"entry.is_found()");
        let expected_name_index = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(name_index).base),
            isolate,
        );
        ft.check_true_with_object_and_object(
            Handle::from_handle(dictionary),
            Handle::from_handle(*keys.p().cast::<Handle_2<Name>>().add(i)),
            expect_found,
            expected_name_index,
        );
        i += 1;
    }
    let mut non_existing_keys: [Handle_2<Name>; 9] = [
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"1"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"-42"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"153"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"-1.0"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"1.3"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"a"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"boom"))),
        Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
    ];
    let mut i: usize = 0;
    while i < arraysize!(non_existing_keys) {
        let entry = dictionary
            .arrow()
            .arrow()
            .cast::<HashTable<Dictionary, U>>()
            .find_entry::<Isolate, DirectHandle<Name>, N, M, K, Y, BaseNameDictionaryShape>(
                isolate,
                <DirectHandle<Name>>::from_handle(*non_existing_keys.p().cast::<Handle_2<Name>>().add(i)),
            );
        check!(entry.is_not_found(), c"entry.is_not_found()");
        ft.check_true_with_object(
            Handle::from_handle(dictionary),
            Handle::from_handle(*non_existing_keys.p().cast::<Handle_2<Name>>().add(i)),
            expect_not_found,
        );
        i += 1;
    }
}

pub trait TestNameDictionaryLookupValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_6: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_5: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "cctest")]
pub unsafe fn test_name_dictionary_lookup() {
    test_name_dictionary_lookup_as::<
        NameDictionary,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        NameDictionary,
        _,
        NameDictionaryShape,
        BaseShape<DirectHandle<Name>>,
        BaseDictionaryShape<DirectHandle<Name>>,
        NameDictionaryShape,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionary::ENTRY_DETAILS_INDEX },
        { MAX_CAPACITY },
        BaseNameDictionaryShape,
    >();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NAME_DICTIONARY_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_name_dictionary_lookup() {
    REGISTER_TEST_NAME_DICTIONARY_LOOKUP.p().construct(
        Some(test_name_dictionary_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NameDictionaryLookup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAME_DICTIONARY_LOOKUP.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_global_dictionary_lookup() {
    test_name_dictionary_lookup_as::<
        GlobalDictionary,
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
        { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
        { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX },
        GlobalDictionaryShape,
        GlobalDictionaryShape,
        GlobalDictionaryShape,
        _,
        _,
        _,
        _,
        { MAX_CAPACITY_2 },
        GlobalDictionaryShape,
    >();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_GLOBAL_DICTIONARY_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_global_dictionary_lookup() {
    REGISTER_TEST_GLOBAL_DICTIONARY_LOOKUP.p().construct(
        Some(test_global_dictionary_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"GlobalDictionaryLookup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_DICTIONARY_LOOKUP.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_number_dictionary_lookup() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 4;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let mut dictionary = m.parameter::<NumberDictionary>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_137_VALUE.p() }),
        );
        let key = m.smi_untag(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        ));
        let expected_result = m.parameter_2::<Smi>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_33_VALUE.p() }),
        );
        let expected_arg = m.parameter::<Object>(
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_71_VALUE.p() }),
        );
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m.cast())
        );
        m.number_dictionary_lookup(dictionary, key, if_found, var_entry, if_not_found);
        m.bind(if_found);
        m.goto_if_not(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_smi(expected_result),
                TNode::from_t_node_smi(
                    m.smi_constant_smi(Smi::from_int(TestNumberDictionaryLookupResult::Found as i32)),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_82_VALUE.p() }),
            )),
            failed,
            GotoHint::None,
        );
        m.branch_integral_t(
            TNode::from_t_node(
                m.word_equal(
                    TNode::from_t_node_int_ptr_t(
                        m.smi_untag(
                            Ptr::to(&mut (*m).cast_t_node::<Object>(expected_arg, Ptr::new(rt::EMPTY.as_ptr())))
                                .to_t_node::<Smi>(),
                        ),
                    ),
                    TNode::from_t_node_int_ptr_t(var_entry.value()),
                ),
            ),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_not_found);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_smi(expected_result),
                TNode::from_t_node_smi(
                    m.smi_constant_smi(Smi::from_int(TestNumberDictionaryLookupResult::NotFound as i32)),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_63_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(passed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(failed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let expect_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestNumberDictionaryLookupResult::Found as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestNumberDictionaryLookupResult::NotFound as i32).base),
        isolate,
    );
    let keys_count: i32 = 1000;
    let mut dictionary = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
        isolate,
        keys_count as u32,
        AllocationType::Young,
        MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
    );
    rt::local!(keys, [u32; 1000]);
    let fake_value = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(42).base),
        isolate,
    );
    let fake_details = PropertyDetails::empty(PropertyCellType::NO_CELL);
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed(V8_FLAGS.random_seed.to_value() as isize));
    for i in 0..keys_count {
        let random_key = rand_gen.next_int_with_max(Smi::MAX_VALUE);
        *keys.cast::<u32>().offset(i as isize).m() = random_key as u32;
        if dictionary.find_entry::<Isolate, u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, *keys.cast::<u32>().offset(i as isize)).is_found() {
            continue;
        }
        dictionary =
            Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
                _,
                _,
                NumberDictionaryBaseShape,
                0,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >(
                isolate, dictionary, *keys.cast::<u32>().offset(i as isize), fake_value, fake_details, Ptr::null()
            );
    }
    // Now try querying existing keys.
    for i in 0..keys_count {
        let entry = dictionary.find_entry::<Isolate, u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, *keys.cast::<u32>().offset(i as isize));
        check!(entry.is_found(), c"entry.is_found()");
        let key = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(*keys.cast::<u32>().offset(i as isize) as i32).base),
            isolate,
        );
        let expected_entry = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(entry.as_int()).base),
            isolate,
        );
        ft.check_true_with_object_and_object(Handle::from_handle(dictionary), key, expect_found, expected_entry);
    }
    // Now try querying random keys which do not exist in the dictionary.
    let mut i: i32 = 0;
    while i < keys_count {
        let random_key = rand_gen.next_int_with_max(Smi::MAX_VALUE);
        let entry = dictionary.find_entry::<Isolate, u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, random_key as u32);
        if entry.is_found() {
            continue;
        }
        i += 1;
        let key = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(random_key).base),
            isolate,
        );
        ft.check_true_with_object(Handle::from_handle(dictionary), key, expect_not_found);
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NUMBER_DICTIONARY_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_number_dictionary_lookup() {
    REGISTER_TEST_NUMBER_DICTIONARY_LOOKUP.p().construct(
        Some(test_number_dictionary_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NumberDictionaryLookup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_DICTIONARY_LOOKUP.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestNumberDictionaryLookupResult {
    Found,
    NotFound,
}

#[cfg(feature = "cctest")]
pub unsafe fn test_transition_lookup() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 4;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(t = TempAssembler::construct(asm_tester.state()));
        t.generate();
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let expect_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTransitionLookupResult::Found as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTransitionLookupResult::NotFound as i32).base),
        isolate,
    );
    let attrs_count = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
    let keys_count: i32 = 300;
    let root_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    rt::local!(keys, [Handle_2<Name>; 300]);
    rt::construct_array(keys.cast::<Handle_2<Name>>(), rt::len(keys), |e_2| *e_2.m() = Handle_2::<Name>::new());
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed(V8_FLAGS.random_seed.to_value() as isize));
    let factory = isolate.factory();
    let any = FieldType::any_with_isolate(isolate);
    for i in 0..keys_count {
        let name: Handle_2<Name> = if i % 30 == 0 {
            Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old))
        } else if i % 10 == 0 {
            Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old))
        } else {
            let random_key = rand_gen.next_int_with_max(Smi::MAX_VALUE);
            Handle_2::<Name>::from_handle(CcTest::make_name(c"p".p(), random_key))
        };
        *keys.cast::<Handle_2<Name>>().offset(i as isize).m() = name;
        let is_private = name.is_any_private();
        let base_attributes: PropertyAttributes = if is_private { DONT_ENUM } else { NONE };
        // Ensure that all the combinations of cases are covered:
        // 1) there is a "base" attributes transition
        // 2) there are other non-base attributes transitions
        if (i & 1) == 0 {
            check!(!Map::copy_with_field(isolate, root_map, DirectHandle::from_handle(name), any, base_attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::INSERT_TRANSITION).is_null(), c"!Map::CopyWithField(isolate, root_map, name, any, base_attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
        }
        if (i & 2) == 0 {
            for j in 0..attrs_count {
                let attributes = property_attributes_from_int(j);
                if attributes == base_attributes {
                    continue;
                }
                // Don't add private symbols with enumerable attributes.
                if is_private && (attributes & DONT_ENUM) == 0 {
                    continue;
                }
                check!(!Map::copy_with_field(isolate, root_map, DirectHandle::from_handle(name), any, attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::INSERT_TRANSITION).is_null(), c"!Map::CopyWithField(isolate, root_map, name, any, attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
            }
        }
    }
    check!(
        is_transition_array(root_map.raw_transitions().get_heap_object_assume_strong()),
        c"IsTransitionArray( root_map->raw_transitions().GetHeapObjectAssumeStrong())"
    );
    let transitions = Handle_2::with_object(
        cast::<TransitionArray, HeapObject, _, Tagged<TransitionArray>>(
            root_map.raw_transitions().get_heap_object_assume_strong(),
        ),
        isolate,
    );
    // DCHECK(transitions->IsSortedNoDuplicates());
    // Ensure we didn't overflow transition array and therefore all the
    // combinations of cases are covered.
    check!(
        TransitionsAccessor::can_have_more_transitions(isolate, root_map),
        c"TransitionsAccessor::CanHaveMoreTransitions(isolate, root_map)"
    );
    // Now try querying keys.
    let mut positive_lookup_tested = false;
    let mut negative_lookup_tested = false;
    for i in 0..keys_count {
        let name = *keys.cast::<Handle_2<Name>>().offset(i as isize);
        let transition_number = transitions.search_name_for_testing(name.deref(), Ptr::null());
        if transition_number != TransitionArray::NOT_FOUND {
            let expected_value = Handle::<Smi>::with_object_smi(
                Smi::from_int(TransitionArray::to_key_index(transition_number)),
                isolate,
            );
            ft.check_true_with_object_and_object(
                Handle::from_handle(transitions),
                Handle::from_handle(name),
                expect_found,
                Handle::from_handle_smi(expected_value),
            );
            positive_lookup_tested = true;
        } else {
            ft.check_true_with_object(Handle::from_handle(transitions), Handle::from_handle(name), expect_not_found);
            negative_lookup_tested = true;
        }
    }
    check!(positive_lookup_tested, c"positive_lookup_tested");
    check!(negative_lookup_tested, c"negative_lookup_tested");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TRANSITION_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_transition_lookup() {
    REGISTER_TEST_TRANSITION_LOOKUP.p().construct(
        Some(test_transition_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TransitionLookup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRANSITION_LOOKUP.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestTransitionLookupResult {
    Found,
    NotFound,
}

#[cfg(feature = "cctest")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "cctest")]
rt::derives!(TempAssembler, base: CodeStubAssembler);

#[cfg(feature = "cctest")]
impl TempAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn generate(&self) {
        let transitions = self.parameter::<TransitionArray>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_105_VALUE.p() }),
        );
        let name = self.parameter::<Name>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_83_VALUE.p() }),
        );
        let expected_result = self.parameter_2::<Smi>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_116_VALUE.p() }),
        );
        let expected_arg = self.parameter::<Object>(
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_19_VALUE.p() }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_transition_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.transition_lookup(name, transitions, if_found, var_transition_index, if_not_found);
        self.bind(if_found);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_smi(expected_result),
                TNode::from_t_node_smi(
                    self.smi_constant_test_transition_lookup_result(TestTransitionLookupResult::Found),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
            )),
            failed,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(expected_arg),
                TNode::from_t_node_smi(self.smi_tag(var_transition_index.value())),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_62_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        self.bind(if_not_found);
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_smi(expected_result),
                TNode::from_t_node_smi(
                    self.smi_constant_test_transition_lookup_result(TestTransitionLookupResult::NotFound),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        self.bind(passed);
        self.return_(TNode::from_t_node_boolean(self.boolean_constant(true)));
        self.bind(failed);
        self.return_(TNode::from_t_node_boolean(self.boolean_constant(false)));
    }
}

#[cfg(feature = "cctest")]
impl rt::Destroy for TempAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TempAssembler) { TempAssembler::destroy(&*this) }
}

pub unsafe fn add_properties(object: DirectHandle<JSObject>, names: Ptr<Handle_2<Name>>, count: usize) {
    let isolate = Isolate::Current();
    for i in 0..count {
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42usize.wrapping_add(i) as i32).base),
            isolate,
        );
        JSObject::add_property(isolate, object, DirectHandle::from_handle(*names.add(i)), value, NONE);
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn create_accessor_pair(
    ft: Ptr<FunctionTester>,
    getter_body: Ptr<i8>,
    setter_body: Ptr<i8>,
) -> Handle_2<AccessorPair> {
    let pair = ft.isolate.factory().new_accessor_pair();
    if !getter_body.is_null() {
        pair.set_getter(
            TaggedObject::from_tagged_impl(ft.new_function(getter_body).deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if !setter_body.is_null() {
        pair.set_setter(
            TaggedObject::from_tagged_impl(ft.new_function(setter_body).deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

pub unsafe fn add_properties_with_values(
    object: DirectHandle<JSObject>,
    names: Ptr<Handle_2<Name>>,
    names_count: usize,
    values: Ptr<Handle<Object>>,
    values_count: usize,
    seed: i32,
) {
    let isolate = Isolate::Current();
    for i in 0..names_count {
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(
            *values.add(rt::rem((seed as usize).wrapping_add(i), values_count)),
        );
        if is_accessor_pair(value.deref_object()) {
            let pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(value);
            let getter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.getter(), isolate);
            let setter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.setter(), isolate);
            JSObject::define_own_accessor_ignore_attributes_js_object(
                object,
                DirectHandle::from_handle(*names.add(i)),
                getter,
                setter,
                NONE,
            )
            .check();
        } else {
            JSObject::add_property(isolate, object, DirectHandle::from_handle(*names.add(i)), value, NONE);
        }
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_try_has_own_property() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let object = m.parameter::<HeapObject>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_120_VALUE.p() }),
        );
        let unique_name = m.parameter::<Name>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p() }),
        );
        let expected_result = m.unchecked_parameter::<MaybeObject>(3);
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_bailout = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        let map = m.load_map(object);
        let instance_type = m.load_map_instance_type(map);
        m.try_has_own_property(
            object,
            map,
            TNode::from_t_node_uint16_t(instance_type),
            unique_name,
            if_found,
            if_not_found,
            if_bailout,
        );
        m.bind(if_found);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryHasOwnPropertyResult::Found as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_51_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_not_found);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryHasOwnPropertyResult::NotFound as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_142_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_bailout);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryHasOwnPropertyResult::Bailout as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_26_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(passed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(failed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let expect_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryHasOwnPropertyResult::Found as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryHasOwnPropertyResult::NotFound as i32).base),
        isolate,
    );
    let expect_bailout = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryHasOwnPropertyResult::Bailout as i32).base),
        isolate,
    );
    let factory = isolate.factory();
    let deleted_property_name =
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"deleted")));
    let mut names: [Handle_2<Name>; 9] = [
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"a"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"bb"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ccc"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"dddd"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"eeeee"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view {
            __data: Ptr::new(rt::EMPTY.as_ptr()),
            __size: 0,
            _of: PhantomData,
        })),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"name"))),
        Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
    ];
    rt::scoped!(VectorJSObjectHandle, objects = VectorJSObjectHandle::new());
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, inobject_properties));
    let object = factory.new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(DirectHandle::from_handle(object), names.p().cast(), arraysize!(names));
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check_eq!(
        inobject_properties,
        object.map().get_in_object_properties(),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(!object.map().is_dictionary_map(), c"!object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Fast object, all inobject properties.
    let inobject_properties = (rt::len(names.p()) * 2) as i32;
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, inobject_properties));
    let object = factory.new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(DirectHandle::from_handle(object), names.p().cast(), arraysize!(names));
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check_eq!(
        inobject_properties,
        object.map().get_in_object_properties(),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(!object.map().is_dictionary_map(), c"!object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Fast object, half inobject properties.
    let inobject_properties = (rt::len(names.p()) / 2) as i32;
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, inobject_properties));
    let object = factory.new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(DirectHandle::from_handle(object), names.p().cast(), arraysize!(names));
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check_eq!(
        inobject_properties,
        object.map().get_in_object_properties(),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(!object.map().is_dictionary_map(), c"!object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Dictionary mode object.
    let function = <DirectHandle<JSFunction>>::from_handle(
        factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
    );
    let object =
        factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
    add_properties(DirectHandle::from_handle(object), names.p().cast(), arraysize!(names));
    JSObject::normalize_properties(
        isolate,
        DirectHandle::from_handle(object),
        PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".p(),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::from_handle(object),
        DirectHandle::from_handle(deleted_property_name),
        DirectHandle::from_handle_js_object(object),
        NONE,
    );
    check!(
        Ptr::to(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::from_handle_js_object(object),
            DirectHandle::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        ))
        .from_just_move(),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check!(object.map().is_dictionary_map(), c"object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Global object.
    let function = <DirectHandle<JSFunction>>::from_handle(
        factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
    );
    JSFunction::ensure_has_initial_map(isolate, function);
    function.initial_map().set_instance_type(instance_types::JS_GLOBAL_OBJECT_TYPE);
    function.initial_map().set_instance_size(JSGlobalObject::HEADER_SIZE);
    function.initial_map().set_in_object_unused_property_fields(0);
    function.initial_map().set_in_object_properties_start_in_words_i32(function.initial_map().instance_size_in_words());
    function.initial_map().set_is_prototype_map(true);
    function.initial_map().set_is_dictionary_map(true);
    function.initial_map().set_may_have_interesting_properties(true);
    let object = Handle_2::<JSObject>::from_handle(factory.new_js_global_object(function));
    add_properties(DirectHandle::from_handle(object), names.p().cast(), arraysize!(names));
    JSObject::add_property(
        isolate,
        DirectHandle::from_handle(object),
        DirectHandle::from_handle(deleted_property_name),
        DirectHandle::from_handle_js_object(object),
        NONE,
    );
    check!(
        Ptr::to(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::from_handle_js_object(object),
            DirectHandle::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        ))
        .from_just_move(),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    check_eq!(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()"
    );
    check!(object.map().is_dictionary_map(), c"object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    for object in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
        let mut name_index: usize = 0;
        while name_index < arraysize!(names) {
            let name = *names.p().cast::<Handle_2<Name>>().add(name_index);
            check!(
                Ptr::to(&mut JSReceiver::has_property_isolate(
                    isolate,
                    DirectHandle::from_handle_js_object(object),
                    DirectHandle::from_handle(name)
                ))
                .from_just_move(),
                c"JSReceiver::HasProperty(isolate, object, name).FromJust()"
            );
            ft.check_true_with_object(Handle::from_handle(object), Handle::from_handle(name), expect_found);
            name_index += 1;
        }
    }
    {
        let mut non_existing_names: [Handle_2<Name>; 7] = [
            Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_a"))),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_bb"))),
            Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_ccc"))),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_dddd"))),
            deleted_property_name,
        ];
        for object in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
            let mut key_index: usize = 0;
            while key_index < arraysize!(non_existing_names) {
                let name = *non_existing_names.p().cast::<Handle_2<Name>>().add(key_index);
                check!(
                    !Ptr::to(&mut JSReceiver::has_property_isolate(
                        isolate,
                        DirectHandle::from_handle_js_object(object),
                        DirectHandle::from_handle(name)
                    ))
                    .from_just_move(),
                    c"!JSReceiver::HasProperty(isolate, object, name).FromJust()"
                );
                ft.check_true_with_object(Handle::from_handle(object), Handle::from_handle(name), expect_not_found);
                key_index += 1;
            }
        }
    }
    let function = <DirectHandle<JSFunction>>::from_handle(
        factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
    );
    let object = factory.new_js_proxy(
        DirectHandle::from_direct_handle_js_function(function),
        DirectHandle::from_handle_js_object(*objects.index_mut(0)),
        false,
    );
    check_eq!(
        instance_types::JS_PROXY_TYPE,
        object.map().instance_type(),
        c"JS_PROXY_TYPE == object->map()->instance_type()"
    );
    ft.check_true_with_object(Handle::from_handle(object), Handle::from_handle(names[0]), expect_bailout);
    let object = Handle_2::<JSObject>::from_handle(isolate.global_proxy());
    check_eq!(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        object.map().instance_type(),
        c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()"
    );
    ft.check_true_with_object(Handle::from_handle(object), Handle::from_handle(names[0]), expect_bailout);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TRY_HAS_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_try_has_own_property() {
    REGISTER_TEST_TRY_HAS_OWN_PROPERTY.p().construct(
        Some(test_try_has_own_property),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TryHasOwnProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_HAS_OWN_PROPERTY.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestTryHasOwnPropertyResult {
    Found,
    NotFound,
    Bailout,
}

#[cfg(feature = "cctest")]
pub unsafe fn test_try_get_own_property() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let not_found_symbol = factory.new_symbol(AllocationType::Old);
    let bailout_symbol = factory.new_symbol(AllocationType::Old);
    {
        let object = m.parameter::<JSReceiver>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() }),
        );
        let unique_name = m.parameter::<Name>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p() }),
        );
        let context = m.get_js_context_parameter();
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                m.cast()
            )
        );
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_bailout = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        let map = m.load_map(TNode::from_t_node_js_receiver(object));
        let instance_type = m.load_map_instance_type(map);
        m.try_get_own_property(
            context,
            TNode::from_t_node_js_receiver(object),
            object,
            map,
            TNode::from_t_node_uint16_t(instance_type),
            unique_name,
            if_found,
            var_value,
            if_not_found,
            if_bailout,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        m.bind(if_found);
        m.return_(m.unchecked_cast_t_node::<Object, Object>(var_value.value()));
        m.bind(if_not_found);
        m.return_(TNode::from_t_node_symbol(m.heap_constant_no_hole::<Symbol, Handle_2<Symbol>>(not_found_symbol)));
        m.bind(if_bailout);
        m.return_(TNode::from_t_node_symbol(m.heap_constant_no_hole::<Symbol, Handle_2<Symbol>>(bailout_symbol)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let deleted_property_name =
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"deleted")));
    let mut names: [Handle_2<Name>; 17] = [
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"bb"))),
        Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"a"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ccc"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"esajefe"))),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"eeeee"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"p1"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"acshw23e"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view {
            __data: Ptr::new(rt::EMPTY.as_ptr()),
            __size: 0,
            _of: PhantomData,
        })),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"dddd"))),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"name"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"p2"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"p3"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"p4"))),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
    ];
    let mut values: [Handle<Object>; 14] = [
        Handle::<Object>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        ),
        Handle::<Object>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle::<Object>::from_handle(factory.internalize_utf8_string(string_view::of(c"a"))),
        Handle::<Object>::from_handle(create_accessor_pair(ft, c"() => 188;".p(), c"() => 199;".p())),
        Handle::<Object>::from_handle(factory.new_function_for_testing(DirectHandle::from_handle(
            factory.internalize_utf8_string(string_view::of(c"bb")),
        ))),
        Handle::<Object>::from_handle(factory.internalize_utf8_string(string_view::of(c"ccc"))),
        Handle::<Object>::from_handle(create_accessor_pair(ft, c"() => 88;".p(), Ptr::null())),
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(1), isolate)),
        Handle::<Object>::from_handle(factory.internalize_utf8_string(string_view {
            __data: Ptr::new(rt::EMPTY.as_ptr()),
            __size: 0,
            _of: PhantomData,
        })),
        Handle::<Object>::from_handle(create_accessor_pair(ft, Ptr::null(), c"() => 99;".p())),
        Handle::<Object>::from_handle(factory.new_heap_number_young(4.2)),
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(153), isolate)),
        Handle::<Object>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(
                factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
            ),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )),
        Handle::<Object>::from_handle(factory.new_private_symbol(AllocationType::Old)),
    ];
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed(V8_FLAGS.random_seed.to_value() as isize));
    rt::scoped!(VectorJSObjectHandle, objects = VectorJSObjectHandle::new());
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, inobject_properties));
    let object = factory.new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::from_handle(object),
        names.p().cast(),
        arraysize!(names),
        values.p().cast(),
        arraysize!(values),
        rand_gen.next_int(),
    );
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check_eq!(
        inobject_properties,
        object.map().get_in_object_properties(),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(!object.map().is_dictionary_map(), c"!object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Fast object, all inobject properties.
    let inobject_properties = (rt::len(names.p()) * 2) as i32;
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, inobject_properties));
    let object = factory.new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::from_handle(object),
        names.p().cast(),
        arraysize!(names),
        values.p().cast(),
        arraysize!(values),
        rand_gen.next_int(),
    );
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check_eq!(
        inobject_properties,
        object.map().get_in_object_properties(),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(!object.map().is_dictionary_map(), c"!object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Fast object, half inobject properties.
    let inobject_properties = (rt::len(names.p()) / 2) as i32;
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, inobject_properties));
    let object = factory.new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::from_handle(object),
        names.p().cast(),
        arraysize!(names),
        values.p().cast(),
        arraysize!(values),
        rand_gen.next_int(),
    );
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check_eq!(
        inobject_properties,
        object.map().get_in_object_properties(),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(!object.map().is_dictionary_map(), c"!object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Dictionary mode object.
    let function = <DirectHandle<JSFunction>>::from_handle(
        factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
    );
    let object =
        factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
    add_properties_with_values(
        DirectHandle::from_handle(object),
        names.p().cast(),
        arraysize!(names),
        values.p().cast(),
        arraysize!(values),
        rand_gen.next_int(),
    );
    JSObject::normalize_properties(
        isolate,
        DirectHandle::from_handle(object),
        PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".p(),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::from_handle(object),
        DirectHandle::from_handle(deleted_property_name),
        DirectHandle::from_handle_js_object(object),
        NONE,
    );
    check!(
        Ptr::to(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::from_handle_js_object(object),
            DirectHandle::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        ))
        .from_just_move(),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    check_eq!(
        instance_types::JS_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_OBJECT_TYPE == object->map()->instance_type()"
    );
    check!(object.map().is_dictionary_map(), c"object->map()->is_dictionary_map()");
    objects.push_back_copy(object);
    // Global object.
    let object = isolate.global_object();
    add_properties_with_values(
        DirectHandle::from_handle_js_global_object(object),
        names.p().cast(),
        arraysize!(names),
        values.p().cast(),
        arraysize!(values),
        rand_gen.next_int(),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::from_handle_js_global_object(object),
        DirectHandle::from_handle(deleted_property_name),
        DirectHandle::from_handle_js_global_object(object),
        NONE,
    );
    check!(
        Ptr::to(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::from_handle_js_global_object(object),
            DirectHandle::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        ))
        .from_just_move(),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    check_eq!(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()"
    );
    check!(object.map().is_dictionary_map(), c"object->map()->is_dictionary_map()");
    objects.push_back_move(Handle_2::<JSObject>::from_handle(object));
    // TODO(ishell): test proxy and interceptors when they are supported.

    for object in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
        let mut name_index: usize = 0;
        while name_index < arraysize!(names) {
            let name = *names.p().cast::<Handle_2<Name>>().add(name_index);
            let expected_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                JSReceiver::get_property(
                    isolate,
                    DirectHandle::from_handle_js_object(object),
                    DirectHandle::from_handle(name),
                )
                .to_handle_checked_2(),
            );
            let value = DirectHandle::<Object, Handle<Object>>::from_handle(
                ft.call_with_arg1_js_object(object, name).to_handle_checked_2(),
            );
            check!(
                Object::same_value(expected_value.deref_object(), value.deref_object()),
                c"Object::SameValue(*expected_value, *value)"
            );
            name_index += 1;
        }
    }
    {
        let mut non_existing_names: [Handle_2<Name>; 7] = [
            Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_a"))),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_bb"))),
            Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_ccc"))),
            Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ne_dddd"))),
            deleted_property_name,
        ];
        for object in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
            let mut key_index: usize = 0;
            while key_index < arraysize!(non_existing_names) {
                let name = *non_existing_names.p().cast::<Handle_2<Name>>().add(key_index);
                let expected_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    JSReceiver::get_property(
                        isolate,
                        DirectHandle::from_handle_js_object(object),
                        DirectHandle::from_handle(name),
                    )
                    .to_handle_checked_2(),
                );
                check!(is_undefined_object(expected_value.deref_object()), c"IsUndefined(*expected_value)");
                let value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    ft.call_with_arg1_js_object(object, name).to_handle_checked_2(),
                );
                let _cmp = cmp_eq_impl_tagged_object_2(not_found_symbol.deref(), value.deref_object());
                rt::check!(_cmp, v8_fatal, c"*not_found_symbol == *value");
                key_index += 1;
            }
        }
    }
    let function = <DirectHandle<JSFunction>>::from_handle(
        factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
    );
    let object = factory.new_js_proxy(
        DirectHandle::from_direct_handle_js_function(function),
        DirectHandle::from_handle_js_object(*objects.index_mut(0)),
        false,
    );
    check_eq!(
        instance_types::JS_PROXY_TYPE,
        object.map().instance_type(),
        c"JS_PROXY_TYPE == object->map()->instance_type()"
    );
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_js_proxy(object, names[0]).to_handle_checked_2(),
    );
    // Proxies are not supported yet.
    let _cmp = cmp_eq_impl_tagged_object_2(bailout_symbol.deref(), value.deref_object());
    rt::check!(_cmp, v8_fatal, c"*bailout_symbol == *value");
    let object = Handle_2::<JSObject>::from_handle(isolate.global_proxy());
    check_eq!(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        object.map().instance_type(),
        c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()"
    );
    // Global proxies are not supported yet.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_js_object(object, names[0]).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_tagged_object_2(bailout_symbol.deref(), value.deref_object());
    rt::check!(_cmp, v8_fatal, c"*bailout_symbol == *value");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TRY_GET_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_try_get_own_property() {
    REGISTER_TEST_TRY_GET_OWN_PROPERTY.p().construct(
        Some(test_try_get_own_property),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TryGetOwnProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_GET_OWN_PROPERTY.p());
}

pub unsafe fn add_element(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    index: u32,
    value: DirectHandle<Object, Handle<Object>>,
    attributes: PropertyAttributes,
) {
    JSObject::add_data_element(isolate, object, index, value, attributes);
}

#[cfg(feature = "cctest")]
pub unsafe fn test_try_lookup_element() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let object = m.parameter::<HeapObject>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_48_VALUE.p() }),
        );
        let index = m.smi_untag(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_84_VALUE.p() }),
        ));
        let expected_result = m.unchecked_parameter::<MaybeObject>(3);
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_bailout = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_absent = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        let map = m.load_map(object);
        let instance_type = m.load_map_instance_type(map);
        m.try_lookup_element(
            object,
            map,
            TNode::from_t_node_uint16_t(instance_type),
            index,
            if_found,
            if_absent,
            if_not_found,
            if_bailout,
        );
        m.bind(if_found);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryLookupElementResult::Found as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_109_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_absent);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryLookupElementResult::Absent as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_119_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_not_found);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryLookupElementResult::NotFound as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_99_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_bailout);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_result),
                TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(TestTryLookupElementResult::Bailout as i32))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_16_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(passed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(failed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let factory = isolate.factory();
    let smi0 = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
    let smi1 = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(1).base), isolate);
    let smi7 = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(7).base), isolate);
    let smi13 = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(13).base), isolate);
    let smi42 = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(42).base), isolate);
    let expect_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryLookupElementResult::Found as i32).base),
        isolate,
    );
    let expect_absent = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryLookupElementResult::Absent as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryLookupElementResult::NotFound as i32).base),
        isolate,
    );
    let expect_bailout = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestTryLookupElementResult::Bailout as i32).base),
        isolate,
    );
    let object = factory.new_js_array(0, ElementsKind::PACKED_SMI_ELEMENTS, AllocationType::Young);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 0, DirectHandle::from_handle(smi0), NONE);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 1, DirectHandle::from_handle(smi0), NONE);
    let _cmp = matches!(object.map().elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
    rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 0))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 1))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 7))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi7, expect_not_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 13))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi13, expect_not_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 42))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi42, expect_not_found);
    let object = factory.new_js_array(0, ElementsKind::HOLEY_SMI_ELEMENTS, AllocationType::Young);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 0, DirectHandle::from_handle(smi0), NONE);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 13, DirectHandle::from_handle(smi0), NONE);
    let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_SMI_ELEMENTS);
    rt::check!(_cmp, v8_fatal, c"HOLEY_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 0))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 1))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_not_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 7))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi7, expect_not_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 13))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi13, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 42))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi42, expect_not_found);
    let object = factory.new_js_array(0, ElementsKind::PACKED_ELEMENTS, AllocationType::Young);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 0, DirectHandle::from_handle(smi0), NONE);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 1, DirectHandle::from_handle(smi0), NONE);
    let _cmp = matches!(object.map().elements_kind(), ElementsKind::PACKED_ELEMENTS);
    rt::check!(_cmp, v8_fatal, c"PACKED_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 0))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 1))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 7))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi7, expect_not_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 13))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi13, expect_not_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 42))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi42, expect_not_found);
    let object = factory.new_js_array(0, ElementsKind::HOLEY_ELEMENTS, AllocationType::Young);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 0, DirectHandle::from_handle(smi0), NONE);
    add_element(isolate, DirectHandle::from_handle_js_array(object), 13, DirectHandle::from_handle(smi0), NONE);
    let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
    rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 0))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 1))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_not_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 7))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi7, expect_not_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 13))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi13, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_array(object), 42))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi42, expect_not_found);
    {
        let buffer = ArrayBuffer::make_usize(isolate.cast(), 8, BackingStoreInitializationMode::ZeroInitialized);
        let object = factory.new_js_typed_array(
            EXTERNAL_INT32_ARRAY,
            Utils::open_direct_handle_array_buffer(buffer.deref()),
            0,
            2,
            false,
        );
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::INT32_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"INT32_ELEMENTS == object->map()->elements_kind()");
        rt::check!(
            Ptr::to(&mut JSReceiver::has_element(
                isolate,
                <DirectHandle<JSReceiver>>::from_handle_js_typed_array(object),
                0
            ))
            .from_just_move(),
            v8_fatal,
            c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
        );
        ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
        rt::check!(
            Ptr::to(&mut JSReceiver::has_element(
                isolate,
                <DirectHandle<JSReceiver>>::from_handle_js_typed_array(object),
                1
            ))
            .from_just_move(),
            v8_fatal,
            c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
        );
        ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_found);
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            -10,
            isolate,
            ft,
            expect_absent
        );
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            13,
            isolate,
            ft,
            expect_absent
        );
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            42,
            isolate,
            ft,
            expect_absent
        );
        {
            let _backing_store = rt::scoped(buffer.get_backing_store());
            buffer.detach_with_key(Local::new()).check();
        }
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            0,
            isolate,
            ft,
            expect_absent
        );
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            1,
            isolate,
            ft,
            expect_absent
        );
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            -10,
            isolate,
            ft,
            expect_absent
        );
        check_absent!(
            DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
            Handle::<Object>::from_handle(object),
            13,
            isolate,
            ft,
            expect_absent
        );
        let smi = Handle::<Smi>::with_object_smi(Smi::from_int(42), isolate);
        rt::local!(PropertyKey, key = PropertyKey::construct::<Smi, Handle<Smi>>(isolate, smi));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<JSAny, Handle<JSAny>>::from_handle_js_typed_array(object),
                *key,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        rt::check!(
            !Ptr::to(&mut JSReceiver::has_property(it)).from_just_move(),
            v8_fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        ft.check_true_with_object(Handle::<Object>::from_handle(object), Handle::from_handle_smi(smi), expect_absent);
    }
    let constructor = <DirectHandle<JSFunction>>::from_handle(isolate.string_function());
    let object =
        factory.new_js_object(constructor, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
    let str_ = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"ab")));
    cast::<JSPrimitiveWrapper, JSObject, _, Handle_2<JSPrimitiveWrapper>>(object)
        .set_value(TaggedUnion::from_tagged(str_.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    add_element(isolate, DirectHandle::from_handle(object), 13, DirectHandle::from_handle(smi0), NONE);
    let _cmp = matches!(object.map().elements_kind(), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS);
    rt::check!(_cmp, v8_fatal, c"FAST_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 0))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 1))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 7))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi7, expect_not_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 13))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi13, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 42))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi42, expect_not_found);
    let constructor = <DirectHandle<JSFunction>>::from_handle(isolate.string_function());
    let object =
        factory.new_js_object(constructor, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
    let str_ = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"ab")));
    cast::<JSPrimitiveWrapper, JSObject, _, Handle_2<JSPrimitiveWrapper>>(object)
        .set_value(TaggedUnion::from_tagged(str_.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    add_element(isolate, DirectHandle::from_handle(object), 13, DirectHandle::from_handle(smi0), NONE);
    JSObject::normalize_elements(isolate, DirectHandle::from_handle(object));
    let _cmp = matches!(object.map().elements_kind(), ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS);
    rt::check!(_cmp, v8_fatal, c"SLOW_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 0))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi0, expect_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 1))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi1, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 7))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi7, expect_not_found);
    rt::check!(
        Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 13))
            .from_just_move(),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi13, expect_found);
    rt::check!(
        !Ptr::to(&mut JSReceiver::has_element(isolate, <DirectHandle<JSReceiver>>::from_handle_js_object(object), 42))
            .from_just_move(),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    ft.check_true_with_object(Handle::<Object>::from_handle(object), smi42, expect_not_found);
    // TODO(ishell): uncomment once NO_ELEMENTS kind is supported.
    //  {
    //    Handle<Map> map = Map::Create(isolate, 0);
    //    map->set_elements_kind(NO_ELEMENTS);
    //    Handle<JSObject> object = factory->new_js_object_from_map(map);
    //    CHECK_EQ(NO_ELEMENTS, object->map()->elements_kind());
    //
    //    CHECK_NOT_FOUND(object, 0);
    //    CHECK_NOT_FOUND(object, 1);
    //    CHECK_NOT_FOUND(object, 7);
    //    CHECK_NOT_FOUND(object, 13);
    //    CHECK_NOT_FOUND(object, 42);
    //  }

    let handler = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let function = <DirectHandle<JSFunction>>::from_handle(
        factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
    );
    let object = factory.new_js_proxy(
        DirectHandle::from_direct_handle_js_function(function),
        DirectHandle::from_direct_handle_js_array(handler),
        false,
    );
    check_eq!(
        instance_types::JS_PROXY_TYPE,
        object.map().instance_type(),
        c"JS_PROXY_TYPE == object->map()->instance_type()"
    );
    ft.check_true_with_object(Handle::from_handle(object), smi0, expect_bailout);
    let object = Handle_2::<JSObject>::from_handle(isolate.global_object());
    check_eq!(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        object.map().instance_type(),
        c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()"
    );
    ft.check_true_with_object(Handle::from_handle(object), smi0, expect_bailout);
    let object = Handle_2::<JSObject>::from_handle(isolate.global_proxy());
    check_eq!(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        object.map().instance_type(),
        c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()"
    );
    ft.check_true_with_object(Handle::from_handle(object), smi0, expect_bailout);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TRY_LOOKUP_ELEMENT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_try_lookup_element() {
    REGISTER_TEST_TRY_LOOKUP_ELEMENT.p().construct(
        Some(test_try_lookup_element),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TryLookupElement".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_LOOKUP_ELEMENT.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestTryLookupElementResult {
    Found,
    Absent,
    NotFound,
    Bailout,
}

#[cfg(feature = "cctest")]
macro_rules! check_absent {
    ($object:expr, $object_2:expr, $index:expr, $isolate:expr, $ft:expr, $expect_absent:expr) => {{
        let smi = crate::src::handles::handles::Handle::<crate::src::objects::smi::Smi>::with_object_smi(
            crate::src::objects::smi::Smi::from_int($index),
            $isolate,
        );
        rt::local!(
            crate::src::objects::lookup::PropertyKey,
            key = crate::src::objects::lookup::PropertyKey::construct::<
                crate::src::objects::smi::Smi,
                crate::src::handles::handles::Handle<crate::src::objects::smi::Smi>,
            >($isolate, smi)
        );
        rt::local!(
            crate::src::objects::lookup::LookupIterator,
            it = crate::src::objects::lookup::LookupIterator::construct_with_key(
                $isolate,
                $object,
                *key,
                crate::src::objects::lookup::LookupIteratorConfiguration::DEFAULT
            )
        );
        rt::check!(
            !Ptr::to(&mut crate::src::objects::js_objects::JSReceiver::has_property(it)).from_just_move(),
            crate::src::base::logging::v8_fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        $ft.check_true_with_object(
            $object_2,
            crate::src::handles::handles::Handle::from_handle_smi(smi),
            $expect_absent,
        );
    }};
}
#[cfg(feature = "cctest")]
pub(crate) use check_absent;

#[cfg(feature = "cctest")]
pub unsafe fn test_allocate_js_object_from_map() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    {
        let map = m
            .parameter::<Map>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_70_VALUE.p() }));
        let properties = m.parameter::<HeapObject>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_57_VALUE.p() }),
        );
        let elements = m.parameter::<FixedArray>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_90_VALUE.p() }),
        );
        let result = m.allocate_js_object_from_map(
            map,
            optional_3::from_value_2(properties),
            optional_3::from_value_2(elements),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        rt::object!(done = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        m.goto_if_not(TNode::from_t_node(m.is_js_array_map(map)), done, GotoHint::None);
        // JS array verification requires the length field to be set.
        m.store_object_field_no_write_barrier_i32::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSArray, length) as i32,
            m.smi_constant_i32(0),
        );
        m.goto(done);
        m.bind(done);
        m.return_(TNode::from_t_node_js_object(result));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut maps: [Handle_2<Map>; 2] = [
        handle::<_, Handle_2<Map>>(isolate.object_function().initial_map(), isolate),
        handle::<_, Handle_2<Map>>(isolate.array_function().initial_map(), isolate),
    ];
    let empty_fixed_array = factory.empty_fixed_array();
    let empty_property_array = <DirectHandle<PropertyArray>>::from_handle(factory.empty_property_array());
    let mut i: usize = 0;
    while i < arraysize!(maps) {
        let map = *maps.p().cast::<Handle_2<Map>>().add(i);
        let result = <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
            ft.call_with_arg1_map_fixed_array(map, empty_fixed_array, empty_fixed_array).to_handle_checked_2(),
        ));
        check_eq_5!(result.map(), map.deref(), c"result->map() == *map");
        let _cmp = cmp_eq_impl_tagged_tagged_2(result.property_array(), empty_property_array.deref());
        rt::check!(_cmp, v8_fatal, c"result->property_array() == *empty_property_array");
        let _cmp = cmp_eq_impl_tagged_tagged_2(result.elements(), empty_fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"result->elements() == *empty_fixed_array");
        check!(result.has_fast_properties(), c"result->HasFastProperties()");
        i += 1;
    }
    // TODO(cbruni): handle in-object properties
    let object = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
        compile_run_str(c"var object = {a:1,b:2, 1:1, 2:2}; object".p()).deref().cast(),
    ));
    JSObject::normalize_properties(
        isolate,
        object,
        PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
        0,
        c"Normalize".p(),
    );
    let properties = Handle_2::<HeapObject>::from_handle(handle::<_, Handle_2<NameDictionary>>(
        object.property_dictionary(),
        isolate,
    ));
    let result = <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
        ft.call_with_arg1_map_heap_object(
            handle(object.map(), isolate),
            properties,
            handle(object.elements(), isolate),
        )
        .to_handle_checked_2(),
    ));
    check_eq_5!(result.map(), object.map(), c"result->map() == object->map()");
    check_eq_5!(
        result.property_dictionary(),
        object.property_dictionary(),
        c"result->property_dictionary() == object->property_dictionary()"
    );
    check!(!result.has_fast_properties(), c"!result->HasFastProperties()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATE_JS_OBJECT_FROM_MAP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocate_js_object_from_map() {
    REGISTER_TEST_ALLOCATE_JS_OBJECT_FROM_MAP.p().construct(
        Some(test_allocate_js_object_from_map),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocateJSObjectFromMap".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_JS_OBJECT_FROM_MAP.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_allocation_folding_csa() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    let num_arrays: u32 = 7;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let length = m.smi_untag(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() })),
    );
    let result = m.unchecked_cast_t_node::<FixedArray, FixedArrayBase>(m.allocate_fixed_array_int_ptr_t(
        ElementsKind::PACKED_ELEMENTS,
        length,
        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        optional_3::from_nullopt_t(NULLOPT),
    ));
    let mut i: u32 = 1;
    while i <= num_arrays {
        let array_length = (i as i32).wrapping_mul(TAGGED_SIZE);
        let array = m.allocate_byte_array(
            m.uint_ptr_constant(array_length as usize),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        m.store_fixed_array_element_object(
            result,
            i.wrapping_sub(1) as i32,
            TNode::from_t_node_byte_array(array),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        i += 1;
    }
    m.return_(TNode::from_t_node_fixed_array(result));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let fixed_array_length = Handle::<Smi>::with_object_smi(Smi::from_uint(num_arrays), isolate);
    let result = <DirectHandle<FixedArray>>::from_handle(cast::<FixedArray, Object, _, Handle_2<FixedArray>>(
        ft.call_with_arg1_smi(fixed_array_length).to_handle_checked_2(),
    ));
    check_eq!(*Ptr::to(&mut result.length()).value_move(), num_arrays, c"result->length().value() == kNumArrays");
    check!(
        is_aligned_usize_i32(HeapObject::address(&result), TAGGED_SIZE),
        c"IsAligned(result->address(), kTaggedSize)"
    );
    let mut prev_array = <Tagged<ByteArray>>::new();
    let mut i: u32 = 1;
    while i <= num_arrays {
        let current_array = cast::<ByteArray, Object, _, Tagged<ByteArray>>(result.get(i.wrapping_sub(1)));
        check!(
            is_aligned_usize_i32(current_array.base.address(), TAGGED_SIZE),
            c"IsAligned(current_array.address(), kTaggedSize)"
        );
        check_eq!(
            *Ptr::to(&mut current_array.length()).value_move(),
            i * TAGGED_SIZE as u32,
            c"current_array->length().value() == i * kTaggedSize"
        );
        if i != 1 {
            // TODO(v8:13070): Align prev_array.allocated_size() to the allocation
            // size.
            check_eq!(
                prev_array.base.address().wrapping_add(prev_array.allocated_size() as usize),
                current_array.base.address(),
                c"prev_array.address() + prev_array->AllocatedSize() == current_array.address()"
            );
        }
        prev_array = current_array;
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATION_FOLDING_CSA: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocation_folding_csa() {
    REGISTER_TEST_ALLOCATION_FOLDING_CSA.p().construct(
        Some(test_allocation_folding_csa),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocationFoldingCSA".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATION_FOLDING_CSA.p());
}

/// Tests that allocation code emitted by {csa_alloc} yields ordered hash tables
/// identical to those produced by {alloc}.
#[cfg(feature = "cctest")]
pub unsafe fn test_dictionary_allocation<Dictionary: Copy>(
    csa_alloc: Ptr<function_4<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<Dictionary>>>,
    alloc_: Ptr<function_4<*mut Isolate, i32, Handle_2<Dictionary>>>,
    max_capacity: i32,
) where
    Dictionary: TestDictionaryAllocationValue,
    TNode<Object>: New<TNode<Dictionary>, Dictionary>,
{
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let capacity = m.parameter_2::<Smi>(
        1,
        SourceLocation::current(source_location { __ptr: <Dictionary as TestDictionaryAllocationValue>::value().p() }),
    );
    let result = csa_alloc.call_3(m, m.smi_untag(capacity));
    m.return_(<TNode<Object> as New<TNode<Dictionary>, Dictionary>>::new(result));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut i: i32 = 0;
    while i < max_capacity {
        let result = <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, Object, _, Handle_2<HeapObject>>(
            ft.call_with_arg1_smi(handle(Smi::from_int(i), isolate)).to_handle_checked_2(),
        ));
        let dict = <DirectHandle<Dictionary>>::from_handle(alloc_.call_isolate(isolate, i));
        // Both dictionaries should be memory equal.
        let size = dict.arrow().arrow().arrow().cast::<HeapObject>().size();
        check_eq!(
            0,
            rt::memcmp(
                Ptr::new(dict.arrow().arrow().arrow().cast::<HeapObject>().address() as *mut rt::c_void),
                Ptr::new(result.arrow().arrow_heap_object().arrow().address() as *mut rt::c_void),
                size as usize
            ),
            c"0 == memcmp(reinterpret_cast<void*>(dict->address()), reinterpret_cast<void*>(result->address()), size)"
        );
        i = rt::f64_to_i32(i as f64 * 1.1 + 1.0);
    }
}

pub trait TestDictionaryAllocationValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "cctest")]
pub unsafe fn test_allocate_name_dictionary() {
    let csa_alloc = TestAllocateNameDictionaryClosure { _empty: 0 };
    let alloc_ = |isolate: Ptr<Isolate>, capacity: i32| {
        NameDictionary::make::<_, 0>(
            isolate,
            capacity,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
    };
    rt::object!(function_21, t = function_21::construct::<TestAllocateNameDictionaryClosure>(csa_alloc));
    rt::scoped!(function_4<*mut Isolate, i32, Handle_2<NameDictionary>>, t_2 = rt::function!(alloc_(_, _)));
    test_dictionary_allocation(t, t_2.p(), 256);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATE_NAME_DICTIONARY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocate_name_dictionary() {
    REGISTER_TEST_ALLOCATE_NAME_DICTIONARY.p().construct(
        Some(test_allocate_name_dictionary),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocateNameDictionary".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_NAME_DICTIONARY.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateNameDictionaryClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl TestAllocateNameDictionaryClosure {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn call(&self, m: Ptr<CodeStubAssembler>, cap: TNode<IntPtrT>) -> TNode<NameDictionary> {
        m.allocate_name_dictionary_int_ptr_t(
            cap,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        )
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_allocate_ordered_name_dictionary() {
    let csa_alloc = TestAllocateOrderedNameDictionaryClosure { _empty: 0 };
    let alloc_ = |isolate: Ptr<Isolate>, capacity: i32| {
        OrderedNameDictionary::allocate(isolate, capacity, AllocationType::Young).to_handle_checked()
    };
    rt::object!(function_25, t = function_25::construct::<TestAllocateOrderedNameDictionaryClosure>(csa_alloc));
    rt::scoped!(function_4<*mut Isolate, i32, Handle_2<OrderedNameDictionary>>, t_2 = rt::function!(alloc_(_, _)));
    test_dictionary_allocation(t, t_2.p(), 256);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATE_ORDERED_NAME_DICTIONARY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocate_ordered_name_dictionary() {
    REGISTER_TEST_ALLOCATE_ORDERED_NAME_DICTIONARY.p().construct(
        Some(test_allocate_ordered_name_dictionary),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocateOrderedNameDictionary".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ORDERED_NAME_DICTIONARY.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedNameDictionaryClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl TestAllocateOrderedNameDictionaryClosure {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn call(&self, m: Ptr<CodeStubAssembler>, cap: TNode<IntPtrT>) -> TNode<OrderedNameDictionary> {
        m.allocate_ordered_name_dictionary(cap)
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_allocate_ordered_hash_set() {
    // ignoring capacitites, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashSetClosure { _empty: 0 };
    let alloc_ = |isolate: Ptr<Isolate>, capacity: i32| {
        OrderedHashSet::allocate(isolate, INITIAL_CAPACITY, AllocationType::Young).to_handle_checked()
    };
    rt::object!(function_24, t = function_24::construct::<TestAllocateOrderedHashSetClosure>(csa_alloc));
    rt::scoped!(function_4<*mut Isolate, i32, Handle_2<OrderedHashSet>>, t_2 = rt::function!(alloc_(_, _)));
    test_dictionary_allocation(t, t_2.p(), 1);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATE_ORDERED_HASH_SET: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocate_ordered_hash_set() {
    REGISTER_TEST_ALLOCATE_ORDERED_HASH_SET.p().construct(
        Some(test_allocate_ordered_hash_set),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocateOrderedHashSet".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ORDERED_HASH_SET.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashSetClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl TestAllocateOrderedHashSetClosure {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn call(&self, m: Ptr<CodeStubAssembler>, cap: TNode<IntPtrT>) -> TNode<OrderedHashSet> {
        m.allocate_ordered_hash_set()
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_allocate_ordered_hash_map() {
    // ignoring capacities, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashMapClosure { _empty: 0 };
    let alloc_ = |isolate: Ptr<Isolate>, capacity: i32| {
        OrderedHashMap::allocate(isolate, INITIAL_CAPACITY, AllocationType::Young).to_handle_checked()
    };
    rt::object!(function_23, t = function_23::construct::<TestAllocateOrderedHashMapClosure>(csa_alloc));
    rt::scoped!(function_4<*mut Isolate, i32, Handle_2<OrderedHashMap>>, t_2 = rt::function!(alloc_(_, _)));
    test_dictionary_allocation(t, t_2.p(), 1);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATE_ORDERED_HASH_MAP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocate_ordered_hash_map() {
    REGISTER_TEST_ALLOCATE_ORDERED_HASH_MAP.p().construct(
        Some(test_allocate_ordered_hash_map),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocateOrderedHashMap".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ORDERED_HASH_MAP.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashMapClosure {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl TestAllocateOrderedHashMapClosure {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn call(&self, m: Ptr<CodeStubAssembler>, cap: TNode<IntPtrT>) -> TNode<OrderedHashMap> {
        m.allocate_ordered_hash_map()
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_pop_and_return_from_js_builtin_with_stack_parameters() {
    let isolate = CcTest::init_isolate_once();
    let num_stack_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_stack_params),
            c"test".p()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        m.pop_and_return(
            m.smi_untag(m.parameter_2::<Smi>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_122_VALUE.p() }),
            ))
            .to_node_ptr(),
            m.smi_constant_smi(Smi::from_int(1234)).to_node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    asm_tester.generate_code();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_POP_AND_RETURN_FROM_JS_BUILTIN_WITH_STACK_PARAMETERS: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_pop_and_return_from_js_builtin_with_stack_parameters() {
    REGISTER_TEST_POP_AND_RETURN_FROM_JS_BUILTIN_WITH_STACK_PARAMETERS.p().construct(
        Some(test_pop_and_return_from_js_builtin_with_stack_parameters),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"PopAndReturnFromJSBuiltinWithStackParameters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_FROM_JS_BUILTIN_WITH_STACK_PARAMETERS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_pop_and_return_from_tfc_builtin_with_stack_parameters() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFC-style builtin with stack arguments.
    // For the testing purposes we need any interface descriptor that has at
    // least one argument passed on stack.
    check_lt!(
        0,
        StaticCallInterfaceDescriptor::<FlattenIntoArrayWithMapFnDescriptor>::get_stack_parameter_count::<
            5,
            FirstInvalidRegisterHelper<5, 1>,
            FirstInvalidRegisterHelper<5, 2>,
            2,
            FirstInvalidRegisterHelper<5, 3>,
            3,
            FirstInvalidRegisterHelper<5, 4>,
            4,
            FirstInvalidRegisterHelper_2<5>,
            5,
            (),
            0,
            StaticCallInterfaceDescriptor<FlattenIntoArrayWithMapFnDescriptor>,
            { FlattenIntoArrayWithMapFnDescriptor::MAX_REGISTER_PARAMS },
        >(),
        c"0 < Descriptor::GetStackParameterCount()"
    );
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            Ptr::to(&mut FlattenIntoArrayWithMapFnDescriptor::new().base.base),
            c"test".p()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        m.pop_and_return(
            m.smi_untag(m.parameter_2::<Smi>(
                0,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_126_VALUE.p() }),
            ))
            .to_node_ptr(),
            m.smi_constant_smi(Smi::from_int(1234)).to_node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    asm_tester.generate_code();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_POP_AND_RETURN_FROM_TFC_BUILTIN_WITH_STACK_PARAMETERS: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_pop_and_return_from_tfc_builtin_with_stack_parameters() {
    REGISTER_TEST_POP_AND_RETURN_FROM_TFC_BUILTIN_WITH_STACK_PARAMETERS.p().construct(
        Some(test_pop_and_return_from_tfc_builtin_with_stack_parameters),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"PopAndReturnFromTFCBuiltinWithStackParameters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_FROM_TFC_BUILTIN_WITH_STACK_PARAMETERS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_pop_and_return_constant() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            Ptr::to(&mut JSTrampolineDescriptor::new().base.base.base),
            c"test".p()
        )
    );
    let formal_params: i32 = 0;
    let actual_params: i32 = 4 + kJSArgcReceiverSlots;
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let argc = m.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        m.fast_check(m.word32_equal_word32_t(
            TNode::from_t_node_int32_t(argc),
            TNode::from_t_node_int32_t(m.int32_constant(actual_params)),
        ));
        let pop_count = actual_params;
        m.pop_and_return(m.int_ptr_constant(pop_count as isize).to_node_ptr(), m.smi_constant_i32(1234).to_node_ptr());
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), formal_params)
    );
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle::<JSAny>::from_handle(isolate.factory().undefined_value());
    let expected_result = Handle::<Smi>::with_object_smi(Smi::from_int(1234), isolate);
    // Pass kActualParams arguments.
    call_function_with_stack_pointer_checks(
        isolate,
        Handle::from_handle_smi(expected_result),
        Handle::from_handle(ft.function),
        receiver,
        Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(3), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(4), isolate),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_POP_AND_RETURN_CONSTANT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_pop_and_return_constant() {
    REGISTER_TEST_POP_AND_RETURN_CONSTANT.p().construct(
        Some(test_pop_and_return_constant),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"PopAndReturnConstant".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_CONSTANT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_pop_and_return_variable() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            Ptr::to(&mut JSTrampolineDescriptor::new().base.base.base),
            c"test".p()
        )
    );
    let formal_params: i32 = 0;
    let actual_params: i32 = 4 + kJSArgcReceiverSlots;
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let argc = m.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        m.fast_check(m.word32_equal_word32_t(
            TNode::from_t_node_int32_t(argc),
            TNode::from_t_node_int32_t(m.int32_constant(actual_params)),
        ));
        let pop_count = actual_params;
        m.pop_and_return(m.int_ptr_constant(pop_count as isize).to_node_ptr(), m.smi_constant_i32(1234).to_node_ptr());
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), formal_params)
    );
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle::<JSAny>::from_handle(isolate.factory().undefined_value());
    let expected_result = Handle::<Smi>::with_object_smi(Smi::from_int(1234), isolate);
    // Pass kActualParams arguments.
    call_function_with_stack_pointer_checks(
        isolate,
        Handle::from_handle_smi(expected_result),
        Handle::from_handle(ft.function),
        receiver,
        Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(3), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(4), isolate),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_POP_AND_RETURN_VARIABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_pop_and_return_variable() {
    REGISTER_TEST_POP_AND_RETURN_VARIABLE.p().construct(
        Some(test_pop_and_return_variable),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"PopAndReturnVariable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_VARIABLE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_one_to_two_byte_string_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = StringBuiltinsAssembler::construct(asm_tester.state()));
    m.copy_string_characters(
        m.parameter::<String>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_61_VALUE.p() })),
        m.parameter::<String>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
        ),
        m.int_ptr_constant(0),
        m.int_ptr_constant(0),
        m.int_ptr_constant(5),
        StringEncoding::ONE_BYTE_ENCODING,
        StringEncoding::TWO_BYTE_ENCODING,
    );
    m.return_(TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(0))));
    let string1 = isolate.factory().internalize_utf8_string(string_view::of(c"abcde"));
    let mut array: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2 = isolate
        .factory()
        .new_string_from_two_byte(array_vector(array.p()).to_vector(), AllocationType::Young)
        .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call_with_arg1_string_string(string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    let _cmp = *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(0) as i32
        == *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(0) as i32;
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(1) as i32
        == *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(1) as i32;
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(2) as i32
        == *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(2) as i32;
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(3) as i32
        == *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(3) as i32;
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(4) as i32
        == *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(4) as i32;
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[4]"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ONE_TO_TWO_BYTE_STRING_COPY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_one_to_two_byte_string_copy() {
    REGISTER_TEST_ONE_TO_TWO_BYTE_STRING_COPY.p().construct(
        Some(test_one_to_two_byte_string_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"OneToTwoByteStringCopy".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ONE_TO_TWO_BYTE_STRING_COPY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_one_to_one_byte_string_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = StringBuiltinsAssembler::construct(asm_tester.state()));
    m.copy_string_characters(
        m.parameter::<String>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() })),
        m.parameter::<String>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_72_VALUE.p() })),
        m.int_ptr_constant(0),
        m.int_ptr_constant(0),
        m.int_ptr_constant(5),
        StringEncoding::ONE_BYTE_ENCODING,
        StringEncoding::ONE_BYTE_ENCODING,
    );
    m.return_(TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(0))));
    let string1 = isolate.factory().internalize_utf8_string(string_view::of(c"abcde"));
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2 = isolate
        .factory()
        .new_string_from_one_byte(array_vector(array.p()).to_vector(), AllocationType::Young)
        .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call_with_arg1_string_string(string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(0),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(0),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]"
    );
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(1),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(1),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]"
    );
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(2),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(2),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]"
    );
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(3),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(3),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(4),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(4),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[4]"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_one_to_one_byte_string_copy() {
    REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY.p().construct(
        Some(test_one_to_one_byte_string_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"OneToOneByteStringCopy".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_one_to_one_byte_string_copy_non_zero_start() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = StringBuiltinsAssembler::construct(asm_tester.state()));
    m.copy_string_characters(
        m.parameter::<String>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_146_VALUE.p() }),
        ),
        m.parameter::<String>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() }),
        ),
        m.int_ptr_constant(0),
        m.int_ptr_constant(3),
        m.int_ptr_constant(2),
        StringEncoding::ONE_BYTE_ENCODING,
        StringEncoding::ONE_BYTE_ENCODING,
    );
    m.return_(TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(0))));
    let string1 = isolate.factory().internalize_utf8_string(string_view::of(c"abcde"));
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2 = isolate
        .factory()
        .new_string_from_one_byte(array_vector(array.p()).to_vector(), AllocationType::Young)
        .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call_with_arg1_string_string(string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(0),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(3),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    check_eq!(
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string1).get_chars(no_gc).add(1),
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(4),
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[4]"
    );
    let _cmp = cmp_eq_impl_i32(
        100,
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(0),
    );
    rt::check!(_cmp, v8_fatal, c"100 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]");
    let _cmp = cmp_eq_impl_i32(
        101,
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(1),
    );
    rt::check!(_cmp, v8_fatal, c"101 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]");
    let _cmp = cmp_eq_impl_i32(
        102,
        *cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(string2).get_chars(no_gc).add(2),
    );
    rt::check!(_cmp, v8_fatal, c"102 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY_NON_ZERO_START: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_one_to_one_byte_string_copy_non_zero_start() {
    REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY_NON_ZERO_START.p().construct(
        Some(test_one_to_one_byte_string_copy_non_zero_start),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"OneToOneByteStringCopyNonZeroStart".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY_NON_ZERO_START.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_two_to_two_byte_string_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = StringBuiltinsAssembler::construct(asm_tester.state()));
    m.copy_string_characters(
        m.parameter::<String>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
        ),
        m.parameter::<String>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_65_VALUE.p() })),
        m.int_ptr_constant(0),
        m.int_ptr_constant(0),
        m.int_ptr_constant(5),
        StringEncoding::TWO_BYTE_ENCODING,
        StringEncoding::TWO_BYTE_ENCODING,
    );
    m.return_(TNode::from_t_node_smi(m.smi_constant_smi(Smi::from_int(0))));
    let mut array1: [u16; 5] = [2000, 2001, 2002, 2003, 2004];
    let string1 = isolate
        .factory()
        .new_string_from_two_byte(array_vector(array1.p()).to_vector(), AllocationType::Young)
        .to_handle_checked();
    let mut array2: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2 = isolate
        .factory()
        .new_string_from_two_byte(array_vector(array2.p()).to_vector(), AllocationType::Young)
        .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call_with_arg1_string_string(string1, string2);
    let no_gc = DisallowGarbageCollection::new();
    check_eq!(
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string1).get_chars(no_gc).add(0),
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(0),
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    check_eq!(
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string1).get_chars(no_gc).add(1),
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(1),
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    check_eq!(
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string1).get_chars(no_gc).add(2),
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(2),
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    check_eq!(
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string1).get_chars(no_gc).add(3),
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(3),
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    check_eq!(
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string1).get_chars(no_gc).add(4),
        *cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(string2).get_chars(no_gc).add(4),
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[4]"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TWO_TO_TWO_BYTE_STRING_COPY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_two_to_two_byte_string_copy() {
    REGISTER_TEST_TWO_TO_TWO_BYTE_STRING_COPY.p().construct(
        Some(test_two_to_two_byte_string_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TwoToTwoByteStringCopy".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TWO_TO_TWO_BYTE_STRING_COPY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_arguments() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            Ptr::to(&mut JSTrampolineDescriptor::new().base.base.base),
            c"test".p()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let argc = m.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        rt::local!(arguments = CodeStubArguments::construct_int32_t(m, argc));
        m.fast_check(m.tagged_equal(
            TNode::from_t_node_js_any(arguments.at_index_i32(0)),
            TNode::from_t_node_smi(m.smi_constant_i32(12)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_10_VALUE.p() }),
        ));
        m.fast_check(m.tagged_equal(
            TNode::from_t_node_js_any(arguments.at_index_i32(1)),
            TNode::from_t_node_smi(m.smi_constant_i32(13)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() }),
        ));
        m.fast_check(m.tagged_equal(
            TNode::from_t_node_js_any(arguments.at_index_i32(2)),
            TNode::from_t_node_smi(m.smi_constant_i32(14)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() }),
        ));
        arguments.pop_and_return(arguments.get_receiver());
    }
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    let mut result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_2_args_smi(
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
        )
        .to_handle_checked_2(),
    );
    // When calling with undefined object as the receiver, the call_function
    // builtin swaps it to the global proxy object.
    let _cmp = cmp_eq_impl_tagged_object_2(isolate.global_proxy().deref(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_3_args_2(
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_tagged_object_2(isolate.global_proxy().deref(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_7_args(
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(16), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(17), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(18), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(19), isolate),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_tagged_object_2(isolate.global_proxy().deref(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*isolate->global_proxy() == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARGUMENTS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_arguments() {
    REGISTER_TEST_ARGUMENTS.p().construct(
        Some(test_arguments),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"Arguments".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARGUMENTS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_arguments_for_each() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            Ptr::to(&mut JSTrampolineDescriptor::new().base.base.base),
            c"test".p()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let argc = m.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        rt::local!(arguments = CodeStubArguments::construct_int32_t(m, argc));
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            sum = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(m.cast())
        );
        let list = CodeAssemblerVariableList::with_list(initializer_list::of(&[sum.cast()]), m.zone());
        sum.assign(m.smi_constant_i32(0));
        {
            rt::object!(
                function<*const __policy_storage, *mut TNode<JSAny>>,
                t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<TestArgumentsForEachClosure>(
                    TestArgumentsForEachClosure { sum, m }
                )
            );
            arguments.for_each_code_assembler_variable_list(list.p(), t, TNode::new(), TNode::new());
        }
        arguments.pop_and_return(TNode::from_t_node_smi(sum.value()));
    }
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    let mut result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_2_args_smi(
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(12 + 13 + 14), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(12 + 13 + 14) == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_3_args_2(
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(12 + 13 + 14 + 15), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(12 + 13 + 14 + 15) == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_7_args(
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(16), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(17), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(18), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(19), isolate),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19) == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARGUMENTS_FOR_EACH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_arguments_for_each() {
    REGISTER_TEST_ARGUMENTS_FOR_EACH.p().construct(
        Some(test_arguments_for_each),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ArgumentsForEach".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARGUMENTS_FOR_EACH.p());
}

#[cfg(feature = "cctest")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArgumentsForEachClosure {
    pub sum: Ptr<TypedCodeAssemblerVariable<Smi>>,
    pub m: Ptr<CodeStubAssembler>,
}

#[cfg(feature = "cctest")]
impl TestArgumentsForEachClosure {
    #[inline]
    pub unsafe fn call(&self, arg: TNode<Object>) {
        self.sum.assign(self.m.smi_add(
            self.sum.value(),
            Ptr::to(&mut (*self.m).cast_t_node::<Object>(arg, Ptr::new(rt::EMPTY.as_ptr()))).to_t_node::<Smi>(),
        ));
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_debug_active() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    rt::object!(if_active = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
    rt::object!(if_not_active = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
    m.branch_integral_t(TNode::from_t_node(m.is_debug_active()), if_active, if_not_active, BranchHint::None);
    m.bind(if_active);
    m.return_(TNode::from_t_node_true_read_only(m.true_constant()));
    m.bind(if_not_active);
    m.return_(TNode::from_t_node_false_read_only(m.false_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check!(!isolate.debug().is_active(), c"!isolate->debug()->is_active()");
    let mut result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    let debug_is_active = Ptr::new(ExternalReference::debug_is_active_address(isolate).address() as *mut bool);
    // Cheat to enable debug (TODO: do this properly).
    *debug_is_active.m() = true;
    result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).true_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    // Reset debug mode.
    *debug_is_active.m() = false;
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_DEBUG_ACTIVE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_debug_active() {
    REGISTER_TEST_IS_DEBUG_ACTIVE.p().construct(
        Some(test_is_debug_active),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsDebugActive".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_DEBUG_ACTIVE.p());
}

/// Ensure that the SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD constant can be used
/// for detecting whether the machine has >= 4GB of physical memory by checking
/// the max old space size.
///
/// Not on Android as short builtins do not depend on RAM on this platform, see
/// comment in isolate.cc.
pub unsafe fn test_short_builtin_calls_threshold() {
    if !true {
        return;
    }
    let physical_memory_threshold: usize = 4 * GB as usize;
    // If the physical memory is < kPhysicalMemoryThreshold then the old space
    // size must be below the kShortBuiltinCallsOldSpaceThreshold.
    let physical_memory = physical_memory_threshold - MB as usize;
    let mut old = Heap::old_generation_size_from_physical_memory(physical_memory);
    let _cmp = old < SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD;
    rt::check!(_cmp, v8_fatal, c"old < kShortBuiltinCallsOldSpaceSizeThreshold");
    // If the physical memory is >= kPhysicalMemoryThreshold then the old space
    // size must be below the kShortBuiltinCallsOldSpaceThreshold.
    old = Heap::old_generation_size_from_physical_memory(physical_memory_threshold);
    let _cmp = old >= SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD;
    rt::check!(_cmp, v8_fatal, c"old >= kShortBuiltinCallsOldSpaceSizeThreshold");
    old = Heap::old_generation_size_from_physical_memory(physical_memory_threshold + MB as usize);
    let _cmp = old >= SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD;
    rt::check!(_cmp, v8_fatal, c"old >= kShortBuiltinCallsOldSpaceSizeThreshold");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHORT_BUILTIN_CALLS_THRESHOLD: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_short_builtin_calls_threshold() {
    REGISTER_TEST_SHORT_BUILTIN_CALLS_THRESHOLD.p().construct(
        Some(test_short_builtin_calls_threshold),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ShortBuiltinCallsThreshold".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHORT_BUILTIN_CALLS_THRESHOLD.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_call_builtin() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let receiver =
        m.parameter::<Object>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() }));
    let name =
        m.parameter::<Name>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_108_VALUE.p() }));
    let context = m.get_js_context_parameter();
    let value = m.call_builtin_with_2_args::<Object, Object, Name>(
        builtin::GetProperty,
        TNode::from_t_node_context(context),
        receiver,
        name,
    );
    m.return_(value);
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let factory = isolate.factory();
    let name = Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"a")));
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(153).base),
        isolate,
    );
    let object = factory.new_js_object_with_null_proto();
    JSObject::add_property(isolate, DirectHandle::from_handle(object), DirectHandle::from_handle(name), value, NONE);
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_js_object(object, name).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_lhs_object_object(value.deref_object(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*value == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CALL_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_call_builtin() {
    REGISTER_TEST_CALL_BUILTIN.p().construct(
        Some(test_call_builtin),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CallBuiltin".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CALL_BUILTIN.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_tail_call_builtin() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let receiver = m
        .parameter::<Object>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_100_VALUE.p() }));
    let name =
        m.parameter::<Name>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() }));
    let context = m.get_js_context_parameter();
    m.tail_call_builtin_with_2_args::<Object, Name>(
        builtin::GetProperty,
        TNode::from_t_node_context(context),
        receiver,
        name,
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let factory = isolate.factory();
    let name = Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"a")));
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(153).base),
        isolate,
    );
    let object = factory.new_js_object_with_null_proto();
    JSObject::add_property(isolate, DirectHandle::from_handle(object), DirectHandle::from_handle(name), value, NONE);
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_js_object(object, name).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_lhs_object_object(value.deref_object(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*value == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TAIL_CALL_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_tail_call_builtin() {
    REGISTER_TEST_TAIL_CALL_BUILTIN.p().construct(
        Some(test_tail_call_builtin),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TailCallBuiltin".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TAIL_CALL_BUILTIN.p());
}

#[cfg(feature = "cctest")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendJSArrayCodeStubAssembler {
    pub base: CodeStubAssembler,
    pub kind: ElementsKind,
}

#[cfg(feature = "cctest")]
rt::derives!(AppendJSArrayCodeStubAssembler, base: CodeStubAssembler);

#[cfg(feature = "cctest")]
impl AppendJSArrayCodeStubAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, kind: ElementsKind) {
        CodeStubAssembler::construct(self, state);
        self.m().kind = kind;
    }

    #[inline]
    pub unsafe fn test_append_js_array_impl(
        &self,
        isolate: Ptr<Isolate>,
        csa_tester: Ptr<CodeAssemblerTester>,
        o1: Handle<Object>,
        o2: Handle<Object>,
        o3: Handle<Object>,
        o4: Handle<Object>,
        initial_size: i32,
        result_size: i32,
    ) {
        let array = isolate.factory().new_js_array_elements_kind(
            self.kind,
            2,
            initial_size as u32,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            AllocationType::Young,
        );
        Object::set_element(
            isolate,
            DirectHandle::from_handle_js_array(array),
            0,
            DirectHandle::from_direct_handle_smi(DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                Smi::from_int(1),
                isolate,
            )),
            ShouldThrow::DontThrow,
        )
        .check();
        Object::set_element(
            isolate,
            DirectHandle::from_handle_js_array(array),
            1,
            DirectHandle::from_direct_handle_smi(DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                Smi::from_int(2),
                isolate,
            )),
            ShouldThrow::DontThrow,
        )
        .check();
        rt::local!(
            args = CodeStubArguments::construct(
                self.p().cast(),
                self.int_ptr_constant((Self::NUM_PARAMS + kJSArgcReceiverSlots) as isize)
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            arg_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        arg_index.assign(self.int_ptr_constant(0));
        let length = self.build_append_js_array_code_stub_arguments(
            self.kind,
            self.heap_constant_no_hole::<JSArray, Handle_2<JSArray>>(array),
            args,
            arg_index,
            bailout,
        );
        self.return_(TNode::from_t_node_smi(length));
        self.bind(bailout);
        self.return_(TNode::from_t_node_smi(
            self.smi_tag(self.int_ptr_add(arg_index.value(), self.int_ptr_constant(2))),
        ));
        rt::object!(
            ft = FunctionTester::construct_with_code(
                DirectHandle::from_handle(csa_tester.generate_code()),
                Self::NUM_PARAMS
            )
        );
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            ft.call_with_arg1_with_3_args(o1, o2, o3, o4).to_handle_checked_2(),
        );
        check_eq!(self.kind, array.get_elements_kind(), c"kind_ == array->GetElementsKind()");
        check_eq!(
            result_size,
            cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(),
            c"result_size == i::Cast<Smi>(*result).value()"
        );
        check_eq!(result_size, Smi::to_int(array.length().base), c"result_size == Smi::ToInt(array->length())");
        let mut obj = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::from_handle_js_array(array), 2).to_handle_checked_2(),
        );
        let undefined_value = <DirectHandle<HeapObject>>::with_object_heap_object(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base,
            isolate,
        );
        let _cmp = cmp_eq_impl_lhs_object_object(
            if result_size < 3 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o1.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 3 ? *undefined_value : *o1 == *obj");
        obj = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::from_handle_js_array(array), 3).to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_lhs_object_object(
            if result_size < 4 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o2.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 4 ? *undefined_value : *o2 == *obj");
        obj = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::from_handle_js_array(array), 4).to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_lhs_object_object(
            if result_size < 5 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o3.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 5 ? *undefined_value : *o3 == *obj");
        obj = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::from_handle_js_array(array), 5).to_handle_checked_2(),
        );
        let _cmp = cmp_eq_impl_lhs_object_object(
            if result_size < 6 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o4.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 6 ? *undefined_value : *o4 == *obj");
    }

    #[inline]
    pub unsafe fn test_append_js_array(
        isolate: Ptr<Isolate>,
        kind: ElementsKind,
        o1: TaggedObject,
        o2: TaggedObject,
        o3: TaggedObject,
        o4: TaggedObject,
        initial_size: i32,
        result_size: i32,
    ) {
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::NUM_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = Self::construct(asm_tester.state(), kind));
        m.test_append_js_array_impl(
            isolate,
            asm_tester,
            Handle::<Object>::with_object_object(o1, isolate),
            Handle::<Object>::with_object_object(o2, isolate),
            Handle::<Object>::with_object_object(o3, isolate),
            Handle::<Object>::with_object_object(o4, isolate),
            initial_size,
            result_size,
        );
    }

    pub const NUM_PARAMS: i32 = 4;
}

#[cfg(feature = "cctest")]
impl rt::Destroy for AppendJSArrayCodeStubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AppendJSArrayCodeStubAssembler) { AppendJSArrayCodeStubAssembler::destroy(&*this) }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_element() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(Smi::from_int(5).base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        6,
        6,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_element() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT.p().construct(
        Some(test_build_append_js_array_fast_element),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastElement".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_element_grow() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(Smi::from_int(5).base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        2,
        6,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT_GROW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_element_grow() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT_GROW.p().construct(
        Some(test_build_append_js_array_fast_element_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastElementGrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT_GROW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_smi_element() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_SMI_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(Smi::from_int(5).base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        6,
        6,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_smi_element() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT.p().construct(
        Some(test_build_append_js_array_fast_smi_element),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastSmiElement".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_smi_element_grow() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_SMI_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(Smi::from_int(5).base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        2,
        6,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_GROW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_smi_element_grow() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_GROW.p().construct(
        Some(test_build_append_js_array_fast_smi_element_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastSmiElementGrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_GROW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_smi_element_object() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_SMI_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        6,
        4,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_smi_element_object() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT.p().construct(
        Some(test_build_append_js_array_fast_smi_element_object),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastSmiElementObject".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_smi_element_object_grow() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_SMI_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        2,
        4,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT_GROW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_smi_element_object_grow() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT_GROW.p().construct(
        Some(test_build_append_js_array_fast_smi_element_object_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastSmiElementObjectGrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT_GROW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_double_elements() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_DOUBLE_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(Smi::from_int(5).base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        6,
        6,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_double_elements() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS.p().construct(
        Some(test_build_append_js_array_fast_double_elements),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastDoubleElements".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_double_elements_grow() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_DOUBLE_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(Smi::from_int(5).base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        2,
        6,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_GROW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_double_elements_grow() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_GROW.p().construct(
        Some(test_build_append_js_array_fast_double_elements_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastDoubleElementsGrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_GROW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_build_append_js_array_fast_double_elements_object() {
    let isolate = CcTest::init_isolate_once();
    AppendJSArrayCodeStubAssembler::test_append_js_array(
        isolate,
        ElementsKind::PACKED_DOUBLE_ELEMENTS,
        TaggedObject::from_tagged_impl(Smi::from_int(3).base),
        TaggedObject::from_tagged_impl(Smi::from_int(4).base),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        TaggedObject::from_tagged_impl(Smi::from_int(6).base),
        6,
        4,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_build_append_js_array_fast_double_elements_object() {
    REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_OBJECT.p().construct(
        Some(test_build_append_js_array_fast_double_elements_object),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BuildAppendJSArrayFastDoubleElementsObject".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_OBJECT.p());
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn custom_promise_hook_plain(p0: i32, p1: usize, p2: usize) {
    custom_promise_hook(PromiseHookType::from_raw(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn custom_promise_hook(type_: PromiseHookType, promise: Local<Promise>, parent_promise: Local<Value>) {}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_promise_hook_enabled() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_boolean(
        m.select_boolean_constant(m.is_isolate_promise_hook_enabled_or_has_async_event_delegate()),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    isolate.set_promise_hook(Some(custom_promise_hook_plain));
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).true_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    isolate.set_promise_hook(None);
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_PROMISE_HOOK_ENABLED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_promise_hook_enabled() {
    REGISTER_TEST_IS_PROMISE_HOOK_ENABLED.p().construct(
        Some(test_is_promise_hook_enabled),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsPromiseHookEnabled".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_PROMISE_HOOK_ENABLED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_new_js_promise() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let promise = m.base_torque_generated_exported_macros_assembler.NewJSPromise_2(context);
    m.return_(TNode::from_t_node_js_promise(promise));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    check!(is_js_promise(result.deref_object()), c"IsJSPromise(*result)");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NEW_JS_PROMISE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_new_js_promise() {
    REGISTER_TEST_NEW_JS_PROMISE.p().construct(
        Some(test_new_js_promise),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NewJSPromise".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_JS_PROMISE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_new_js_promise2() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let promise = m.base_torque_generated_exported_macros_assembler.NewJSPromise_3(
        context,
        PromiseState::Rejected,
        TNode::from_t_node_smi(m.smi_constant_i32(1)),
    );
    m.return_(TNode::from_t_node_js_promise(promise));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    check!(is_js_promise(result.deref_object()), c"IsJSPromise(*result)");
    let js_promise = cast::<JSPromise, Object, _, DirectHandle<JSPromise>>(result);
    let _cmp = matches!(js_promise.status(), PromiseState::Rejected);
    rt::check!(_cmp, v8_fatal, c"v8::Promise::kRejected == js_promise->status()");
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(1), js_promise.result());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(1) == js_promise->result()");
    check!(!js_promise.has_handler(), c"!js_promise->has_handler()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NEW_JS_PROMISE2: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_new_js_promise2() {
    REGISTER_TEST_NEW_JS_PROMISE2.p().construct(
        Some(test_new_js_promise2),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NewJSPromise2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_JS_PROMISE2.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_symbol() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let symbol = m.parameter::<HeapObject>(
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_45_VALUE.p() }),
    );
    m.return_(TNode::from_t_node_boolean(
        m.select_boolean_constant(m.base_torque_generated_exported_macros_assembler.IsSymbol(symbol)),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_symbol(isolate.factory().new_symbol(AllocationType::Old)).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).true_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_internalized_string(isolate.factory().empty_string()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_SYMBOL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_symbol() {
    REGISTER_TEST_IS_SYMBOL.p().construct(
        Some(test_is_symbol),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsSymbol".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_SYMBOL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_private_symbol() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let symbol = m.parameter::<HeapObject>(
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
    );
    m.return_(TNode::from_t_node_boolean(
        m.select_boolean_constant(m.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(symbol)),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_symbol(isolate.factory().new_symbol(AllocationType::Old)).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_internalized_string(isolate.factory().empty_string()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_symbol(isolate.factory().new_private_symbol(AllocationType::Old)).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).true_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_PRIVATE_SYMBOL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_private_symbol() {
    REGISTER_TEST_IS_PRIVATE_SYMBOL.p().construct(
        Some(test_is_private_symbol),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsPrivateSymbol".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_PRIVATE_SYMBOL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_promise_has_handler() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let promise = m
        .base_torque_generated_exported_macros_assembler
        .NewJSPromise(context, TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    m.return_(TNode::from_t_node_boolean(
        m.select_boolean_constant(m.base_torque_generated_exported_macros_assembler.PromiseHasHandler(promise)),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_read_only_object(ReadOnlyRoots::from_isolate(isolate).false_value(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_PROMISE_HAS_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_promise_has_handler() {
    REGISTER_TEST_PROMISE_HAS_HANDLER.p().construct(
        Some(test_promise_has_handler),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"PromiseHasHandler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROMISE_HAS_HANDLER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_create_promise_resolving_functions_context() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let native_context = m.load_native_context(context);
    let promise = m
        .base_torque_generated_exported_macros_assembler
        .NewJSPromise(context, TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    let promise_context = m.base_torque_generated_exported_macros_assembler.CreatePromiseResolvingFunctionsContext(
        context,
        promise,
        m.boolean_constant(false),
        native_context,
    );
    m.return_(TNode::from_t_node_context(promise_context));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
    check!(is_context(result.deref_object()), c"IsContext(*result)");
    let context_js = cast::<Context, Object, _, DirectHandle<Context>>(result);
    let _cmp = cmp_eq_impl_object_2(isolate.root(RootIndex::EmptyScopeInfo), context_js.scope_info());
    rt::check!(_cmp, v8_fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = cmp_eq_impl_tagged_tagged_2(isolate.native_context().deref(), context_js.native_context());
    rt::check!(_cmp, v8_fatal, c"*isolate->native_context() == context_js->native_context()");
    check!(
        is_js_promise(context_js.get_no_cell(PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32)),
        c"IsJSPromise( context_js->GetNoCell(PromiseBuiltins::kPromiseIfNotResolvedSlot))"
    );
    let _cmp = cmp_eq_impl_read_only_object(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        context_js.get_no_cell(PromiseBuiltins::DEBUG_EVENT_SLOT as i32),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"ReadOnlyRoots(isolate).false_value() == context_js->GetNoCell(PromiseBuiltins::kDebugEventSlot)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_create_promise_resolving_functions_context() {
    REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS_CONTEXT.p().construct(
        Some(test_create_promise_resolving_functions_context),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CreatePromiseResolvingFunctionsContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS_CONTEXT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_create_promise_resolving_functions() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let native_context = m.load_native_context(context);
    let promise = m
        .base_torque_generated_exported_macros_assembler
        .NewJSPromise(context, TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    let funcs = m.base_torque_generated_exported_macros_assembler.CreatePromiseResolvingFunctions(
        context,
        promise,
        m.boolean_constant(false),
        native_context,
    );
    let resolve = funcs.resolve;
    let reject = funcs.reject;
    let size = m.int_ptr_constant(2);
    let arr = Ptr::to(&mut (*m).cast_t_node::<FixedArrayBase>(
        m.allocate_fixed_array_int_ptr_t(
            ElementsKind::PACKED_ELEMENTS,
            size,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional_3::from_nullopt_t(NULLOPT),
        ),
        Ptr::new(rt::EMPTY.as_ptr()),
    ))
    .to_t_node::<FixedArray>();
    m.store_fixed_array_element_object(
        arr,
        0,
        TNode::from_t_node_js_function(resolve),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
        CheckBounds::Always,
    );
    m.store_fixed_array_element_object(
        arr,
        1,
        TNode::from_t_node_js_function(reject),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
        CheckBounds::Always,
    );
    m.return_(TNode::from_t_node_fixed_array(arr));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result_obj = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    check!(is_fixed_array(result_obj.deref_object()), c"IsFixedArray(*result_obj)");
    let result_arr = cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(result_obj);
    check!(is_js_function(result_arr.get(0)), c"IsJSFunction(result_arr->get(0))");
    check!(is_js_function(result_arr.get(1)), c"IsJSFunction(result_arr->get(1))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_create_promise_resolving_functions() {
    REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS.p().construct(
        Some(test_create_promise_resolving_functions),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CreatePromiseResolvingFunctions".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_new_elements_capacity() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.smi_tag(m.calculate_new_elements_capacity(m.smi_untag(m.parameter_2::<Smi>(
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_42_VALUE.p() }),
    ))))));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    let mut result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1025), isolate);
    result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NEW_ELEMENTS_CAPACITY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_new_elements_capacity() {
    REGISTER_TEST_NEW_ELEMENTS_CAPACITY.p().construct(
        Some(test_new_elements_capacity),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NewElementsCapacity".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_ELEMENTS_CAPACITY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_new_elements_capacity_smi() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.calculate_new_elements_capacity(m.unchecked_parameter::<Smi>(1))));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut test_value = Handle::<Smi>::with_object_smi(Smi::from_int(0), isolate);
    let mut result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1025), isolate);
    result_obj = ft.call_checked_smi::<Smi, Handle<Smi>>(test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NEW_ELEMENTS_CAPACITY_SMI: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_new_elements_capacity_smi() {
    REGISTER_TEST_NEW_ELEMENTS_CAPACITY_SMI.p().construct(
        Some(test_new_elements_capacity_smi),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NewElementsCapacitySmi".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_ELEMENTS_CAPACITY_SMI.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_allocate_root_function_with_context() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let native_context = m.load_native_context(context);
    let promise = m
        .base_torque_generated_exported_macros_assembler
        .NewJSPromise(context, TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    let promise_context = m.base_torque_generated_exported_macros_assembler.CreatePromiseResolvingFunctionsContext(
        context,
        promise,
        m.boolean_constant(false),
        native_context,
    );
    let resolve = m.allocate_root_function_with_context_root_index(
        RootIndex::PromiseCapabilityDefaultResolveSharedFun,
        promise_context,
        optional_3::from_value_2(native_context),
    );
    m.return_(TNode::from_t_node_js_function(resolve));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result_obj = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    check!(is_js_function(result_obj.deref_object()), c"IsJSFunction(*result_obj)");
    let fun = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(result_obj);
    let _cmp =
        cmp_eq_impl_read_only_tagged(ReadOnlyRoots::from_isolate(isolate).empty_property_array(), fun.property_array());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).empty_property_array() == fun->property_array()");
    let _cmp = cmp_eq_impl_read_only_tagged(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array(), fun.elements());
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).empty_fixed_array() == fun->elements()");
    let _cmp = cmp_eq_impl_tagged_tagged_2(isolate.factory().many_closures_cell().deref(), fun.raw_feedback_cell());
    rt::check!(_cmp, v8_fatal, c"*isolate->factory()->many_closures_cell() == fun->raw_feedback_cell()");
    check!(!fun.has_prototype_slot(), c"!fun->has_prototype_slot()");
    check_eq_5!(
        isolate.factory().promise_capability_default_resolve_shared_fun().deref(),
        fun.shared(),
        c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == fun->shared()"
    );
    let _cmp = cmp_eq_impl_tagged_tagged_2(
        isolate.factory().promise_capability_default_resolve_shared_fun().get_code(isolate),
        fun.code(IsolateForSandbox::from_isolate(isolate)),
    );
    rt::check!(_cmp, v8_fatal, c"isolate->factory() ->promise_capability_default_resolve_shared_fun() ->GetCode(isolate) == fun->code(isolate)");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ALLOCATE_ROOT_FUNCTION_WITH_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_allocate_root_function_with_context() {
    REGISTER_TEST_ALLOCATE_ROOT_FUNCTION_WITH_CONTEXT.p().construct(
        Some(test_allocate_root_function_with_context),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"AllocateRootFunctionWithContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ROOT_FUNCTION_WITH_CONTEXT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_create_promise_get_capabilities_executor_context() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let native_context = m.load_native_context(context);
    let capability = m.base_torque_generated_exported_macros_assembler.CreatePromiseCapability(
        TNode::from_t_node_undefined_read_only(m.undefined_constant()),
        TNode::from_t_node_undefined_read_only(m.undefined_constant()),
        TNode::from_t_node_undefined_read_only(m.undefined_constant()),
    );
    let executor_context = m
        .base_torque_generated_exported_macros_assembler
        .CreatePromiseCapabilitiesExecutorContext(native_context, capability);
    m.return_(TNode::from_t_node_context(executor_context));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result_obj = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_undefined(isolate.factory().undefined_value()).to_handle_checked_2(),
    );
    check!(is_context(result_obj.deref_object()), c"IsContext(*result_obj)");
    let context_js = cast::<Context, Object, _, DirectHandle<Context>>(result_obj);
    let _cmp = cmp_eq_impl_9(PromiseBuiltins::CAPABILITIES_CONTEXT_LENGTH, context_js.length());
    rt::check!(_cmp, v8_fatal, c"PromiseBuiltins::kCapabilitiesContextLength == context_js->length()");
    let _cmp = cmp_eq_impl_object_2(isolate.root(RootIndex::EmptyScopeInfo), context_js.scope_info());
    rt::check!(_cmp, v8_fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = cmp_eq_impl_tagged_tagged_2(isolate.native_context().deref(), context_js.native_context());
    rt::check!(_cmp, v8_fatal, c"*isolate->native_context() == context_js->native_context()");
    check!(
        is_promise_capability(context_js.get_no_cell(PromiseBuiltins::CAPABILITY_SLOT as i32)),
        c"IsPromiseCapability( context_js->GetNoCell(PromiseBuiltins::kCapabilitySlot))"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CREATE_PROMISE_GET_CAPABILITIES_EXECUTOR_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_create_promise_get_capabilities_executor_context() {
    REGISTER_TEST_CREATE_PROMISE_GET_CAPABILITIES_EXECUTOR_CONTEXT.p().construct(
        Some(test_create_promise_get_capabilities_executor_context),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CreatePromiseGetCapabilitiesExecutorContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CREATE_PROMISE_GET_CAPABILITIES_EXECUTOR_CONTEXT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_new_promise_capability() {
    let isolate = CcTest::init_isolate_once();
    {
        // Builtin Promise
        let num_params: i32 = 0;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".p()
            )
        );
        rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
        let context = m.get_js_context_parameter();
        let native_context = m.load_native_context(context);
        let promise_constructor = m.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::PROMISE_FUNCTION_INDEX as i32,
        );
        let debug_event = TNode::from_t_node_read_only(m.true_constant());
        let capability = m.call_builtin_with_2_args::<Object, Object, True>(
            builtin::NewPromiseCapability,
            TNode::from_t_node_context(context),
            promise_constructor,
            debug_event,
        );
        m.return_(capability);
        rt::object!(
            ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
        );
        let result_obj = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
        check!(is_promise_capability(result_obj.deref_object()), c"IsPromiseCapability(*result_obj)");
        let result = cast::<PromiseCapability, Object, _, DirectHandle<PromiseCapability>>(result_obj);
        check!(is_js_promise_heap_object(result.promise().base), c"IsJSPromise(result->promise())");
        check!(is_js_function(result.resolve().base), c"IsJSFunction(result->resolve())");
        check!(is_js_function(result.reject().base), c"IsJSFunction(result->reject())");
        check_eq_5!(isolate.factory().promise_capability_default_reject_shared_fun().deref(), cast::<JSFunction, JSAny, _, Tagged<JSFunction>>(result.reject()).shared(), c"*isolate->factory()->promise_capability_default_reject_shared_fun() == Cast<JSFunction>(result->reject())->shared()");
        check_eq_5!(isolate.factory().promise_capability_default_resolve_shared_fun().deref(), cast::<JSFunction, JSAny, _, Tagged<JSFunction>>(result.resolve()).shared(), c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == Cast<JSFunction>(result->resolve())->shared()");
        let mut callbacks: [Handle_2<JSFunction>; 2] = [
            handle::<_, Handle_2<JSFunction>>(
                cast::<JSFunction, JSAny, _, Tagged<JSFunction>>(result.resolve()),
                isolate,
            ),
            handle::<_, Handle_2<JSFunction>>(
                cast::<JSFunction, JSAny, _, Tagged<JSFunction>>(result.reject()),
                isolate,
            ),
        ];
        for callback in rt::each_in(callbacks.p()) {
            let callback_context = <DirectHandle<Context>>::with_object(
                cast::<Context, Context, _, Tagged<Context>>(callback.context()),
                isolate,
            );
            let _cmp = cmp_eq_impl_object_2(isolate.root(RootIndex::EmptyScopeInfo), callback_context.scope_info());
            rt::check!(_cmp, v8_fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == callback_context->scope_info()");
            let _cmp = cmp_eq_impl_tagged_tagged_2(isolate.native_context().deref(), callback_context.native_context());
            rt::check!(_cmp, v8_fatal, c"*isolate->native_context() == callback_context->native_context()");
            let _cmp = cmp_eq_impl_9(PromiseBuiltins::PROMISE_CONTEXT_LENGTH, callback_context.length());
            rt::check!(_cmp, v8_fatal, c"PromiseBuiltins::kPromiseContextLength == callback_context->length()");
            let _cmp = cmp_eq_impl_js_receiver(
                callback_context.get_no_cell(PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32),
                result.promise(),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"callback_context->GetNoCell( PromiseBuiltins::kPromiseIfNotResolvedSlot) == result->promise()"
            );
        }
    }
    // Custom Promise
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let constructor = m
        .parameter::<Object>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_136_VALUE.p() }));
    let debug_event = TNode::from_t_node_read_only(m.true_constant());
    let capability = m.call_builtin_with_2_args::<Object, Object, True>(
        builtin::NewPromiseCapability,
        TNode::from_t_node_context(context),
        constructor,
        debug_event,
    );
    m.return_(capability);
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let constructor_fn = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(Utils::open_handle_data(compile_run_str(c"(function FakePromise(executor) {  var self = this;  function resolve(value) { self.resolvedValue = value; }  function reject(reason) { self.rejectedReason = reason; }  executor(resolve, reject);})".p()).deref().cast()));
    let result_obj = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_js_function(constructor_fn).to_handle_checked_2(),
    );
    check!(is_promise_capability(result_obj.deref_object()), c"IsPromiseCapability(*result_obj)");
    let result = cast::<PromiseCapability, Object, _, DirectHandle<PromiseCapability>>(result_obj);
    check!(is_js_object_heap_object(result.promise().base), c"IsJSObject(result->promise())");
    let promise = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, Union<JSReceiver, Undefined>, _, Tagged<JSObject>>(result.promise()),
        isolate,
    );
    let _cmp = cmp_eq_impl_map(constructor_fn.prototype_or_initial_map(ACQUIRE_LOAD), promise.map());
    rt::check!(_cmp, v8_fatal, c"constructor_fn->prototype_or_initial_map(kAcquireLoad) == promise->map()");
    check!(is_js_function(result.resolve().base), c"IsJSFunction(result->resolve())");
    check!(is_js_function(result.reject().base), c"IsJSFunction(result->reject())");
    let resolved_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(c"resolvedStr".p(), AllocationType::Young),
    );
    let rejected_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(c"rejectedStr".p(), AllocationType::Young),
    );
    let mut argv1: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_direct_handle(resolved_str)];
    let mut ret_ = DirectHandle::<Object, Handle<Object>>::from_handle(
        Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_any(direct_handle_tagged(result.resolve(), isolate)),
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
            vector_of_2(argv1.p()).to_vector(),
        )
        .to_handle_checked_2(),
    );
    let prop1 = DirectHandle::<Object, Handle<Object>>::from_handle(
        JSReceiver::get_property_str(
            isolate,
            DirectHandle::from_direct_handle_js_object(promise),
            c"resolvedValue".p(),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_tagged_object_2(resolved_str.deref(), prop1.deref_object());
    rt::check!(_cmp, v8_fatal, c"*resolved_str == *prop1");
    let mut argv2: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_direct_handle(rejected_str)];
    ret_ = DirectHandle::<Object, Handle<Object>>::from_handle(
        Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_any(direct_handle_tagged(result.reject(), isolate)),
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
            vector_of_2(argv2.p()).to_vector(),
        )
        .to_handle_checked_2(),
    );
    let prop2 = DirectHandle::<Object, Handle<Object>>::from_handle(
        JSReceiver::get_property_str(
            isolate,
            DirectHandle::from_direct_handle_js_object(promise),
            c"rejectedReason".p(),
        )
        .to_handle_checked_2(),
    );
    let _cmp = cmp_eq_impl_tagged_object_2(rejected_str.deref(), prop2.deref_object());
    rt::check!(_cmp, v8_fatal, c"*rejected_str == *prop2");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NEW_PROMISE_CAPABILITY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_new_promise_capability() {
    REGISTER_TEST_NEW_PROMISE_CAPABILITY.p().construct(
        Some(test_new_promise_capability),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NewPromiseCapability".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_PROMISE_CAPABILITY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_direct_memory_test8_bit_word32_immediate() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let mut buffer: [i8; 8] = [1, 2, 4, 8, 17, 33, 65, 127];
    let element_count: i32 = 8;
    rt::object!(bad = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
    let buffer_node = m.pointer_constant(buffer.p().cast());
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = m.load_buffer_data::<Uint8T>(buffer_node, i as i32);
            let masked = TNode::<Word32T>::from_t_node_int32_t(m.word32_and(
                TNode::from_t_node_uint8_t(loaded),
                m.int32_constant(*buffer.p().cast::<i8>().add(j) as i32),
            ));
            if (*buffer.p().cast::<i8>().add(j) & *buffer.p().cast::<i8>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(1)));
    m.bind(bad);
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(0)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(1, ft.call_checked_2().deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32_IMMEDIATE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_direct_memory_test8_bit_word32_immediate() {
    REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32_IMMEDIATE.p().construct(
        Some(test_direct_memory_test8_bit_word32_immediate),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"DirectMemoryTest8BitWord32Immediate".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32_IMMEDIATE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_direct_memory_test16_bit_word32_immediate() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let mut buffer: [i16; 8] = [156, 2234, 4544, 8444, 1723, 3888, 658, 1278];
    let element_count: i32 = 8;
    rt::object!(bad = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
    let buffer_node = m.pointer_constant(buffer.p().cast());
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = m.load_buffer_data::<Uint16T>(buffer_node, (i * size_of::<i16>()) as i32);
            let masked = TNode::<Word32T>::from_t_node_int32_t(m.word32_and(
                TNode::from_t_node_uint16_t(loaded),
                m.int32_constant(*buffer.p().cast::<i16>().add(j) as i32),
            ));
            if (*buffer.p().cast::<i16>().add(j) & *buffer.p().cast::<i16>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(1)));
    m.bind(bad);
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(0)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(1, ft.call_checked_2().deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32_IMMEDIATE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_direct_memory_test16_bit_word32_immediate() {
    REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32_IMMEDIATE.p().construct(
        Some(test_direct_memory_test16_bit_word32_immediate),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"DirectMemoryTest16BitWord32Immediate".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32_IMMEDIATE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_direct_memory_test8_bit_word32() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let mut buffer: [i8; 10] = [1, 2, 4, 8, 17, 33, 65, 127, 67, 38];
    let element_count: i32 = 10;
    rt::object!(bad = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
    rt::local!(constants, [TNode<Uint32T>; 10]);
    rt::construct_array(constants.cast::<TNode<Uint32T>>(), rt::len(constants), |e_1| {
        *e_1.m() = TNode::<Uint32T>::new()
    });
    let buffer_node = m.pointer_constant(buffer.p().cast());
    for i in 0..element_count as usize {
        *constants.cast::<TNode<Uint32T>>().add(i).m() =
            TNode::from_t_node_uint8_t(m.load_buffer_data::<Uint8T>(buffer_node, i as i32));
    }
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = m.load_buffer_data::<Uint8T>(buffer_node, i as i32);
            let mut masked = TNode::<Word32T>::from_t_node_uint32_t(
                m.word32_and_uint32_t(TNode::from_t_node_uint8_t(loaded), *constants.cast::<TNode<Uint32T>>().add(j)),
            );
            if (*buffer.p().cast::<i8>().add(j) & *buffer.p().cast::<i8>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
            masked = TNode::<Word32T>::from_t_node_uint32_t(m.word32_and_uint32_t(
                *constants.cast::<TNode<Uint32T>>().add(i),
                *constants.cast::<TNode<Uint32T>>().add(j),
            ));
            if (*buffer.p().cast::<i8>().add(j) & *buffer.p().cast::<i8>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(1)));
    m.bind(bad);
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(0)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(1, ft.call_checked_2().deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_direct_memory_test8_bit_word32() {
    REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32.p().construct(
        Some(test_direct_memory_test8_bit_word32),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"DirectMemoryTest8BitWord32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_direct_memory_test16_bit_word32() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let mut buffer: [i16; 10] = [1, 2, 4, 8, 12345, 33, 65, 255, 67, 3823];
    let element_count: i32 = 10;
    rt::object!(bad = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
    rt::local!(constants, [TNode<Uint32T>; 10]);
    rt::construct_array(constants.cast::<TNode<Uint32T>>(), rt::len(constants), |e_1| {
        *e_1.m() = TNode::<Uint32T>::new()
    });
    let buffer_node1 = m.pointer_constant(buffer.p().cast());
    for i in 0..element_count as usize {
        *constants.cast::<TNode<Uint32T>>().add(i).m() =
            TNode::from_t_node_uint16_t(m.load_buffer_data::<Uint16T>(buffer_node1, (i * size_of::<i16>()) as i32));
    }
    let buffer_node2 = m.pointer_constant(buffer.p().cast());
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let mut loaded = m.load_buffer_data::<Uint16T>(buffer_node1, (i * size_of::<i16>()) as i32);
            let mut masked = TNode::<Word32T>::from_t_node_uint32_t(
                m.word32_and_uint32_t(TNode::from_t_node_uint16_t(loaded), *constants.cast::<TNode<Uint32T>>().add(j)),
            );
            if (*buffer.p().cast::<i16>().add(j) & *buffer.p().cast::<i16>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
            // Force a memory access relative to a high-number register.
            loaded = m.load_buffer_data::<Uint16T>(buffer_node2, (i * size_of::<i16>()) as i32);
            masked = TNode::<Word32T>::from_t_node_uint32_t(
                m.word32_and_uint32_t(TNode::from_t_node_uint16_t(loaded), *constants.cast::<TNode<Uint32T>>().add(j)),
            );
            if (*buffer.p().cast::<i16>().add(j) & *buffer.p().cast::<i16>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
            masked = TNode::<Word32T>::from_t_node_uint32_t(m.word32_and_uint32_t(
                *constants.cast::<TNode<Uint32T>>().add(i),
                *constants.cast::<TNode<Uint32T>>().add(j),
            ));
            if (*buffer.p().cast::<i16>().add(j) & *buffer.p().cast::<i16>().add(i)) != 0 {
                m.goto_if(
                    TNode::from_t_node(
                        m.word32_equal_word32_t(masked, TNode::from_t_node_int32_t(m.int32_constant(0))),
                    ),
                    bad,
                    GotoHint::None,
                );
            } else {
                m.goto_if(
                    TNode::from_t_node(m.word32_not_equal(masked, TNode::from_t_node_int32_t(m.int32_constant(0)))),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(1)));
    m.bind(bad);
    m.return_(TNode::from_t_node_smi(m.smi_constant_i32(0)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(1, ft.call_checked_2().deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_direct_memory_test16_bit_word32() {
    REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32.p().construct(
        Some(test_direct_memory_test16_bit_word32),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"DirectMemoryTest16BitWord32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_load_js_array_elements_map() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let context = m.get_js_context_parameter();
        let native_context = m.load_native_context(context);
        let mut kind = m.smi_to_int32(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_130_VALUE.p() }),
        ));
        m.return_(TNode::from_t_node_map(m.load_js_array_elements_map(kind, native_context)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut kind: i32 = 0;
    while kind <= ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 {
        let csa_result = ft.call_checked_smi::<Map, Handle_2<Map>>(handle(Smi::from_int(kind), isolate));
        let elements_kind = ElementsKind::from_raw(kind as u8);
        let result =
            <DirectHandle<Map>>::with_object(isolate.native_context().get_initial_js_array_map(elements_kind), isolate);
        check_eq_5!(csa_result.deref(), result.deref(), c"*csa_result == *result");
        kind += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_LOAD_JS_ARRAY_ELEMENTS_MAP: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_load_js_array_elements_map() {
    REGISTER_TEST_LOAD_JS_ARRAY_ELEMENTS_MAP.p().construct(
        Some(test_load_js_array_elements_map),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"LoadJSArrayElementsMap".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOAD_JS_ARRAY_ELEMENTS_MAP.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_white_space_or_line_terminator() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        // Returns true if whitespace, false otherwise.
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        rt::object!(if_true = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        m.branch_integral_t(
            TNode::from_t_node(m.base_torque_generated_exported_macros_assembler.IsWhiteSpaceOrLineTerminator(
                m.unchecked_cast_t_node::<Uint16T, Int32T>(m.smi_to_int32(m.parameter_2::<Smi>(
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_157_VALUE.p() }),
                ))),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        m.bind(if_true);
        m.return_(TNode::from_t_node_true_read_only(m.true_constant()));
        m.bind(if_false);
        m.return_(TNode::from_t_node_false_read_only(m.false_constant()));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut true_value = ft.true_value();
    let mut false_value = ft.false_value();
    for c in 0..0xFFFFu16 {
        let expected_value =
            DirectHandle::<Object, Handle<Object>>::from_handle(*if is_white_space_or_line_terminator(c as u32) {
                true_value.p()
            } else {
                false_value.p()
            });
        ft.check_call_with_object(expected_value, Handle::from_handle_smi(handle(Smi::from_int(c as i32), isolate)));
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_WHITE_SPACE_OR_LINE_TERMINATOR: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_white_space_or_line_terminator() {
    REGISTER_TEST_IS_WHITE_SPACE_OR_LINE_TERMINATOR.p().construct(
        Some(test_is_white_space_or_line_terminator),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsWhiteSpaceOrLineTerminator".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_WHITE_SPACE_OR_LINE_TERMINATOR.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_branch_if_number_relational_comparison() {
    let isolate = CcTest::init_isolate_once();
    let f = isolate.factory();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        rt::object!(return_true = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(return_false = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        m.branch_if_number_relational_comparison(
            Operation::GreaterThanOrEqual,
            m.parameter::<Number>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_96_VALUE.p() }),
            ),
            m.parameter::<Number>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() }),
            ),
            return_true,
            return_false,
        );
        m.bind(return_true);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(return_false);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_true(
        Handle::from_handle_number(f.new_number_young(0.0)),
        Handle::from_handle_number(f.new_number_young(0.0)),
    );
    ft.check_true(
        Handle::from_handle_number(f.new_number_young(1.0)),
        Handle::from_handle_number(f.new_number_young(0.0)),
    );
    ft.check_true(
        Handle::from_handle_number(f.new_number_young(1.0)),
        Handle::from_handle_number(f.new_number_young(1.0)),
    );
    ft.check_false(
        Handle::from_handle_number(f.new_number_young(0.0)),
        Handle::from_handle_number(f.new_number_young(1.0)),
    );
    ft.check_false(
        Handle::from_handle_number(f.new_number_young(-1.0)),
        Handle::from_handle_number(f.new_number_young(0.0)),
    );
    ft.check_true(
        Handle::from_handle_number(f.new_number_young(-1.0)),
        Handle::from_handle_number(f.new_number_young(-1.0)),
    );
    ft.check_true(
        Handle::from_handle_number(f.new_number_young(-1.0)),
        Handle::from_handle_number(f.new_number_young(-1.5)),
    );
    ft.check_false(
        Handle::from_handle_number(f.new_number_young(-1.5)),
        Handle::from_handle_number(f.new_number_young(-1.0)),
    );
    ft.check_true(
        Handle::from_handle_number(f.new_number_young(-1.5)),
        Handle::from_handle_number(f.new_number_young(-1.5)),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_branch_if_number_relational_comparison() {
    REGISTER_TEST_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON.p().construct(
        Some(test_branch_if_number_relational_comparison),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"BranchIfNumberRelationalComparison".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_number_array_index() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let number = m.parameter::<Number>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_128_VALUE.p() }),
        );
        m.return_(TNode::from_t_node_smi(
            m.smi_from_int32(m.unchecked_cast_t_node::<Int32T, BoolT>(m.is_number_array_index(number))),
        ));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut indices: [f64; 26] = [
        Smi::MIN_VALUE as f64,
        -11.0,
        -1.0,
        0.0,
        1.0,
        2.0,
        Smi::MAX_VALUE as f64,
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
        Smi::MIN_VALUE as f64 - 1.0,
        Smi::MIN_VALUE as f64 + 1.0,
        Smi::MIN_VALUE as f64 + 1.2,
        MAX_INT as f64 + 1.2,
        MAX_INT as f64 - 10.0,
        MAX_INT as f64 - 1.0,
        MAX_INT as f64,
        MAX_INT as f64 + 1.0,
        MAX_INT as f64 + 10.0,
    ];
    let mut i: usize = 0;
    while i < arraysize!(indices) {
        let index =
            Handle::<Object>::from_handle_number(isolate.factory().new_number_young(*indices.p().cast::<f64>().add(i)));
        let mut array_index: u32 = 0;
        check_eq!(
            Object::to_array_index(index.deref_object(), array_index.p()),
            (ft.call_checked_object(index).deref_smi().value() == 1),
            c"Object::ToArrayIndex(*index, &array_index) == ((*ft.CallChecked<Smi>(index)).value() == 1)"
        );
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_NUMBER_ARRAY_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_number_array_index() {
    REGISTER_TEST_IS_NUMBER_ARRAY_INDEX.p().construct(
        Some(test_is_number_array_index),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsNumberArrayIndex".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_NUMBER_ARRAY_INDEX.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_number_min_max() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester_min =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester_min.state()));
        m.return_(TNode::from_t_node_number(m.number_min(
            m.parameter::<Number>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_43_VALUE.p() }),
            ),
            m.parameter::<Number>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() }),
            ),
        )));
    }
    rt::object!(
        ft_min =
            FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester_min.generate_code()), num_params)
    );
    rt::object!(
        asm_tester_max =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester_max.state()));
        m.return_(TNode::from_t_node_number(m.number_max(
            m.parameter::<Number>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() }),
            ),
            m.parameter::<Number>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() }),
            ),
        )));
    }
    rt::object!(
        ft_max =
            FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester_max.generate_code()), num_params)
    );
    // Test smi values.
    let smi_1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    let smi_2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    let smi_5 = Handle::<Smi>::with_object_smi(Smi::from_int(5), isolate);
    check_eq!(
        ft_min.call_checked::<Smi, _, _, Handle<Smi>>(smi_1, smi_2).deref_smi().value(),
        1,
        c"(*ft_min.CallChecked<Smi>(smi_1, smi_2)).value() == 1"
    );
    check_eq!(
        ft_min.call_checked::<Smi, _, _, Handle<Smi>>(smi_2, smi_1).deref_smi().value(),
        1,
        c"(*ft_min.CallChecked<Smi>(smi_2, smi_1)).value() == 1"
    );
    check_eq!(
        ft_max.call_checked::<Smi, _, _, Handle<Smi>>(smi_1, smi_2).deref_smi().value(),
        2,
        c"(*ft_max.CallChecked<Smi>(smi_1, smi_2)).value() == 2"
    );
    check_eq!(
        ft_max.call_checked::<Smi, _, _, Handle<Smi>>(smi_2, smi_1).deref_smi().value(),
        2,
        c"(*ft_max.CallChecked<Smi>(smi_2, smi_1)).value() == 2"
    );
    // Test double values.
    let double_a = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(2.5));
    let double_b = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(3.5));
    let nan = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(f64::NAN));
    let infinity = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(f64::INFINITY));
    check_eq!(
        ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, double_b).value(),
        2.5,
        c"ft_min.CallChecked<HeapNumber>(double_a, double_b)->value() == 2.5"
    );
    check_eq!(
        ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_b, double_a).value(),
        2.5,
        c"ft_min.CallChecked<HeapNumber>(double_b, double_a)->value() == 2.5"
    );
    check_eq!(
        ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(infinity, double_a).value(),
        2.5,
        c"ft_min.CallChecked<HeapNumber>(infinity, double_a)->value() == 2.5"
    );
    check_eq!(
        ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, infinity).value(),
        2.5,
        c"ft_min.CallChecked<HeapNumber>(double_a, infinity)->value() == 2.5"
    );
    check!(
        isnan_f64(ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(nan, double_a).value()),
        c"std::isnan(ft_min.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    check!(
        isnan_f64(ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, nan).value()),
        c"std::isnan(ft_min.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    check_eq!(
        ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, double_b).value(),
        3.5,
        c"ft_max.CallChecked<HeapNumber>(double_a, double_b)->value() == 3.5"
    );
    check_eq!(
        ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_b, double_a).value(),
        3.5,
        c"ft_max.CallChecked<HeapNumber>(double_b, double_a)->value() == 3.5"
    );
    check_eq!(
        ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(infinity, double_a).value(),
        f64::INFINITY,
        c"ft_max.CallChecked<HeapNumber>(infinity, double_a)->value() == std::numeric_limits<double>::infinity()"
    );
    check_eq!(
        ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, infinity).value(),
        f64::INFINITY,
        c"ft_max.CallChecked<HeapNumber>(double_a, infinity)->value() == std::numeric_limits<double>::infinity()"
    );
    check!(
        isnan_f64(ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(nan, double_a).value()),
        c"std::isnan(ft_max.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    check!(
        isnan_f64(ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, nan).value()),
        c"std::isnan(ft_max.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    // Mixed smi/double values.
    check_eq!(
        ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(smi_1, double_b).value(),
        3.5,
        c"ft_max.CallChecked<HeapNumber>(smi_1, double_b)->value() == 3.5"
    );
    check_eq!(
        ft_max.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_b, smi_1).value(),
        3.5,
        c"ft_max.CallChecked<HeapNumber>(double_b, smi_1)->value() == 3.5"
    );
    check_eq!(
        ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(smi_5, double_b).value(),
        3.5,
        c"ft_min.CallChecked<HeapNumber>(smi_5, double_b)->value() == 3.5"
    );
    check_eq!(
        ft_min.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_b, smi_5).value(),
        3.5,
        c"ft_min.CallChecked<HeapNumber>(double_b, smi_5)->value() == 3.5"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NUMBER_MIN_MAX: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_number_min_max() {
    REGISTER_TEST_NUMBER_MIN_MAX.p().construct(
        Some(test_number_min_max),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NumberMinMax".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_MIN_MAX.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_number_add_sub() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester_add =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester_add.state()));
        m.return_(TNode::from_t_node_number(m.number_add(
            m.parameter::<Number>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_159_VALUE.p() }),
            ),
            m.parameter::<Number>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
            ),
        )));
    }
    rt::object!(
        ft_add =
            FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester_add.generate_code()), num_params)
    );
    rt::object!(
        asm_tester_sub =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester_sub.state()));
        m.return_(TNode::from_t_node_number(m.number_sub(
            m.parameter::<Number>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() }),
            ),
            m.parameter::<Number>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() }),
            ),
        )));
    }
    rt::object!(
        ft_sub =
            FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester_sub.generate_code()), num_params)
    );
    // Test smi values.
    let smi_1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    let smi_2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    check_eq!(
        ft_add.call_checked::<Smi, _, _, Handle<Smi>>(smi_1, smi_2).deref_smi().value(),
        3,
        c"(*ft_add.CallChecked<Smi>(smi_1, smi_2)).value() == 3"
    );
    check_eq!(
        ft_sub.call_checked::<Smi, _, _, Handle<Smi>>(smi_2, smi_1).deref_smi().value(),
        1,
        c"(*ft_sub.CallChecked<Smi>(smi_2, smi_1)).value() == 1"
    );
    // Test double values.
    let double_a = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(2.5));
    let double_b = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(3.0));
    check_eq!(
        ft_add.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, double_b).value(),
        5.5,
        c"ft_add.CallChecked<HeapNumber>(double_a, double_b)->value() == 5.5"
    );
    check_eq!(
        ft_sub.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, double_b).value(),
        -0.5,
        c"ft_sub.CallChecked<HeapNumber>(double_a, double_b)->value() == -.5"
    );
    // Test overflow.
    let smi_max = Handle::<Smi>::with_object_smi(Smi::from_int(Smi::MAX_VALUE), isolate);
    let smi_min = Handle::<Smi>::with_object_smi(Smi::from_int(Smi::MIN_VALUE), isolate);
    check_eq!(
        ft_add.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(smi_max, smi_1).value(),
        Smi::MAX_VALUE as f64 + 1.0,
        c"ft_add.CallChecked<HeapNumber>(smi_max, smi_1)->value() == static_cast<double>(Smi::kMaxValue) + 1"
    );
    check_eq!(
        ft_sub.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(smi_min, smi_1).value(),
        Smi::MIN_VALUE as f64 - 1.0,
        c"ft_sub.CallChecked<HeapNumber>(smi_min, smi_1)->value() == static_cast<double>(Smi::kMinValue) - 1"
    );
    // Test mixed smi/double values.
    check_eq!(
        ft_add.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(smi_1, double_a).value(),
        3.5,
        c"ft_add.CallChecked<HeapNumber>(smi_1, double_a)->value() == 3.5"
    );
    check_eq!(
        ft_add.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, smi_1).value(),
        3.5,
        c"ft_add.CallChecked<HeapNumber>(double_a, smi_1)->value() == 3.5"
    );
    check_eq!(
        ft_sub.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(smi_1, double_a).value(),
        -1.5,
        c"ft_sub.CallChecked<HeapNumber>(smi_1, double_a)->value() == -1.5"
    );
    check_eq!(
        ft_sub.call_checked::<HeapNumber, _, _, Handle_2<HeapNumber>>(double_a, smi_1).value(),
        1.5,
        c"ft_sub.CallChecked<HeapNumber>(double_a, smi_1)->value() == 1.5"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_NUMBER_ADD_SUB: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_number_add_sub() {
    REGISTER_TEST_NUMBER_ADD_SUB.p().construct(
        Some(test_number_add_sub),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"NumberAddSub".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_ADD_SUB.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_clone_empty_fixed_array() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        m.return_(TNode::from_t_node_fixed_array_base(m.clone_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() }),
            ),
            Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().empty_fixed_array();
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(0, *Ptr::to(&mut result.length()).value_move(), c"0u == result->length().value()");
    let _cmp = cmp_eq_impl_tagged_tagged_2(isolate.factory().empty_fixed_array().deref(), result);
    rt::check!(_cmp, v8_fatal, c"*(isolate->factory()->empty_fixed_array()) == result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CLONE_EMPTY_FIXED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_clone_empty_fixed_array() {
    REGISTER_TEST_CLONE_EMPTY_FIXED_ARRAY.p().construct(
        Some(test_clone_empty_fixed_array),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CloneEmptyFixedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLONE_EMPTY_FIXED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_clone_fixed_array() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        m.return_(TNode::from_t_node_fixed_array_base(m.clone_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_110_VALUE.p() }),
            ),
            Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(5, *Ptr::to(&mut result.length()).value_move(), c"5u == result->length().value()");
    check!(is_the_hole_object(result.get(0)), c"IsTheHole(result->get(0))");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(1)).value(),
        1234,
        c"Cast<Smi>(result->get(1)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(2)), c"IsTheHole(result->get(2))");
    check!(is_the_hole_object(result.get(3)), c"IsTheHole(result->get(3))");
    check!(is_the_hole_object(result.get(4)), c"IsTheHole(result->get(4))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CLONE_FIXED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_clone_fixed_array() {
    REGISTER_TEST_CLONE_FIXED_ARRAY.p().construct(
        Some(test_clone_fixed_array),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CloneFixedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLONE_FIXED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_clone_fixed_array_cow() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        m.return_(TNode::from_t_node_fixed_array_base(m.clone_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_129_VALUE.p() }),
            ),
            Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    source.set_map(isolate, Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    let _cmp = cmp_eq_impl_tagged_tagged_2(source.deref(), result);
    rt::check!(_cmp, v8_fatal, c"*source == result");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_CLONE_FIXED_ARRAY_COW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_clone_fixed_array_cow() {
    REGISTER_TEST_CLONE_FIXED_ARRAY_COW.p().construct(
        Some(test_clone_fixed_array_cow),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CloneFixedArrayCOW".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLONE_FIXED_ARRAY_COW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_extract_fixed_array_cow_force_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let flags = Flags::<i32, i32, i32>::new();
        flags.bitor_assign(extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        let constant = optional_3::from_value(m.smi_constant_i32(0));
        m.return_(TNode::from_t_node_fixed_array_base(m.extract_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_15_VALUE.p() }),
            ),
            constant,
            optional_3::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional_3::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            flags,
            Ptr::null(),
            optional_3::from_nullopt_t(NULLOPT),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    source.set_map(isolate, Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    let _cmp = cmp_ne_impl(source.deref(), result);
    rt::check!(_cmp, v8_fatal, c"*source != result");
    check_eq!(5, *Ptr::to(&mut result.length()).value_move(), c"5u == result->length().value()");
    check!(is_the_hole_object(result.get(0)), c"IsTheHole(result->get(0))");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(1)).value(),
        1234,
        c"Cast<Smi>(result->get(1)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(2)), c"IsTheHole(result->get(2))");
    check!(is_the_hole_object(result.get(3)), c"IsTheHole(result->get(3))");
    check!(is_the_hole_object(result.get(4)), c"IsTheHole(result->get(4))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_COW_FORCE_COPY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_extract_fixed_array_cow_force_copy() {
    REGISTER_TEST_EXTRACT_FIXED_ARRAY_COW_FORCE_COPY.p().construct(
        Some(test_extract_fixed_array_cow_force_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ExtractFixedArrayCOWForceCopy".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_COW_FORCE_COPY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_extract_fixed_array_simple() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let flags = Flags::<i32, i32, i32>::new();
        flags.bitor_assign(extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        flags.bitor_assign(extract_fixed_array_flag::DONT_COPY_COW);
        let p1_untagged = optional_3::from_value(m.smi_untag(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() }),
        )));
        let p2_untagged = optional_3::from_value(m.smi_untag(m.parameter_2::<Smi>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() }),
        )));
        m.return_(TNode::from_t_node_fixed_array_base(m.extract_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_59_VALUE.p() }),
            ),
            p1_untagged,
            p2_untagged,
            optional_3::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            flags,
            Ptr::null(),
            optional_3::from_nullopt_t(NULLOPT),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_2_args_fixed_array(
            source,
            Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        )
        .to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(2, *Ptr::to(&mut result.length()).value_move(), c"2u == result->length().value()");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(0)).value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(1)), c"IsTheHole(result->get(1))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_extract_fixed_array_simple() {
    REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE.p().construct(
        Some(test_extract_fixed_array_simple),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ExtractFixedArraySimple".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_extract_fixed_array_simple_smi_constant() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let flags = Flags::<i32, i32, i32>::new();
        flags.bitor_assign(extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        flags.bitor_assign(extract_fixed_array_flag::DONT_COPY_COW);
        let constant_1 = optional_3::from_value(m.smi_constant_i32(1));
        let constant_2 = optional_3::from_value(m.smi_constant_i32(2));
        m.return_(TNode::from_t_node_fixed_array_base(m.extract_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_111_VALUE.p() }),
            ),
            constant_1,
            constant_2,
            optional_3::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            flags,
            Ptr::null(),
            optional_3::from_nullopt_t(NULLOPT),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(2, *Ptr::to(&mut result.length()).value_move(), c"2u == result->length().value()");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(0)).value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(1)), c"IsTheHole(result->get(1))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_SMI_CONSTANT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_extract_fixed_array_simple_smi_constant() {
    REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_SMI_CONSTANT.p().construct(
        Some(test_extract_fixed_array_simple_smi_constant),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ExtractFixedArraySimpleSmiConstant".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_SMI_CONSTANT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_extract_fixed_array_simple_int_ptr_constant() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let flags = Flags::<i32, i32, i32>::new();
        flags.bitor_assign(extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        flags.bitor_assign(extract_fixed_array_flag::DONT_COPY_COW);
        let constant_1 = optional_3::from_value(m.int_ptr_constant(1));
        let constant_2 = optional_3::from_value(m.int_ptr_constant(2));
        m.return_(TNode::from_t_node_fixed_array_base(m.extract_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p() }),
            ),
            constant_1,
            constant_2,
            optional_3::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            flags,
            Ptr::null(),
            optional_3::from_nullopt_t(NULLOPT),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(2, *Ptr::to(&mut result.length()).value_move(), c"2u == result->length().value()");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(0)).value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(1)), c"IsTheHole(result->get(1))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_extract_fixed_array_simple_int_ptr_constant() {
    REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT.p().construct(
        Some(test_extract_fixed_array_simple_int_ptr_constant),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ExtractFixedArraySimpleIntPtrConstant".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_extract_fixed_array_simple_int_ptr_constant_no_doubles() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let constant_1 = optional_3::from_value(m.int_ptr_constant(1));
        let constant_2 = optional_3::from_value(m.int_ptr_constant(2));
        m.return_(TNode::from_t_node_fixed_array_base(m.extract_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_124_VALUE.p() }),
            ),
            constant_1,
            constant_2,
            optional_3::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            Flags::from_flag(extract_fixed_array_flag::FIXED_ARRAYS),
            Ptr::null(),
            optional_3::from_nullopt_t(NULLOPT),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_fixed_array(source).to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(2, *Ptr::to(&mut result.length()).value_move(), c"2u == result->length().value()");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(0)).value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(1)), c"IsTheHole(result->get(1))");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT_NO_DOUBLES: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_extract_fixed_array_simple_int_ptr_constant_no_doubles() {
    REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT_NO_DOUBLES.p().construct(
        Some(test_extract_fixed_array_simple_int_ptr_constant_no_doubles),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ExtractFixedArraySimpleIntPtrConstantNoDoubles".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT_NO_DOUBLES.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_extract_fixed_array_simple_int_ptr_parameters() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let p1_untagged = optional_3::from_value(m.smi_untag(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() }),
        )));
        let p2_untagged = optional_3::from_value(m.smi_untag(m.parameter_2::<Smi>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_93_VALUE.p() }),
        )));
        m.return_(TNode::from_t_node_fixed_array_base(m.extract_fixed_array(
            m.parameter::<FixedArrayBase>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_158_VALUE.p() }),
            ),
            p1_untagged,
            p2_untagged,
            optional_3::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS),
            Ptr::null(),
            optional_3::from_nullopt_t(NULLOPT),
        )));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let source = isolate.factory().new_fixed_array_with_holes(5, AllocationType::Young);
    source.set(1, Smi::from_int(1234));
    let result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_2_args_fixed_array(
            source,
            Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        )
        .to_handle_checked_2(),
    );
    let result = cast::<FixedArray, Object, _, Tagged<FixedArray>>(result_raw.deref_object());
    check_eq!(2, *Ptr::to(&mut result.length()).value_move(), c"2u == result->length().value()");
    check_eq!(
        cast::<Smi, Object, _, TaggedSmi>(result.get(0)).value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(is_the_hole_object(result.get(1)), c"IsTheHole(result->get(1))");
    let source_double = cast::<FixedDoubleArray, FixedArrayBase, _, Handle_2<FixedDoubleArray>>(
        isolate.factory().new_fixed_double_array(5, AllocationType::Young),
    );
    source_double.set(0, 1e01);
    source_double.set(1, 11.0);
    source_double.set(2, 12.0);
    source_double.set(3, 13.0);
    source_double.set(4, 14.0);
    let double_result_raw = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_with_2_args_fixed_double_array(
            source_double,
            Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        )
        .to_handle_checked_2(),
    );
    let double_result = cast::<FixedDoubleArray, Object, _, Tagged<FixedDoubleArray>>(double_result_raw.deref_object());
    check_eq!(2, *Ptr::to(&mut double_result.length()).value_move(), c"2u == double_result->length().value()");
    let _cmp = double_result.get_scalar(0) == 11.0;
    rt::check!(_cmp, v8_fatal, c"double_result->get_scalar(0) == 11");
    let _cmp = double_result.get_scalar(1) == 12.0;
    rt::check!(_cmp, v8_fatal, c"double_result->get_scalar(1) == 12");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_PARAMETERS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_extract_fixed_array_simple_int_ptr_parameters() {
    REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_PARAMETERS.p().construct(
        Some(test_extract_fixed_array_simple_int_ptr_parameters),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"ExtractFixedArraySimpleIntPtrParameters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_PARAMETERS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_single_input_phi_elimination() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            temp1 =
                TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(m.cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            temp2 =
                TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(m.cast())
        );
        rt::object!(
            temp_label = CodeAssemblerLabel::construct_with_vars(
                m.cast(),
                initializer_list::of(&[temp1.cast(), temp2.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end_label = CodeAssemblerLabel::construct_with_vars(
                m.cast(),
                initializer_list::of(&[temp1.cast(), temp2.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        temp1.assign(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_35_VALUE.p() }),
        ));
        temp2.assign(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_85_VALUE.p() }),
        ));
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_object(m.parameter::<Object>(
                    0,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() }),
                )),
                TNode::from_t_node_object(m.parameter::<Object>(
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p() }),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
            )),
            end_label,
            temp_label,
            BranchHint::None,
        );
        m.bind(temp_label);
        temp1.assign(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_67_VALUE.p() }),
        ));
        temp2.assign(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_66_VALUE.p() }),
        ));
        m.goto(end_label);
        m.bind(end_label);
        m.return_(m.unchecked_cast_t_node::<Object, Smi>(temp1.value()));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    // Generating code without an assert is enough to make sure that the
    // single-input phi is properly eliminated.
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SINGLE_INPUT_PHI_ELIMINATION: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_single_input_phi_elimination() {
    REGISTER_TEST_SINGLE_INPUT_PHI_ELIMINATION.p().construct(
        Some(test_single_input_phi_elimination),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"SingleInputPhiElimination".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SINGLE_INPUT_PHI_ELIMINATION.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_double_elements_kind() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        ft_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(ft_tester.state()));
        m.return_(TNode::from_t_node_smi(m.smi_from_int32(m.unchecked_cast_t_node::<Int32T, BoolT>(
            m.is_double_elements_kind_int32_t(m.smi_to_int32(m.parameter_2::<Smi>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_20_VALUE.p() }),
            ))),
        ))));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(ft_tester.generate_code()), num_params)
    );
    check_eq!(cast::<Smi, Object, _, Handle<Smi>>(ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32), isolate)).to_handle_checked_2()).deref_smi().value(), 1, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    check_eq!(cast::<Smi, Object, _, Handle<Smi>>(ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32), isolate)).to_handle_checked_2()).deref_smi().value(), 1, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    check_eq!(
        cast::<Smi, Object, _, Handle<Smi>>(
            ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(
                Smi::from_int(ElementsKind::HOLEY_ELEMENTS as i32),
                isolate
            ))
            .to_handle_checked_2()
        )
        .deref_smi()
        .value(),
        0,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    check_eq!(
        cast::<Smi, Object, _, Handle<Smi>>(
            ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(
                Smi::from_int(ElementsKind::PACKED_ELEMENTS as i32),
                isolate
            ))
            .to_handle_checked_2()
        )
        .deref_smi()
        .value(),
        0,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    check_eq!(cast::<Smi, Object, _, Handle<Smi>>(ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::PACKED_SMI_ELEMENTS as i32), isolate)).to_handle_checked_2()).deref_smi().value(), 0, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(PACKED_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    check_eq!(cast::<Smi, Object, _, Handle<Smi>>(ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::HOLEY_SMI_ELEMENTS as i32), isolate)).to_handle_checked_2()).deref_smi().value(), 0, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    check_eq!(cast::<Smi, Object, _, Handle<Smi>>(ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::DICTIONARY_ELEMENTS as i32), isolate)).to_handle_checked_2()).deref_smi().value(), 0, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(DICTIONARY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_DOUBLE_ELEMENTS_KIND: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_double_elements_kind() {
    REGISTER_TEST_IS_DOUBLE_ELEMENTS_KIND.p().construct(
        Some(test_is_double_elements_kind),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IsDoubleElementsKind".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_DOUBLE_ELEMENTS_KIND.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_call_jump_builtin(mode: CallJumpMode, builtin_call_jump_mode: BuiltinCallJumpMode) {
    let isolate = CcTest::init_isolate_once();
    if matches!(builtin_call_jump_mode, BuiltinCallJumpMode::PCRelative) && !isolate.is_short_builtin_calls_enabled() {
        // PC-relative mode requires short builtin calls to be enabled.
        return;
    }
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let str_ =
        m.parameter::<String>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_87_VALUE.p() }));
    let context = m.get_js_context_parameter();
    let index = m.smi_constant_i32(2);
    if matches!(mode, CallJumpMode::Call) {
        m.return_(m.call_builtin_with_2_args::<Object, String, Smi>(
            builtin::StringRepeat,
            TNode::from_t_node_context(context),
            str_,
            index,
        ));
    } else {
        rt::dcheck!(matches!(mode, CallJumpMode::TailCall));
        m.tail_call_builtin_with_2_args::<String, Smi>(
            builtin::StringRepeat,
            TNode::from_t_node_context(context),
            str_,
            index,
        );
    }
    let mut options = AssemblerOptions::default(isolate);
    options.builtin_call_jump_mode = builtin_call_jump_mode;
    options.isolate_independent_code = false;
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::from_handle(asm_tester.generate_code_with_options(options.p())),
            num_params
        )
    );
    let result = ft.call_with_arg1_string(CcTest::make_string(c"abcdef".p()));
    check!(
        String::equals_isolate(
            isolate,
            DirectHandle::from_handle(CcTest::make_string(c"abcdefabcdef".p())),
            DirectHandle::from_handle(cast::<String, Object, _, Handle_2<String>>(result.to_handle_checked_2()))
        ),
        c"String::Equals(isolate, CcTest::MakeString(\"abcdefabcdef\"), Cast<String>(result.ToHandleChecked()))"
    );
}

#[cfg(feature = "cctest")]
pub unsafe fn test_test_call_builtin_absolute() {
    test_call_jump_builtin(CallJumpMode::Call, BuiltinCallJumpMode::Absolute);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TEST_CALL_BUILTIN_ABSOLUTE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_test_call_builtin_absolute() {
    REGISTER_TEST_TEST_CALL_BUILTIN_ABSOLUTE.p().construct(
        Some(test_test_call_builtin_absolute),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TestCallBuiltinAbsolute".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_BUILTIN_ABSOLUTE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_test_call_builtin_pc_relative() {
    test_call_jump_builtin(CallJumpMode::Call, BuiltinCallJumpMode::PCRelative);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TEST_CALL_BUILTIN_PC_RELATIVE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_test_call_builtin_pc_relative() {
    REGISTER_TEST_TEST_CALL_BUILTIN_PC_RELATIVE.p().construct(
        Some(test_test_call_builtin_pc_relative),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TestCallBuiltinPCRelative".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_BUILTIN_PC_RELATIVE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_test_call_builtin_indirect() {
    test_call_jump_builtin(CallJumpMode::Call, BuiltinCallJumpMode::Indirect);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TEST_CALL_BUILTIN_INDIRECT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_test_call_builtin_indirect() {
    REGISTER_TEST_TEST_CALL_BUILTIN_INDIRECT.p().construct(
        Some(test_test_call_builtin_indirect),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TestCallBuiltinIndirect".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_BUILTIN_INDIRECT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_test_tail_call_builtin_absolute() {
    test_call_jump_builtin(CallJumpMode::TailCall, BuiltinCallJumpMode::Absolute);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_ABSOLUTE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_test_tail_call_builtin_absolute() {
    REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_ABSOLUTE.p().construct(
        Some(test_test_tail_call_builtin_absolute),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TestTailCallBuiltinAbsolute".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_ABSOLUTE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_test_tail_call_builtin_pc_relative() {
    test_call_jump_builtin(CallJumpMode::TailCall, BuiltinCallJumpMode::PCRelative);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_PC_RELATIVE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_test_tail_call_builtin_pc_relative() {
    REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_PC_RELATIVE.p().construct(
        Some(test_test_tail_call_builtin_pc_relative),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TestTailCallBuiltinPCRelative".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_PC_RELATIVE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_test_tail_call_builtin_indirect() {
    test_call_jump_builtin(CallJumpMode::TailCall, BuiltinCallJumpMode::Indirect);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_INDIRECT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_test_tail_call_builtin_indirect() {
    REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_INDIRECT.p().construct(
        Some(test_test_tail_call_builtin_indirect),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"TestTailCallBuiltinIndirect".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_INDIRECT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_instruction_scheduling_caller_saved_registers() {
    // This is a regression test for v8:9775, where TF's instruction scheduler
    // incorrectly moved pure operations in between an ArchSaveCallerRegisters and
    // an ArchRestoreCallerRegisters instruction.
    let old_turbo_instruction_scheduling = V8_FLAGS.turbo_instruction_scheduling.to_value();
    V8_FLAGS.turbo_instruction_scheduling.set(true);
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let x = m.smi_untag(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_40_VALUE.p() })),
    );
    let y = TNode::<WordT>::from_t_node_int_ptr_t(m.word_or(m.word_shr_int_ptr_t(x, 1), m.int_ptr_constant(1)));
    let isolate_ptr = m.external_constant(ExternalReference::isolate_address());
    m.call_c_function_with_caller_saved_registers_machine_type::<ExternalReference, Smi, Smi>(
        m.external_constant(ExternalReference::smi_lexicographic_compare_function()).to_node_ptr(),
        MachineType::Int32(),
        SaveFPRegsMode::Save,
        make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
            MachineType::Pointer(),
            isolate_ptr,
        ),
        make_pair::<MachineType, TNode<Smi>, _, _, MachineType, TNode<Smi>>(
            MachineType::TaggedSigned(),
            m.smi_constant_i32(0),
        ),
        make_pair::<MachineType, TNode<Smi>, _, _, MachineType, TNode<Smi>>(
            MachineType::TaggedSigned(),
            m.smi_constant_i32(0),
        ),
    );
    m.return_(TNode::from_t_node_smi(m.smi_tag(m.signed_word_t(m.word_or_word_t(TNode::from_t_node_int_ptr_t(x), y)))));
    let options = AssemblerOptions::default(isolate);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::from_handle(asm_tester.generate_code_with_options(options.p())),
            num_params
        )
    );
    let input = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(8.0));
    let result = MaybeDirectHandle::from_maybe_handle(ft.call_with_arg1_object(input));
    check!(is_smi_object(result.to_handle_checked_2().deref_object()), c"IsSmi(*result.ToHandleChecked())");
    let _cmp = Object::number_value_object(result.to_handle_checked_2().deref_object()) == 13.0;
    rt::check!(_cmp, v8_fatal, c"Object::NumberValue(*result.ToHandleChecked()) == 13");
    V8_FLAGS.turbo_instruction_scheduling.set(old_turbo_instruction_scheduling);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INSTRUCTION_SCHEDULING_CALLER_SAVED_REGISTERS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_instruction_scheduling_caller_saved_registers() {
    REGISTER_TEST_INSTRUCTION_SCHEDULING_CALLER_SAVED_REGISTERS.p().construct(
        Some(test_instruction_scheduling_caller_saved_registers),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"InstructionSchedulingCallerSavedRegisters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INSTRUCTION_SCHEDULING_CALLER_SAVED_REGISTERS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_wasm_int32_to_heap_number() {
    let isolate = CcTest::init_isolate_once();
    // Smi values.
    // Test integers that can't be Smis (only possible if Smis are 31 bits).
    let mut test_values: [i32; 7] = [1, 0, -1, SMI_MAX_VALUE, SMI_MIN_VALUE, SMI_MAX_VALUE + 1, SMI_MIN_VALUE - 1];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let num_params: i32 = 1;
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        {
            let test_value = *test_values.p().cast::<i32>().add(i);
            rt::object!(
                asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                    isolate,
                    js_parameter_count(num_params),
                    c"test".p()
                )
            );
            rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
            let arg = m.int32_constant(test_value);
            let call_result = m.call_builtin_with_arg::<Object, Int32T>(
                builtin::WasmInt32ToHeapNumber,
                TNode::from_t_node_smi(m.no_context_constant()),
                arg,
            );
            m.return_(call_result);
            rt::object!(
                ft = FunctionTester::construct_with_code(
                    DirectHandle::from_handle(asm_tester.generate_code()),
                    num_params
                )
            );
            let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
            check!(is_number(result.deref_object()), c"IsNumber(*result)");
            let expected = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(test_value as f64),
            );
            check!(
                Object::strict_equals(result.deref_object(), expected.deref_object()),
                c"Object::StrictEquals(*result, *expected)"
            );
        }
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_WASM_INT32_TO_HEAP_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_wasm_int32_to_heap_number() {
    REGISTER_TEST_WASM_INT32_TO_HEAP_NUMBER.p().construct(
        Some(test_wasm_int32_to_heap_number),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"WasmInt32ToHeapNumber".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_INT32_TO_HEAP_NUMBER.p());
}

pub unsafe fn number_to_int32(number: DirectHandle<Object, Handle<Object>>) -> i32 {
    if is_smi_object(number.deref_object()) {
        return Smi::to_int(number.deref_object());
    }
    if is_heap_number(number.deref_object()) {
        let num = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number.deref_object()).value();
        return double_to_int32(num);
    }
    unreachable!()
}

#[cfg(feature = "cctest")]
pub unsafe fn test_wasm_tagged_non_smi_to_int32() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // No Smis here; the builtin can't handle them correctly.
    let mut test_values: [Handle<Object>; 8] = [
        Handle::<Object>::from_handle_number(factory.new_number_young(-0.0)),
        Handle::<Object>::from_handle_number(factory.new_number_young(1.5)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-1.5)),
        Handle::<Object>::from_handle_number(factory.new_number_young(2.0 * SMI_MAX_VALUE as f64)),
        Handle::<Object>::from_handle_number(factory.new_number_young(2.0 * SMI_MIN_VALUE as f64)),
        Handle::<Object>::from_handle_number(factory.new_number_young(f64::INFINITY)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-f64::INFINITY)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-f64::NAN)),
    ];
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let arg =
        m.parameter::<Object>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_36_VALUE.p() }));
    let mut result: i32 = 0;
    let base = m.int_ptr_constant(result.p().raw() as usize as isize).to_node_ptr();
    let value = m
        .call_builtin_with_arg::<Object, Object>(
            builtin::WasmTaggedNonSmiToInt32,
            TNode::from_t_node_context(context),
            arg,
        )
        .to_node_ptr();
    m.store_no_write_barrier(MachineRepresentation::Word32, base, value);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        let test_value = *test_values.p().cast::<Handle<Object>>().add(i);
        ft.call_with_arg1_object(test_value);
        let expected = number_to_int32(DirectHandle::from_handle(test_value));
        check_eq!(result, expected, c"result == expected");
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_WASM_TAGGED_NON_SMI_TO_INT32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_wasm_tagged_non_smi_to_int32() {
    REGISTER_TEST_WASM_TAGGED_NON_SMI_TO_INT32.p().construct(
        Some(test_wasm_tagged_non_smi_to_int32),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"WasmTaggedNonSmiToInt32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_TAGGED_NON_SMI_TO_INT32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_wasm_float32_to_number() {
    let isolate = CcTest::init_isolate_once();
    // Smi values.
    // Max and min Smis can't be represented as floats.
    // Non-Smi values.
    let mut test_values: [f32; 7] = [1.0, 0.0, -1.0, -0.0f64 as f32, 1.5f64 as f32, f32::NAN, f32::INFINITY];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let num_params: i32 = 1;
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        {
            let test_value = *test_values.p().cast::<f32>().add(i) as f64;
            rt::object!(
                asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                    isolate,
                    js_parameter_count(num_params),
                    c"test".p()
                )
            );
            rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
            let arg = m.float32_constant(test_value);
            let call_result = m.call_builtin_with_arg::<Object, Float32T>(
                builtin::WasmFloat32ToNumber,
                TNode::from_t_node_smi(m.no_context_constant()),
                arg,
            );
            m.return_(call_result);
            rt::object!(
                ft = FunctionTester::construct_with_code(
                    DirectHandle::from_handle(asm_tester.generate_code()),
                    num_params
                )
            );
            let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
            check!(is_number(result.deref_object()), c"IsNumber(*result)");
            let expected = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(test_value),
            );
            check!(Object::strict_equals(result.deref_object(), expected.deref_object()) || (isnan_f64(test_value) && isnan_f64(Object::number_value_object(result.deref_object()))), c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            check_eq!(
                is_smi_object(result.deref_object()),
                is_smi_object(expected.deref_object()),
                c"IsSmi(*result) == IsSmi(*expected)"
            );
        }
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_WASM_FLOAT32_TO_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_wasm_float32_to_number() {
    REGISTER_TEST_WASM_FLOAT32_TO_NUMBER.p().construct(
        Some(test_wasm_float32_to_number),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"WasmFloat32ToNumber".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_FLOAT32_TO_NUMBER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_wasm_float64_to_number() {
    let isolate = CcTest::init_isolate_once();
    // Smi values.
    // Non-Smi values.
    let mut test_values: [f64; 9] =
        [1.0, 0.0, -1.0, SMI_MAX_VALUE as f64, SMI_MIN_VALUE as f64, -0.0, 1.5, f64::NAN, f64::INFINITY];
    // FunctionTester can't handle Wasm type arguments, so for each test value,
    // build a function with the arguments baked in, then generate a no-argument
    // function to call.
    let num_params: i32 = 1;
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        {
            let test_value = *test_values.p().cast::<f64>().add(i);
            rt::object!(
                asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                    isolate,
                    js_parameter_count(num_params),
                    c"test".p()
                )
            );
            rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
            let arg = m.float64_constant(test_value);
            let call_result = m.call_builtin_with_arg::<Object, Float64T>(
                builtin::WasmFloat64ToNumber,
                TNode::from_t_node_smi(m.no_context_constant()),
                arg,
            );
            m.return_(call_result);
            rt::object!(
                ft = FunctionTester::construct_with_code(
                    DirectHandle::from_handle(asm_tester.generate_code()),
                    num_params
                )
            );
            let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
            check!(is_number(result.deref_object()), c"IsNumber(*result)");
            let expected = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(test_value),
            );
            check!(Object::strict_equals(result.deref_object(), expected.deref_object()) || (isnan_f64(test_value) && isnan_f64(Object::number_value_object(result.deref_object()))), c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            check_eq!(
                is_smi_object(result.deref_object()),
                is_smi_object(expected.deref_object()),
                c"IsSmi(*result) == IsSmi(*expected)"
            );
        }
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_WASM_FLOAT64_TO_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_wasm_float64_to_number() {
    REGISTER_TEST_WASM_FLOAT64_TO_NUMBER.p().construct(
        Some(test_wasm_float64_to_number),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"WasmFloat64ToNumber".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_FLOAT64_TO_NUMBER.p());
}

pub unsafe fn number_to_float64(number: DirectHandle<Object, Handle<Object>>) -> f64 {
    if is_smi_object(number.deref_object()) {
        return Smi::to_int(number.deref_object()) as f64;
    }
    if is_heap_number(number.deref_object()) {
        return cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number.deref_object()).value();
    }
    unreachable!()
}

#[cfg(feature = "cctest")]
pub unsafe fn test_wasm_tagged_to_float64() {
    let isolate = CcTest::init_isolate_once();
    let factory = isolate.factory();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Smi values.
    // Test some non-Smis.
    // Integer Overflows on platforms with 32 bit Smis.
    let mut test_values: [Handle<Object>; 13] = [
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(1), isolate)),
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(0), isolate)),
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(-1), isolate)),
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(SMI_MAX_VALUE), isolate)),
        Handle::<Object>::from_handle_smi(handle(Smi::from_int(SMI_MIN_VALUE), isolate)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-0.0)),
        Handle::<Object>::from_handle_number(factory.new_number_young(1.5)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-1.5)),
        Handle::<Object>::from_handle_number(factory.new_number_young((2 * SMI_MAX_VALUE) as f64)),
        Handle::<Object>::from_handle_number(factory.new_number_young((2 * SMI_MIN_VALUE) as f64)),
        Handle::<Object>::from_handle_number(factory.new_number_young(f64::INFINITY)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-f64::INFINITY)),
        Handle::<Object>::from_handle_number(factory.new_number_young(-f64::NAN)),
    ];
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let arg =
        m.parameter::<Object>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() }));
    let mut result: f64 = 0.0;
    let base = m.int_ptr_constant(result.p().raw() as usize as isize).to_node_ptr();
    let value = m
        .call_builtin_with_arg::<Object, Object>(builtin::WasmTaggedToFloat64, TNode::from_t_node_context(context), arg)
        .to_node_ptr();
    m.store_no_write_barrier(MachineRepresentation::Float64, base, value);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        let test_value = *test_values.p().cast::<Handle<Object>>().add(i);
        ft.call_with_arg1_object(test_value);
        let expected = number_to_float64(DirectHandle::from_handle(test_value));
        if isnan_f64(expected) {
            check!(isnan_f64(result), c"std::isnan(result)");
        } else {
            check_eq!(result, expected, c"result == expected");
        }
        i += 1;
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_WASM_TAGGED_TO_FLOAT64: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_wasm_tagged_to_float64() {
    REGISTER_TEST_WASM_TAGGED_TO_FLOAT64.p().construct(
        Some(test_wasm_tagged_to_float64),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"WasmTaggedToFloat64".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_TAGGED_TO_FLOAT64.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_smi_untag_left_shift_optimization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let param = m.unchecked_parameter::<TaggedIndex>(0);
    let unoptimized =
        TNode::<WordT>::from_t_node_int_ptr_t(m.int_ptr_mul(m.tagged_index_to_int_ptr(param), m.int_ptr_constant(8)));
    let optimized = m.word_shl_word_t_i32(
        TNode::from_t_node_int_ptr_t(
            m.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_tagged_index(param)),
        ),
        3 - SMI_TAG_SIZE,
    );
    m.static_assert(m.word_equal(unoptimized, optimized), c"unknown position".p());
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    let options = AssemblerOptions::default(isolate);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::from_handle(asm_tester.generate_code_with_options(options.p())),
            num_params
        )
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SMI_UNTAG_LEFT_SHIFT_OPTIMIZATION: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_smi_untag_left_shift_optimization() {
    REGISTER_TEST_SMI_UNTAG_LEFT_SHIFT_OPTIMIZATION.p().construct(
        Some(test_smi_untag_left_shift_optimization),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"SmiUntagLeftShiftOptimization".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SMI_UNTAG_LEFT_SHIFT_OPTIMIZATION.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_unsigned_smi_shift_left() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let shift_bits = BIT_FIELD_SHIFT_8;
    let base: i32 = 1i32.wrapping_shl(SMI_VALUE_SIZE.wrapping_sub(shift_bits).wrapping_sub(1) as u32);
    let target = if smi_values_are32_bits() {
        base.wrapping_shl(shift_bits as u32) as u32
    } else {
        (base.wrapping_shl(shift_bits as u32) | i32::MIN) as u32
    } as i32;
    let a = m.smi_constant_smi(Smi::from_int(base));
    let enum_index = m.unsigned_smi_shl(a, shift_bits);
    let raw = m.truncate_int_ptr_to_int32(m.smi_untag(enum_index));
    let expected = m.int32_constant(target);
    m.fast_check(m.word32_equal_word32_t(TNode::from_t_node_int32_t(raw), TNode::from_t_node_int32_t(expected)));
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UNSIGNED_SMI_SHIFT_LEFT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_unsigned_smi_shift_left() {
    REGISTER_TEST_UNSIGNED_SMI_SHIFT_LEFT.p().construct(
        Some(test_unsigned_smi_shift_left),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"UnsignedSmiShiftLeft".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UNSIGNED_SMI_SHIFT_LEFT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_smi_untag_comparison_optimization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let a = m.unchecked_parameter::<Smi>(0);
    let b = m.unchecked_parameter::<Smi>(1);
    let unoptimized = m
        .uint_ptr_less_than(TNode::from_t_node_int_ptr_t(m.smi_untag(a)), TNode::from_t_node_int_ptr_t(m.smi_untag(b)));
    let optimized = m.uint32_less_than(
        TNode::from_t_node_int32_t(
            m.truncate_int_ptr_to_int32(m.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_smi(a))),
        ),
        TNode::from_t_node_int32_t(
            m.truncate_int_ptr_to_int32(m.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_smi(b))),
        ),
    );
    m.static_assert(
        m.word32_equal_word32_t(TNode::from_t_node(unoptimized), TNode::from_t_node(optimized)),
        c"unknown position".p(),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    let options = AssemblerOptions::default(isolate);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::from_handle(asm_tester.generate_code_with_options(options.p())),
            num_params
        )
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SMI_UNTAG_COMPARISON_OPTIMIZATION: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_smi_untag_comparison_optimization() {
    REGISTER_TEST_SMI_UNTAG_COMPARISON_OPTIMIZATION.p().construct(
        Some(test_smi_untag_comparison_optimization),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"SmiUntagComparisonOptimization".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SMI_UNTAG_COMPARISON_OPTIMIZATION.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_pop_count() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    rt::scoped!(
        VectorU32PairI32,
        test_cases = VectorU32PairI32::from_initializer_list_initializer_list_3(initializer_list::of(&[
            pair::<u32, i32>::with_u1_i32_move(0, 0),
            pair::<u32, i32>::with_u1_i32_move(1, 1),
            pair::<u32, i32>::with_u1_i32_move(1 << 31, 1),
            pair::<u32, i32>::with_u1_i32_move(0b01010101010101010101010101010101, 16),
            pair::<u32, i32>::with_u1(0b10101010101010101010101010101010, 16),
            /* arbitrarily chosen */ pair::<u32, i32>::with_u1(0b11100011100000011100011111000111, 17)
        ]))
    );
    for test_case in rt::values(test_cases.begin().__i, test_cases.end().__i) {
        let value32 = test_case.first;
        let value64 = ((value32 as usize) << 32) | value32 as usize;
        let expected_pop32 = test_case.second;
        let expected_pop64: i32 = 2i32.wrapping_mul(expected_pop32);
        let pop32 = m.population_count32(TNode::from_t_node_uint32_t(m.uint32_constant(value32)));
        m.fast_check(m.word32_equal_word32_t(
            TNode::from_t_node_int32_t(pop32),
            TNode::from_t_node_int32_t(m.int32_constant(expected_pop32)),
        ));
        if m.is64() {
            // TODO(emrich): enable once 64-bit operations are supported on 32-bit
            // architectures.

            let pop64 = m.population_count64(TNode::<Word64T>::from_t_node_uint64_t(m.uint64_constant(value64)));
            m.fast_check(m.word64_equal(
                TNode::from_t_node_int64_t(pop64),
                TNode::from_t_node_int64_t(m.int64_constant(expected_pop64 as isize)),
            ));
        }
    }
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_POP_COUNT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_pop_count() {
    REGISTER_TEST_POP_COUNT.p().construct(
        Some(test_pop_count),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"PopCount".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_COUNT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_count_trailing_zeros() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    rt::scoped!(
        VectorU32PairI32,
        test_cases = VectorU32PairI32::from_initializer_list_initializer_list_3(initializer_list::of(&[
            pair::<u32, i32>::with_u1_i32_move(1, 0),
            pair::<u32, i32>::with_u1_i32_move(2, 1),
            pair::<u32, i32>::with_u1_i32_move(0b0101010_0000_0000, 9),
            pair::<u32, i32>::with_u1_i32_move(1 << 31, 31),
            pair::<u32, i32>::with_u1(u32::MAX, 0)
        ]))
    );
    for test_case in rt::values(test_cases.begin().__i, test_cases.end().__i) {
        let value32 = test_case.first;
        let value64 = (value32 as usize) << 32;
        let expected_ctz32 = test_case.second;
        let expected_ctz64 = expected_ctz32.wrapping_add(32);
        let pop32 = m.count_trailing_zeros32(TNode::from_t_node_uint32_t(m.uint32_constant(value32)));
        m.fast_check(m.word32_equal_word32_t(
            TNode::from_t_node_int32_t(pop32),
            TNode::from_t_node_int32_t(m.int32_constant(expected_ctz32)),
        ));
        if m.is64() {
            // TODO(emrich): enable once 64-bit operations are supported on 32-bit
            // architectures.

            let pop64_ext =
                m.count_trailing_zeros64(TNode::<Word64T>::from_t_node_uint64_t(m.uint64_constant(value32 as usize)));
            let pop64 = m.count_trailing_zeros64(TNode::<Word64T>::from_t_node_uint64_t(m.uint64_constant(value64)));
            m.fast_check(m.word64_equal(
                TNode::from_t_node_int64_t(pop64_ext),
                TNode::from_t_node_int64_t(m.int64_constant(expected_ctz32 as isize)),
            ));
            m.fast_check(m.word64_equal(
                TNode::from_t_node_int64_t(pop64),
                TNode::from_t_node_int64_t(m.int64_constant(expected_ctz64 as isize)),
            ));
        }
    }
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_COUNT_TRAILING_ZEROS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_count_trailing_zeros() {
    REGISTER_TEST_COUNT_TRAILING_ZEROS.p().construct(
        Some(test_count_trailing_zeros),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"CountTrailingZeros".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COUNT_TRAILING_ZEROS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_int_ptr_mul_high() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let a = m.int_ptr_constant(isize::MIN);
    let b = m.smi_untag(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() })),
    );
    let res = m.int_ptr_mul_high(a, b);
    m.return_(TNode::from_t_node_smi(m.smi_tag(res)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(
        -147694,
        ft.call_checked_smi::<Smi, Handle<Smi>>(handle(Smi::from_int(295387), isolate)).deref_smi().value(),
        c"-147694 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()"
    );
    check_eq!(
        -147694,
        signed_mul_high32(i32::MIN, 295387),
        c"-147694 == base::bits::SignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    check_eq!(
        -147694,
        signed_mul_high64(isize::MIN, 295387),
        c"-147694 == base::bits::SignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT_PTR_MUL_HIGH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_int_ptr_mul_high() {
    REGISTER_TEST_INT_PTR_MUL_HIGH.p().construct(
        Some(test_int_ptr_mul_high),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IntPtrMulHigh".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT_PTR_MUL_HIGH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_int_ptr_mul_high_constant_foldable() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let a = m.int_ptr_constant(isize::MIN);
    let b = m.int_ptr_constant(295387);
    let res = m.int_ptr_mul_high(a, b);
    m.return_(TNode::from_t_node_smi(m.smi_tag(res)));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    check_eq!(-147694, ft.call_checked_2().deref_smi().value(), c"-147694 == (*ft.CallChecked<Smi>()).value()");
    check_eq!(
        -147694,
        signed_mul_high32(i32::MIN, 295387),
        c"-147694 == base::bits::SignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    check_eq!(
        -147694,
        signed_mul_high64(isize::MIN, 295387),
        c"-147694 == base::bits::SignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT_PTR_MUL_HIGH_CONSTANT_FOLDABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_int_ptr_mul_high_constant_foldable() {
    REGISTER_TEST_INT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p().construct(
        Some(test_int_ptr_mul_high_constant_foldable),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IntPtrMulHighConstantFoldable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_uint_ptr_mul_high() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let a = m.int_ptr_constant(isize::MIN);
    let b = m.smi_untag(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_64_VALUE.p() })),
    );
    let res = m.signed_word_t(TNode::from_t_node_uint_ptr_t(m.uint_ptr_mul_high(
        m.unsigned_word_t(TNode::from_t_node_int_ptr_t(a)),
        m.unsigned_word_t(TNode::from_t_node_int_ptr_t(b)),
    )));
    m.return_(TNode::from_t_node_smi(m.smi_tag(res)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(
        147693,
        ft.call_checked_smi::<Smi, Handle<Smi>>(handle(Smi::from_int(295387), isolate)).deref_smi().value(),
        c"147693 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()"
    );
    check_eq_4!(
        147693,
        unsigned_mul_high32(i32::MIN as u32, 295387),
        c"147693 == base::bits::UnsignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    check_eq_2!(
        147693,
        unsigned_mul_high64(isize::MIN as usize, 295387),
        c"147693 == base::bits::UnsignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT_PTR_MUL_HIGH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_uint_ptr_mul_high() {
    REGISTER_TEST_UINT_PTR_MUL_HIGH.p().construct(
        Some(test_uint_ptr_mul_high),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"UintPtrMulHigh".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT_PTR_MUL_HIGH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_uint_ptr_mul_high_constant_foldable() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let a = m.int_ptr_constant(isize::MIN);
    let b = m.int_ptr_constant(295387);
    let res = m.signed_word_t(TNode::from_t_node_uint_ptr_t(m.uint_ptr_mul_high(
        m.unsigned_word_t(TNode::from_t_node_int_ptr_t(a)),
        m.unsigned_word_t(TNode::from_t_node_int_ptr_t(b)),
    )));
    m.return_(TNode::from_t_node_smi(m.smi_tag(res)));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    check_eq!(147693, ft.call_checked_2().deref_smi().value(), c"147693 == (*ft.CallChecked<Smi>()).value()");
    check_eq_4!(
        147693,
        unsigned_mul_high32(i32::MIN as u32, 295387),
        c"147693 == base::bits::UnsignedMulHigh32( static_cast<uint32_t>(std::numeric_limits<int32_t>::min()), 295387)"
    );
    check_eq_2!(
        147693,
        unsigned_mul_high64(isize::MIN as usize, 295387),
        c"147693 == base::bits::UnsignedMulHigh64( static_cast<uint64_t>(std::numeric_limits<int64_t>::min()), 295387)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT_PTR_MUL_HIGH_CONSTANT_FOLDABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_uint_ptr_mul_high_constant_foldable() {
    REGISTER_TEST_UINT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p().construct(
        Some(test_uint_ptr_mul_high_constant_foldable),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"UintPtrMulHighConstantFoldable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_int_ptr_mul_with_overflow() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    {
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let a = m.int_ptr_constant(isize::MIN);
        let b = m.smi_untag(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() }),
        ));
        let pair = m.int_ptr_mul_with_overflow(a, b);
        let overflow = m.projection::<1, IntPtrT, BoolT, BoolT>(pair);
        m.return_(TNode::from_t_node_boolean(m.select_boolean_constant(overflow)));
        rt::object!(
            ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
        );
        check!(
            is_true_object(
                ft.call_with_arg1_smi(handle(Smi::from_int(-1), isolate)).to_handle_checked_2().deref_object()
            ),
            c"IsTrue(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        check!(
            is_false_object(
                ft.call_with_arg1_smi(handle(Smi::from_int(1), isolate)).to_handle_checked_2().deref_object()
            ),
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        check!(
            is_true_object(
                ft.call_with_arg1_smi(handle(Smi::from_int(2), isolate)).to_handle_checked_2().deref_object()
            ),
            c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
        );
        check!(
            is_false_object(
                ft.call_with_arg1_smi(handle(Smi::from_int(0), isolate)).to_handle_checked_2().deref_object()
            ),
            c"IsFalse(*ft.Call(handle(Smi::FromInt(0), isolate)).ToHandleChecked())"
        );
    }
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
    let a = m.int_ptr_constant(isize::MAX);
    let b = m.smi_untag(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_95_VALUE.p() })),
    );
    let pair = m.int_ptr_mul_with_overflow(a, b);
    let overflow = m.projection::<1, IntPtrT, BoolT, BoolT>(pair);
    m.return_(TNode::from_t_node_boolean(m.select_boolean_constant(overflow)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check!(
        is_false_object(ft.call_with_arg1_smi(handle(Smi::from_int(-1), isolate)).to_handle_checked_2().deref_object()),
        c"IsFalse(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
    );
    check!(
        is_false_object(ft.call_with_arg1_smi(handle(Smi::from_int(1), isolate)).to_handle_checked_2().deref_object()),
        c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
    );
    check!(
        is_true_object(ft.call_with_arg1_smi(handle(Smi::from_int(2), isolate)).to_handle_checked_2().deref_object()),
        c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT_PTR_MUL_WITH_OVERFLOW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_int_ptr_mul_with_overflow() {
    REGISTER_TEST_INT_PTR_MUL_WITH_OVERFLOW.p().construct(
        Some(test_int_ptr_mul_with_overflow),
        c"../../test/cctest/test-code-stub-assembler.cc".p(),
        c"IntPtrMulWithOverflow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT_PTR_MUL_WITH_OVERFLOW.p());
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/test/cctest/test_code_stub_assembler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
