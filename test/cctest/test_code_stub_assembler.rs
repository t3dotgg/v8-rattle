// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::core_::tunable::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::imports::nan;
use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStoreInitializationMode};
use crate::include::v8_data::Data;
use crate::include::v8_internal::{
    GB, MB, SMI_MAX_VALUE, SMI_MIN_VALUE, SMI_TAG_SIZE, SMI_VALUE_SIZE, SmiTagging, smi_values_are32_bits,
};
use crate::include::v8_local_handle::{Local, New};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_promise::{Promise, PromiseHookType, PromiseState};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::functional::{
    function_104, function_4, function_45, function_46, function_47, function_48, function_57, function_60,
    function_61, function_62, function_91,
};
use crate::lib::initializer_list::{InitializerListU32I32, initializer_list};
use crate::lib::math::isnan_f64;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::{
    NameDictionaryLookupValue, NameDictionaryLookupValue_2, NameDictionaryLookupValue_3, NameDictionaryLookupValue_4,
    NameDictionaryLookupValue_5, TestDictionaryAllocationValue, TestEntryToIndexValue, TestNameDictionaryLookupValue,
    TestNameDictionaryLookupValue_2, TestNameDictionaryLookupValue_3, TestNameDictionaryLookupValue_4,
    TestNameDictionaryLookupValue_5, TestNameDictionaryLookupValue_6, source_location,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorJSObjectHandleAllocator, VectorU32PairAllocatorI32};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_8, BitFieldU32_3_3};
use crate::src::base::bits::{signed_mul_high32, signed_mul_high64, unsigned_mul_high32, unsigned_mul_high64};
use crate::src::base::flags::{Flags, FlagsPropertyHandlerFlags};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_4, check_lt, cmp_eq_impl, cmp_eq_impl_13, cmp_eq_impl_2,
    cmp_eq_impl_i32_usize, cmp_eq_impl_object_tagged, cmp_eq_impl_read_only_tagged_object,
    cmp_eq_impl_read_only_tagged_tagged, cmp_eq_impl_tagged_object, cmp_eq_impl_tagged_tagged, cmp_ge_impl,
    cmp_lt_impl_usize, cmp_ne_impl_usize, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, arraysize_2, bit_cast};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{array_vector, vector_of_array_ref};
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins_array_gen::Call_2;
use crate::src::builtins::builtins_promise::{FunctionContextSlot, PromiseBuiltins, PromiseResolvingFunctionContextSlot};
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::src::codegen::tnode;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_NAME, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, IndexAdvanceMode, LoadName, LookupMode,
    SlackTrackingMode, extract_fixed_array_flag,
};
use crate::src::codegen::define_code_stub_assembler_macros::bind;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::interface_descriptors::{
    FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2, JSTrampolineDescriptor,
    JSTrampolineDescriptorParameterIndices, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Float32T, Float64T, Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE, MachineRepresentationOf,
    MachineRepresentationOf_3, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, TNodeJSFunctionUndefined, TNodeJSReceiver,
    Uint16T, Uint32T, UintPtrT, Word32T, Word64T, WordT,
};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, BranchHint, CallJumpMode, EXTERNAL_INT32_ARRAY, GotoHint,
    LanguageMode, MAX_INT, MAX_SAFE_INTEGER, MinimumCapacity, NewJSObjectType,
    SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD, SaveFPRegsMode, ShouldThrow, TAGGED_SIZE, js_parameter_count,
    kJSArgcReceiverSlots,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, CodeAssemblerVariable, Parameter_2, TypedCodeAssemblerVariable,
};
use crate::src::copies::base::logging::{
    cmp_eq_impl_elements_kind, cmp_eq_impl_isize_i32, cmp_eq_impl_isize_isize, cmp_eq_impl_object,
    cmp_eq_impl_promise_state, cmp_le_impl_u32, cmp_le_impl_u32_2, cmp_lt_impl_i32_u32, cmp_lt_impl_lhs_u32_2,
};
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::FlattenIntoArrayWithMapFnDescriptor;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle, is_js_any, is_object};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory};
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::{double_to_int32, number_to_int64, number_to_uint32};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::dictionary;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{CastTraitsSmi, cast};
use crate::src::objects::code::Code;
use crate::src::objects::compilation_cache_table::IsMatch;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, DetailsAt, DetailsAtPut, Dictionary,
    GlobalDictionary, GlobalDictionaryShape, HAS_DETAILS, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryBaseShape, NumberDictionaryShape, Unwrap,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::hash_table::{
    BaseShape, ENTRY_KEY_INDEX, EntryToIndex, FirstProbe, HashTable, MAX_CAPACITY, MAX_CAPACITY_2,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_context, is_fixed_array, is_heap_number, is_heap_number_heap_object,
    is_internalized_string_heap_object, is_js_function, is_js_object_heap_object, is_js_promise,
    is_js_promise_heap_object, is_promise_capability, is_string, is_transition_array,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{
    AddNoUpdateNextEnumerationIndex, Make_2, Object, PropertyNormalizationMode, Rehash, TransitionFlag, TryNew,
    WriteBarrierMode,
};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{is_false_object, is_the_hole_object, is_true_object, is_undefined_object};
use crate::src::objects::ordered_hash_table::{INITIAL_CAPACITY, OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::PromiseCapability;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, READ_ONLY,
    Representation, property_attributes_from_int,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String, StringEncoding};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSReceiver, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::union::{Union, UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::char_predicates::is_white_space_or_line_terminator;
use crate::src::utils::utils::compute_seeded_hash;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::cctest::cctest::{CcTest, compile_run_str};
use crate::test_::cctest::cctest_utils::get_stack_pointer;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_100_VALUE, SOURCE_LOCATION_IMPL_101_VALUE, SOURCE_LOCATION_IMPL_102_VALUE,
    SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_104_VALUE, SOURCE_LOCATION_IMPL_105_VALUE,
    SOURCE_LOCATION_IMPL_106_VALUE, SOURCE_LOCATION_IMPL_107_VALUE, SOURCE_LOCATION_IMPL_108_VALUE,
    SOURCE_LOCATION_IMPL_109_VALUE, SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_115_VALUE,
    SOURCE_LOCATION_IMPL_116_VALUE, SOURCE_LOCATION_IMPL_117_VALUE, SOURCE_LOCATION_IMPL_118_VALUE,
    SOURCE_LOCATION_IMPL_119_VALUE, SOURCE_LOCATION_IMPL_11_VALUE, SOURCE_LOCATION_IMPL_120_VALUE,
    SOURCE_LOCATION_IMPL_121_VALUE, SOURCE_LOCATION_IMPL_122_VALUE, SOURCE_LOCATION_IMPL_123_VALUE,
    SOURCE_LOCATION_IMPL_126_VALUE, SOURCE_LOCATION_IMPL_127_VALUE, SOURCE_LOCATION_IMPL_130_VALUE,
    SOURCE_LOCATION_IMPL_131_VALUE, SOURCE_LOCATION_IMPL_132_VALUE, SOURCE_LOCATION_IMPL_136_VALUE,
    SOURCE_LOCATION_IMPL_138_VALUE, SOURCE_LOCATION_IMPL_139_VALUE, SOURCE_LOCATION_IMPL_13_VALUE,
    SOURCE_LOCATION_IMPL_140_VALUE, SOURCE_LOCATION_IMPL_141_VALUE, SOURCE_LOCATION_IMPL_142_VALUE,
    SOURCE_LOCATION_IMPL_143_VALUE, SOURCE_LOCATION_IMPL_144_VALUE, SOURCE_LOCATION_IMPL_145_VALUE,
    SOURCE_LOCATION_IMPL_146_VALUE, SOURCE_LOCATION_IMPL_148_VALUE, SOURCE_LOCATION_IMPL_149_VALUE,
    SOURCE_LOCATION_IMPL_14_VALUE, SOURCE_LOCATION_IMPL_151_VALUE, SOURCE_LOCATION_IMPL_155_VALUE,
    SOURCE_LOCATION_IMPL_156_VALUE, SOURCE_LOCATION_IMPL_158_VALUE, SOURCE_LOCATION_IMPL_159_VALUE,
    SOURCE_LOCATION_IMPL_15_VALUE, SOURCE_LOCATION_IMPL_160_VALUE, SOURCE_LOCATION_IMPL_161_VALUE,
    SOURCE_LOCATION_IMPL_165_VALUE, SOURCE_LOCATION_IMPL_17_VALUE, SOURCE_LOCATION_IMPL_18_VALUE,
    SOURCE_LOCATION_IMPL_19_VALUE, SOURCE_LOCATION_IMPL_20_VALUE, SOURCE_LOCATION_IMPL_21_VALUE,
    SOURCE_LOCATION_IMPL_22_VALUE, SOURCE_LOCATION_IMPL_23_VALUE, SOURCE_LOCATION_IMPL_25_VALUE,
    SOURCE_LOCATION_IMPL_27_VALUE, SOURCE_LOCATION_IMPL_29_VALUE, SOURCE_LOCATION_IMPL_2_VALUE,
    SOURCE_LOCATION_IMPL_30_VALUE, SOURCE_LOCATION_IMPL_34_VALUE, SOURCE_LOCATION_IMPL_35_VALUE,
    SOURCE_LOCATION_IMPL_39_VALUE, SOURCE_LOCATION_IMPL_3_VALUE, SOURCE_LOCATION_IMPL_40_VALUE,
    SOURCE_LOCATION_IMPL_41_VALUE, SOURCE_LOCATION_IMPL_42_VALUE, SOURCE_LOCATION_IMPL_44_VALUE,
    SOURCE_LOCATION_IMPL_45_VALUE, SOURCE_LOCATION_IMPL_47_VALUE, SOURCE_LOCATION_IMPL_48_VALUE,
    SOURCE_LOCATION_IMPL_49_VALUE, SOURCE_LOCATION_IMPL_4_VALUE, SOURCE_LOCATION_IMPL_50_VALUE,
    SOURCE_LOCATION_IMPL_53_VALUE, SOURCE_LOCATION_IMPL_54_VALUE, SOURCE_LOCATION_IMPL_58_VALUE,
    SOURCE_LOCATION_IMPL_59_VALUE, SOURCE_LOCATION_IMPL_5_VALUE, SOURCE_LOCATION_IMPL_60_VALUE,
    SOURCE_LOCATION_IMPL_61_VALUE, SOURCE_LOCATION_IMPL_62_VALUE, SOURCE_LOCATION_IMPL_64_VALUE,
    SOURCE_LOCATION_IMPL_66_VALUE, SOURCE_LOCATION_IMPL_67_VALUE, SOURCE_LOCATION_IMPL_68_VALUE,
    SOURCE_LOCATION_IMPL_6_VALUE, SOURCE_LOCATION_IMPL_70_VALUE, SOURCE_LOCATION_IMPL_71_VALUE,
    SOURCE_LOCATION_IMPL_72_VALUE, SOURCE_LOCATION_IMPL_73_VALUE, SOURCE_LOCATION_IMPL_78_VALUE,
    SOURCE_LOCATION_IMPL_79_VALUE, SOURCE_LOCATION_IMPL_7_VALUE, SOURCE_LOCATION_IMPL_80_VALUE,
    SOURCE_LOCATION_IMPL_81_VALUE, SOURCE_LOCATION_IMPL_83_VALUE, SOURCE_LOCATION_IMPL_84_VALUE,
    SOURCE_LOCATION_IMPL_85_VALUE, SOURCE_LOCATION_IMPL_86_VALUE, SOURCE_LOCATION_IMPL_88_VALUE,
    SOURCE_LOCATION_IMPL_89_VALUE, SOURCE_LOCATION_IMPL_90_VALUE, SOURCE_LOCATION_IMPL_93_VALUE,
    SOURCE_LOCATION_IMPL_96_VALUE, SOURCE_LOCATION_IMPL_97_VALUE, SOURCE_LOCATION_IMPL_98_VALUE,
    SOURCE_LOCATION_IMPL_99_VALUE, SOURCE_LOCATION_IMPL_9_VALUE, SOURCE_LOCATION_IMPL_VALUE,
};
use crate::test_::cctest::copies::src::base::logging;
use crate::test_::cctest::copies::src::base::logging::{cmp_eq_impl_js_receiver, cmp_eq_impl_u8};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::shared::copies::src::base::logging::{
    cmp_eq_impl_f64_i32, cmp_eq_impl_i32_2, cmp_eq_impl_smi_object, cmp_eq_impl_smi_smi, cmp_ne_impl_fixed_array,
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

pub unsafe fn test_call_c_function() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let fun_constant = CodeAssembler::external_constant(
        m as *mut CodeAssembler,
        ExternalReference::create_usize(
            rt::fn_address_with(
                sum10 as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
                rt::Signature::new(10, 0, false),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ),
    );
    let type_intptr = MachineType::IntPtr();
    let result = CodeAssembler::unchecked_cast::<IntPtrT>(
        m as *mut CodeAssembler,
        CodeAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type(
            m as *mut CodeAssembler,
            fun_constant.to_node_ptr(),
            optional::<MachineType>::from_v_ref(type_intptr),
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 0);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 1);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 2);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 3);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 4);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 5);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 6);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 7);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 8);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 9);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
        ),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, result)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
    check_eq!(
        45,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
        c"45 == Cast<Smi>(*result).value()"
    );
}

pub static REGISTER_TEST_CALL_C_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_call_c_function() {
    CcTest::construct(
        REGISTER_TEST_CALL_C_FUNCTION.p(),
        Some(test_call_c_function),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CallCFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CALL_C_FUNCTION.p());
}

pub unsafe fn test_call_c_function_with_caller_saved_registers() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let fun_constant = CodeAssembler::external_constant(
        m as *mut CodeAssembler,
        ExternalReference::create_usize(
            rt::fn_address(sum3 as unsafe fn(i32, i32, i32) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ),
    );
    let type_intptr = MachineType::IntPtr();
    let result = CodeAssembler::unchecked_cast::<IntPtrT>(
        m as *mut CodeAssembler,
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type::<IntPtrT, IntPtrT, IntPtrT>(
            m as *mut CodeAssembler,
            fun_constant.to_node_ptr(),
            type_intptr,
            SaveFPRegsMode::Save,
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 0);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 1);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
            {
                let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 2);
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, a)
            },
        ),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, result)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
    check_eq!(
        3,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
        c"3 == Cast<Smi>(*result).value()"
    );
}

pub static REGISTER_TEST_CALL_C_FUNCTION_WITH_CALLER_SAVED_REGISTERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_call_c_function_with_caller_saved_registers() {
    CcTest::construct(
        REGISTER_TEST_CALL_C_FUNCTION_WITH_CALLER_SAVED_REGISTERS.p(),
        Some(test_call_c_function_with_caller_saved_registers),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CallCFunctionWithCallerSavedRegisters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CALL_C_FUNCTION_WITH_CALLER_SAVED_REGISTERS.p());
}

pub unsafe fn test_store_raw_argument() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let raw_arguments_count: u32 = 2;
    // clang-format off
    let mut inputs: [usize; 2] = [0x12345678_9abcdef1, 0xcafebaad_deadd00d];
    // clang-format on
    {
        let mode = CodeStubAssembler::smi_to_int32(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_146_VALUE.p() }),
            ),
        );
        rt::object!(
            if_clear = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float64 = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_intptr = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int32 = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            unreachable = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(done = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred));
        let mut labels: [*mut CodeAssemblerLabel; 4] = [if_clear, if_float64, if_intptr, if_int32];
        let mut modes: [i32; 4] = [
            TestStoreRawArgumentMode::Clear as i32,
            TestStoreRawArgumentMode::InputAsFloat64 as i32,
            TestStoreRawArgumentMode::InputAsIntPtr as i32,
            TestStoreRawArgumentMode::InputAsInt32 as i32,
        ];
        const { assert!(TestStoreRawArgumentMode::ModesCount as usize == size_of::<[i8; 4]>()) };
        const { assert!(TestStoreRawArgumentMode::ModesCount as usize == size_of::<[i8; 4]>()) };
        CodeAssembler::switch_i32(
            m as *mut CodeAssembler,
            mode.to_node_ptr(),
            unreachable,
            &raw mut modes as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            TestStoreRawArgumentMode::ModesCount as usize,
        );
        CodeStubAssembler::bind(m, if_clear);
        // Init with 64-bit zeros.
        for i in 0..raw_arguments_count {
            CodeStubAssembler::store_raw_argument::<Float64T, { MachineRepresentationOf_3::<Float64T>::VALUE as u8 }>(
                m,
                i,
                CodeAssembler::float64_constant(m as *mut CodeAssembler, bit_cast::<usize, f64>(&0)),
            );
        }
        CodeAssembler::goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::bind(m, if_float64);
        // Init with input[i] values as Float64T.
        for i in 0..raw_arguments_count {
            CodeStubAssembler::store_raw_argument::<Float64T, { MachineRepresentationOf_3::<Float64T>::VALUE as u8 }>(
                m,
                i,
                CodeAssembler::float64_constant(
                    m as *mut CodeAssembler,
                    bit_cast::<usize, f64>((&raw mut inputs as *mut usize).offset(i as isize)),
                ),
            );
        }
        CodeAssembler::goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::bind(m, if_intptr);
        // Init with input[i] values as IntPtrT.
        for i in 0..raw_arguments_count {
            CodeStubAssembler::store_raw_argument::<IntPtrT, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
                m,
                i,
                CodeAssembler::int_ptr_constant(
                    m as *mut CodeAssembler,
                    *(&raw mut inputs as *mut usize).offset(i as isize) as isize,
                ),
            );
        }
        CodeAssembler::goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::bind(m, if_int32);
        // Init with input[i] values as Int32T.
        for i in 0..raw_arguments_count {
            CodeStubAssembler::store_raw_argument::<Int32T, { tnode::MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
                m,
                i,
                CodeAssembler::int32_constant(
                    m as *mut CodeAssembler,
                    *(&raw mut inputs as *mut usize).offset(i as isize) as i32,
                ),
            );
        }
        CodeAssembler::goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::bind(m, unreachable);
        CodeAssembler::unreachable(m as *mut CodeAssembler);
        CodeStubAssembler::bind(m, done);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    for i in 0..raw_arguments_count {
        let _cmp = cmp_ne_impl_usize(
            IsolateData::get_raw_argument::<usize>(Isolate::isolate_data_mut(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize),
        );
        rt::check!(_cmp, v8_fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) != inputs[i]");
    }
    // Check clearing with zeros works.
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::Clear as u32 as f64,
        ),
    )
    .to_handle_checked();
    for i in 0..raw_arguments_count {
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            IsolateData::get_raw_argument::<usize>(Isolate::isolate_data_mut(isolate), i),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == 0");
    }
    // Clear and set values as Float64.
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::Clear as u32 as f64,
        ),
    )
    .to_handle_checked();
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::InputAsFloat64 as u32 as f64,
        ),
    )
    .to_handle_checked();
    for i in 0..raw_arguments_count {
        check_eq_3!(
            IsolateData::get_raw_argument::<usize>(Isolate::isolate_data_mut(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize),
            c"isolate->isolate_data()->GetRawArgument<uint64_t>(i) == inputs[i]"
        );
        let _cmp = cmp_eq_impl_f64(
            IsolateData::get_raw_argument::<f64>(Isolate::isolate_data_mut(isolate), i),
            bit_cast::<usize, f64>((&raw mut inputs as *mut usize).offset(i as isize)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"isolate->isolate_data()->GetRawArgument<double>(i) == base::bit_cast<double>(inputs[i])"
        );
    }
    // Clear and set values as IntPtrT.
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::Clear as u32 as f64,
        ),
    )
    .to_handle_checked();
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::InputAsIntPtr as u32 as f64,
        ),
    )
    .to_handle_checked();
    for i in 0..raw_arguments_count {
        let _cmp = cmp_eq_impl_isize_isize(
            IsolateData::get_raw_argument::<isize>(Isolate::isolate_data_mut(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize) as isize,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"isolate->isolate_data()->GetRawArgument<intptr_t>(i) == static_cast<intptr_t>(inputs[i])"
        );
    }
    // Clear and set values as Int32T.
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::Clear as u32 as f64,
        ),
    )
    .to_handle_checked();
    FunctionTester::call_with_arg1_number(
        ft,
        FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            TestStoreRawArgumentMode::InputAsInt32 as u32 as f64,
        ),
    )
    .to_handle_checked();
    for i in 0..raw_arguments_count {
        check_eq!(
            IsolateData::get_raw_argument::<i32>(Isolate::isolate_data_mut(isolate), i),
            *(&raw mut inputs as *mut usize).offset(i as isize) as i32,
            c"isolate->isolate_data()->GetRawArgument<int32_t>(i) == static_cast<int32_t>(inputs[i])"
        );
    }
}

pub static REGISTER_TEST_STORE_RAW_ARGUMENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_store_raw_argument() {
    CcTest::construct(
        REGISTER_TEST_STORE_RAW_ARGUMENT.p(),
        Some(test_store_raw_argument),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"StoreRawArgument".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn test_number_to_string() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let input = CodeAssembler::parameter_number(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_20_VALUE.p() }),
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_string(CodeStubAssembler::number_to_string_with_bailout(m, input, bailout)),
        );
        CodeStubAssembler::bind(m, bailout);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
        let smi_cache_length_before_addition =
            SmiStringCache::capacity(Factory::smi_string_cache(factory).arrow().arrow());
        let double_cache_length_before_addition =
            DoubleStringCache::capacity(Factory::double_string_cache(factory).arrow().arrow());
        let input = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            *(&raw mut inputs as *mut f64).offset(i as isize),
        ));
        let mut expected = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::number_to_string_with_number(
            factory as *mut FactoryBase<Factory>,
            DirectHandle::<Object>::from_handle(input),
            NumberCacheMode::Both,
        ));
        let mut result =
            DirectHandle::<Object>::from_handle(FunctionTester::call_with_arg1_object(ft, input).to_handle_checked());
        if is_undefined_object(result.deref_object()) {
            // Query may fail if cache was resized, in which case the entry is not
            // added to the cache.
            if is_smi_object(input.deref_object()) {
                let _cmp = cmp_le_impl_u32(smi_cache_length_before_addition, SmiStringCache::MAX_CAPACITY);
                rt::check!(_cmp, v8_fatal, c"smi_cache_length_before_addition <= SmiStringCache::kMaxCapacity");
                let _cmp = cmp_lt_impl_lhs_u32_2(
                    SmiStringCache::INITIAL_SIZE,
                    SmiStringCache::capacity(Factory::smi_string_cache(factory).arrow().arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"SmiStringCache::kInitialSize < factory->smi_string_cache()->capacity()");
            } else {
                let _cmp = cmp_le_impl_u32_2(double_cache_length_before_addition, DoubleStringCache::INITIAL_SIZE);
                rt::check!(_cmp, v8_fatal, c"double_cache_length_before_addition <= DoubleStringCache::kInitialSize");
                let _cmp = cmp_lt_impl_i32_u32(
                    DoubleStringCache::INITIAL_SIZE,
                    DoubleStringCache::capacity(Factory::double_string_cache(factory).arrow().arrow()),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"DoubleStringCache::kInitialSize < factory->double_string_cache()->capacity()"
                );
            }
            expected = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::number_to_string_with_number(
                factory as *mut FactoryBase<Factory>,
                DirectHandle::<Object>::from_handle(input),
                NumberCacheMode::Both,
            ));
            result = DirectHandle::<Object>::from_handle(
                FunctionTester::call_with_arg1_object(ft, input).to_handle_checked(),
            );
        }
        check!(!is_undefined_object(result.deref_object()), c"!IsUndefined(*result)");
        let _cmp = cmp_eq_impl_tagged_object::<String>(expected.deref(), result.deref_object());
        rt::check!(_cmp, v8_fatal, c"*expected == *result");
    }
}

pub static REGISTER_TEST_NUMBER_TO_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_number_to_string() {
    CcTest::construct(
        REGISTER_TEST_NUMBER_TO_STRING.p(),
        Some(test_number_to_string),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberToString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_TO_STRING.p());
}

pub unsafe fn check_to_uint32_result(expected: u32, result: DirectHandle<Object>) {
    let result_int64 = number_to_int64(result.deref_object());
    let result_uint32 = number_to_uint32(result.deref_object());
    let _cmp = cmp_eq_impl_isize_isize(result_uint32 as isize, result_int64);
    rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(result_uint32) == result_int64");
    check_eq_2!(expected, result_uint32, c"expected == result_uint32");
    // Ensure that the result is normalized to a Smi, i.e. a HeapNumber is only
    // returned if the result is not within Smi range.
    let expected_fits_into_intptr = expected as isize <= isize::MAX;
    if expected_fits_into_intptr && Smi::is_valid::<isize>(expected as isize) {
        check!(is_smi_object(result.deref_object()), c"IsSmi(*result)");
    } else {
        check!(is_heap_number(result.deref_object()), c"IsHeapNumber(*result)");
    }
}

pub unsafe fn test_to_uint32() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler);
    let input = CodeAssembler::parameter_object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_90_VALUE.p() }),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_number(CodeStubAssembler::to_uint32(m, context, input)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
        let input_obj =
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                *(&raw mut inputs as *mut f64).offset(i as isize),
            ));
        // Check with Smi input.
        let input_num: Handle<HeapNumber> = if is_smi_object(input_obj.deref_object()) {
            let input_smi = cast::<Handle<Object>, Handle<Smi>, Smi, Object>(input_obj);
            let result = DirectHandle::<Object>::from_handle(
                FunctionTester::call_with_arg1_smi(ft, input_smi).to_handle_checked(),
            );
            check_to_uint32_result(*(&raw mut expectations as *mut u32).offset(i as isize), result);
            FactoryBase::<Factory>::new_heap_number_young(
                factory as *mut FactoryBase<Factory>,
                *(&raw mut inputs as *mut f64).offset(i as isize),
            )
        } else {
            cast::<Handle<Object>, Handle<HeapNumber>, HeapNumber, Object>(input_obj)
        };
        // Check with HeapNumber input.
        check!(is_heap_number_heap_object(input_num.deref().base), c"IsHeapNumber(*input_num)");
        let result = DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_heap_number(ft, input_num).to_handle_checked(),
        );
        check_to_uint32_result(*(&raw mut expectations as *mut u32).offset(i as isize), result);
    }
    // A couple of final cases for ToNumber conversions.
    check_to_uint32_result(
        0,
        DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_undefined(
                ft,
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
            )
            .to_handle_checked(),
        ),
    );
    check_to_uint32_result(
        0,
        DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_null(
                ft,
                FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>),
            )
            .to_handle_checked(),
        ),
    );
    check_to_uint32_result(
        0,
        DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_false(
                ft,
                FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>),
            )
            .to_handle_checked(),
        ),
    );
    check_to_uint32_result(
        1,
        DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_true(
                ft,
                FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
            )
            .to_handle_checked(),
        ),
    );
    check_to_uint32_result(
        42,
        DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_string(
                ft,
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    c"0x2A".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .to_handle_checked(),
        ),
    );
    FunctionTester::check_throws(
        ft,
        Handle::<Object>::from_handle::<Symbol>(FactoryBase::<Factory>::match_symbol::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
    );
}

pub static REGISTER_TEST_TO_UINT32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_to_uint32() {
    CcTest::construct(
        REGISTER_TEST_TO_UINT32.p(),
        Some(test_to_uint32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ToUint32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TO_UINT32.p());
}

pub unsafe fn is_valid_positive_smi_case(isolate: *mut Isolate, value: isize) {
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
            m,
            CodeStubAssembler::is_valid_positive_smi(
                m,
                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, value),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let maybe_handle = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    let expected = SmiTagging::is_valid_smi_isize(value) && value >= 0;
    if expected {
        check!(
            is_true_object(maybe_handle.to_handle_checked().deref_object()),
            c"IsTrue(*maybe_handle.ToHandleChecked())"
        );
    } else {
        check!(
            is_false_object(maybe_handle.to_handle_checked().deref_object()),
            c"IsFalse(*maybe_handle.ToHandleChecked())"
        );
    }
}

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

pub static REGISTER_TEST_IS_VALID_POSITIVE_SMI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_valid_positive_smi() {
    CcTest::construct(
        REGISTER_TEST_IS_VALID_POSITIVE_SMI.p(),
        Some(test_is_valid_positive_smi),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsValidPositiveSmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_VALID_POSITIVE_SMI.p());
}

pub unsafe fn test_convert_and_clamp_relative_index() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let index = CodeAssembler::parameter_number(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_158_VALUE.p() }),
    );
    let length_number = CodeAssembler::parameter_number(
        m as *mut CodeAssembler,
        2,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() }),
    );
    let expected_relative_index = CodeAssembler::parameter_number(
        m as *mut CodeAssembler,
        3,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() }),
    );
    let length = TorqueGeneratedExportedMacrosAssembler::ChangeUintPtrNumberToUintPtr(
        &raw mut (*m).base_torque_generated_exported_macros_assembler,
        length_number,
    );
    let expected = TorqueGeneratedExportedMacrosAssembler::ChangeUintPtrNumberToUintPtr(
        &raw mut (*m).base_torque_generated_exported_macros_assembler,
        expected_relative_index,
    );
    let result = TorqueGeneratedExportedMacrosAssembler::ConvertAndClampRelativeIndex_2(
        &raw mut (*m).base_torque_generated_exported_macros_assembler,
        index,
        length,
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
            m,
            CodeAssembler::word_equal(
                m as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(result),
                TNode::<WordT>::from_t_node_uint_ptr_t(expected),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
    let factory = Isolate::factory(isolate);
    let mut i: usize = 0;
    while i < arraysize!(test_cases) {
        'next: {
            if (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndexStruct).add(i)).length > max_uint_ptr {
                // Test cases where length does not fit into uintptr are not valid, so
                // skip them instead of ifdef'ing the test cases above.
                break 'next;
            }
            let index =
                Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
                    factory as *mut FactoryBase<Factory>,
                    (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndexStruct).add(i)).index,
                ));
            let length =
                Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
                    factory as *mut FactoryBase<Factory>,
                    (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndexStruct).add(i)).length,
                ));
            let expected =
                Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
                    factory as *mut FactoryBase<Factory>,
                    (*(&raw mut test_cases as *mut TestConvertAndClampRelativeIndexStruct).add(i)).expected_result,
                ));
            FunctionTester::check_true_with_c(ft, index, length, expected);
        }
        i += 1;
    }
}

pub static REGISTER_TEST_CONVERT_AND_CLAMP_RELATIVE_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_convert_and_clamp_relative_index() {
    CcTest::construct(
        REGISTER_TEST_CONVERT_AND_CLAMP_RELATIVE_INDEX.p(),
        Some(test_convert_and_clamp_relative_index),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ConvertAndClampRelativeIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn test_fixed_array_access_smi_index() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let array = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
        AllocationHint::new(),
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        array.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        4,
        Smi::from_int(733),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        CodeStubAssembler::load_fixed_array_element_t_node::<Smi>(
            m,
            CodeAssembler::heap_constant_no_hole::<FixedArray>(m as *mut CodeAssembler, array),
            CodeStubAssembler::smi_tag(m, CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 4)),
            0,
            CheckBounds::Always,
        ),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    check_eq!(
        733,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.to_handle_checked().deref_object()).value(),
        c"733 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

pub static REGISTER_TEST_FIXED_ARRAY_ACCESS_SMI_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fixed_array_access_smi_index() {
    CcTest::construct(
        REGISTER_TEST_FIXED_ARRAY_ACCESS_SMI_INDEX.p(),
        Some(test_fixed_array_access_smi_index),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"FixedArrayAccessSmiIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FIXED_ARRAY_ACCESS_SMI_INDEX.p());
}

pub unsafe fn test_load_heap_number_value() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let number =
        FactoryBase::<Factory>::new_heap_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1234.0);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
            m,
            CodeAssembler::signed(
                m as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::change_float64_to_uint32(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::load_heap_number_value(
                        m,
                        TNode::<HeapObject>::from_t_node_heap_number(
                            CodeAssembler::heap_constant_no_hole::<HeapNumber>(m as *mut CodeAssembler, number),
                        ),
                    ),
                )),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    check_eq!(
        1234,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.to_handle_checked().deref_object()).value(),
        c"1234 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

pub static REGISTER_TEST_LOAD_HEAP_NUMBER_VALUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_load_heap_number_value() {
    CcTest::construct(
        REGISTER_TEST_LOAD_HEAP_NUMBER_VALUE.p(),
        Some(test_load_heap_number_value),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"LoadHeapNumberValue".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOAD_HEAP_NUMBER_VALUE.p());
}

pub unsafe fn test_load_instance_type() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let undefined = Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
            m,
            TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_instance_type(
                m,
                CodeAssembler::heap_constant_no_hole_heap_object(m as *mut CodeAssembler, undefined),
            )),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    let _cmp = cmp_eq_impl_13::<InstanceType, i32>(
        instance_types::ODDBALL_TYPE,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.to_handle_checked().deref_object()).value(),
    );
    rt::check!(_cmp, v8_fatal, c"InstanceType::ODDBALL_TYPE == Cast<Smi>(*result.ToHandleChecked()).value()");
}

pub static REGISTER_TEST_LOAD_INSTANCE_TYPE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_load_instance_type() {
    CcTest::construct(
        REGISTER_TEST_LOAD_INSTANCE_TYPE.p(),
        Some(test_load_instance_type),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"LoadInstanceType".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOAD_INSTANCE_TYPE.p());
}

pub unsafe fn test_decode_word_from_word32() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
            m,
            CodeAssembler::signed_word_t(
                m as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                    u32,
                    3,
                    3,
                    u32,
                    { BIT_FIELD_SHIFT_3 },
                    { BitFieldU32_3_3::MASK_U32 },
                >(
                    m,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(m as *mut CodeAssembler, 0x2F)),
                )),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    // value  = 00101111
    // mask   = 00111000
    // result = 101
    check_eq!(
        5,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.to_handle_checked().deref_object()).value(),
        c"5 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

pub static REGISTER_TEST_DECODE_WORD_FROM_WORD32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_decode_word_from_word32() {
    CcTest::construct(
        REGISTER_TEST_DECODE_WORD_FROM_WORD32.p(),
        Some(test_decode_word_from_word32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DecodeWordFromWord32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DECODE_WORD_FROM_WORD32.p());
}

pub unsafe fn test_js_function() {
    let num_params: i32 = 2; // left, right.
    let isolate = CcTest::init_isolate_once();
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
            m,
            CodeAssembler::int32_add(
                m as *mut CodeAssembler,
                CodeStubAssembler::smi_to_int32(
                    m,
                    CodeAssembler::parameter::<Smi>(
                        m as *mut CodeAssembler,
                        1,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_131_VALUE.p() }),
                    ),
                ),
                CodeStubAssembler::smi_to_int32(
                    m,
                    CodeAssembler::parameter::<Smi>(
                        m as *mut CodeAssembler,
                        2,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_126_VALUE.p() }),
                    ),
                ),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call_with_arg1_smi_smi(
        ft,
        handle::<TaggedSmi, Smi>(Smi::from_int(23), isolate),
        handle::<TaggedSmi, Smi>(Smi::from_int(34), isolate),
    ));
    check_eq!(
        57,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.to_handle_checked().deref_object()).value(),
        c"57 == Cast<Smi>(*result.ToHandleChecked()).value()"
    );
}

pub static REGISTER_TEST_JS_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_function() {
    CcTest::construct(
        REGISTER_TEST_JS_FUNCTION.p(),
        Some(test_js_function),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"JSFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_FUNCTION.p());
}

pub unsafe fn test_compute_integer_hash() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
            m,
            CodeAssembler::unchecked_cast_t_node::<Word32T, Int32T>(
                m as *mut CodeAssembler,
                CodeStubAssembler::compute_seeded_hash(
                    m,
                    CodeStubAssembler::smi_untag(
                        m,
                        CodeAssembler::parameter::<Smi>(
                            m as *mut CodeAssembler,
                            1,
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() }),
                        ),
                    ),
                ),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for _ in 0..1024i32 {
        let k = RandomNumberGenerator::next_int_with_max(rand_gen, Smi::MAX_VALUE);
        let key = Handle::<Smi>::with_object_smi(Smi::from_int(k), isolate);
        let result =
            DirectHandle::<Object>::from_handle(FunctionTester::call_with_arg1_smi(ft, key).to_handle_checked());
        let hash = compute_seeded_hash(k as u32, HashSeed::from_isolate(isolate).seed());
        let expected = Smi::from_int(hash as i32);
        let _cmp = cmp_eq_impl_smi_smi(expected, cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()));
        rt::check!(_cmp, v8_fatal, c"expected == Cast<Smi>(*result)");
    }
}

pub static REGISTER_TEST_COMPUTE_INTEGER_HASH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_compute_integer_hash() {
    CcTest::construct(
        REGISTER_TEST_COMPUTE_INTEGER_HASH.p(),
        Some(test_compute_integer_hash),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ComputeIntegerHash".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COMPUTE_INTEGER_HASH.p());
}

pub unsafe fn test_to_string() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_string(TorqueGeneratedExportedMacrosAssembler::ToStringImpl(
            &raw mut (*m).base_torque_generated_exported_macros_assembler,
            CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler),
            CodeAssembler::parameter_js_any(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_61_VALUE.p() }),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let test_cases = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let smi_test = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    <TaggedArrayBase<FixedArray, Object>>::set(
        smi_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Smi::from_int(42),
    );
    let mut str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"42".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        smi_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        test_cases.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        TaggedObject::from_tagged_impl(smi_test.deref().base.base),
        DEFAULT_MODE,
    );
    let number_test = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let num = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        3.14,
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        number_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        TaggedObject::from_tagged_impl(num.deref().base.base),
        DEFAULT_MODE,
    );
    str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"3.14".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        number_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        test_cases.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        TaggedObject::from_tagged_impl(number_test.deref().base.base),
        DEFAULT_MODE,
    );
    let string_test = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"test".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        string_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        string_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        test_cases.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        2,
        TaggedObject::from_tagged_impl(string_test.deref().base.base),
        DEFAULT_MODE,
    );
    let oddball_test = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        oddball_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        DEFAULT_MODE,
    );
    str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"undefined".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        oddball_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        test_cases.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        3,
        TaggedObject::from_tagged_impl(oddball_test.deref().base.base),
        DEFAULT_MODE,
    );
    let tostring_test = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let js_array_storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    <TaggedArrayBase<FixedArray, Object>>::set(
        js_array_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        Smi::from_int(1),
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        js_array_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(2),
    );
    let js_array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        Isolate::factory(isolate),
        2,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    JSArray::set_content(
        isolate,
        js_array,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(js_array_storage),
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        tostring_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        TaggedObject::from_tagged_impl(js_array.deref().base.base),
        DEFAULT_MODE,
    );
    str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"1,2".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        tostring_test.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        test_cases.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        4,
        TaggedObject::from_tagged_impl(tostring_test.deref().base.base),
        DEFAULT_MODE,
    );
    for i in 0..5i32 {
        let test = DirectHandle::<FixedArray>::with_object(
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                test_cases.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i as u32,
            )),
            isolate,
        );
        let obj = Handle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                test.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            isolate,
        );
        let expected = DirectHandle::<String>::with_object(
            cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                test.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                1,
            )),
            isolate,
        );
        let result =
            DirectHandle::<Object>::from_handle(FunctionTester::call_with_arg1_object(ft, obj).to_handle_checked());
        check!(is_string(result.deref_object()), c"IsString(*result)");
        check!(
            String::equals_isolate(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(result),
                expected
            ),
            c"String::Equals(isolate, Cast<String>(result), expected)"
        );
    }
}

pub static REGISTER_TEST_TO_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_to_string() {
    CcTest::construct(
        REGISTER_TEST_TO_STRING.p(),
        Some(test_to_string),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ToString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TO_STRING.p());
}

pub unsafe fn test_try_to_name() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let key = CodeAssembler::parameter_object(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_89_VALUE.p() }),
        );
        let expected_result = CodeAssembler::unchecked_parameter::<UnionHeapObject>(m as *mut CodeAssembler, 2);
        let expected_arg = CodeAssembler::parameter_object(
            m as *mut CodeAssembler,
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_34_VALUE.p() }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_keyisindex = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_keyisunique =
                CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bailout = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(m as *mut CodeAssembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(m as *mut CodeAssembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_expected = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(m as *mut CodeAssembler)
            );
            CodeStubAssembler::try_to_name(
                m,
                key,
                if_keyisindex,
                var_index,
                if_keyisunique,
                var_unique,
                if_bailout,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            );
            CodeStubAssembler::bind(m, if_keyisindex);
            CodeAssembler::goto_if_not(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    m,
                    TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                    TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                        m as *mut CodeAssembler,
                        Smi::from_int(TestTryToNameResult::KeyIsIndex as i32),
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_44_VALUE.p() }),
                )),
                failed,
                GotoHint::None,
            );
            rt::object!(
                if_expectedissmi =
                    CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_expectedisheapnumber =
                    CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_result =
                    CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::branch_integral_t(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    m,
                    TNode::<UnionHeapObject>::from_t_node_object(expected_arg),
                )),
                if_expectedissmi,
                if_expectedisheapnumber,
                BranchHint::None,
            );
            CodeStubAssembler::bind(m, if_expectedissmi);
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_expected,
                CodeStubAssembler::smi_untag(
                    m,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::goto(m as *mut CodeAssembler, check_result);
            CodeStubAssembler::bind(m, if_expectedisheapnumber);
            let value = CodeStubAssembler::load_heap_number_value(
                m,
                <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    m as *mut CodeAssembler,
                    expected_arg,
                    rt::EMPTY.as_ptr(),
                )),
            );
            // We know this to be safe as all expected values are in intptr
            // range.
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_expected,
                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                    m as *mut CodeAssembler,
                    CodeAssembler::change_float64_to_uint_ptr(m as *mut CodeAssembler, value),
                ),
            );
            CodeAssembler::goto(m as *mut CodeAssembler, check_result);
            CodeStubAssembler::bind(m, check_result);
            CodeAssembler::branch_integral_t(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    m as *mut CodeAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_expected)),
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_index)),
                )),
                passed,
                failed,
                BranchHint::None,
            );
            CodeStubAssembler::bind(m, if_keyisunique);
            CodeAssembler::goto_if_not(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    m,
                    TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                    TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                        m as *mut CodeAssembler,
                        Smi::from_int(TestTryToNameResult::KeyIsUnique as i32),
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_66_VALUE.p() }),
                )),
                failed,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                m as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    m,
                    TNode::<UnionObject>::from_t_node_object(expected_arg),
                    TNode::<UnionObject>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() }),
                )),
                passed,
                failed,
                BranchHint::None,
            );
        }
        CodeStubAssembler::bind(m, if_bailout);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryToNameResult::Bailout as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_64_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, passed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::bind(m, failed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, false)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
    FunctionTester::check_true_with_c(ft, key, expect_index, key);
    // try_to_name(<positive smi>) => if_keyisindex: smi value.
    let key = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    FunctionTester::check_true_with_c(ft, key, expect_index, key);
    // try_to_name(<negative smi>) => if_keyisindex: smi value.
    // A subsequent bounds check needs to take care of this case.
    let key = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(-1).base), isolate);
    FunctionTester::check_true_with_c(ft, key, expect_index, key);
    // try_to_name(<heap number with int value>) => if_keyisindex: number.
    let key = Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        153.0,
    ));
    let index = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    FunctionTester::check_true_with_c(ft, key, expect_index, index);
    // try_to_name(<true>) => if_keyisunique: "true".
    let key = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    ));
    let unique = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"true".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    FunctionTester::check_true_with_c(ft, key, expect_unique, unique);
    // try_to_name(<false>) => if_keyisunique: "false".
    let key = Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    ));
    let unique = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"false".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ));
    FunctionTester::check_true_with_c(ft, key, expect_unique, unique);
    // try_to_name(<null>) => if_keyisunique: "null".
    let key = Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    ));
    let unique = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"null".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    FunctionTester::check_true_with_c(ft, key, expect_unique, unique);
    // try_to_name(<undefined>) => if_keyisunique: "undefined".
    let key = Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>));
    let unique = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"undefined".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::check_true_with_c(ft, key, expect_unique, unique);
    // try_to_name(<symbol>) => if_keyisunique: <symbol>.
    let key =
        Handle::<Object>::from_handle::<Symbol>(Factory::new_symbol(Isolate::factory(isolate), AllocationType::Old));
    FunctionTester::check_true_with_c(ft, key, expect_unique, key);
    // try_to_name(<internalized string>) => if_keyisunique: <internalized string>
    let key = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"test".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ));
    FunctionTester::check_true_with_c(ft, key, expect_unique, key);
    // try_to_name(<internalized number string>) => if_keyisindex: number.
    let key = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"153".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ));
    let index = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    FunctionTester::check_true_with_c(ft, key, expect_index, index);
    // try_to_name(<internalized uncacheable number string greater than
    // array index but less than MAX_SAFE_INTEGER>) => 32-bit platforms
    // take the if_keyisunique path, 64-bit platforms bail out because they
    // let the runtime handle the string-to-size_t parsing.
    let key = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"4294967296".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::check_true(ft, key, expect_bailout);
    // try_to_name(<internalized uncacheable number string greater than
    // INT_MAX but less than array index>) => bailout.
    let key = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"4294967294".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::check_true(ft, key, expect_bailout);
    // try_to_name(<internalized uncacheable number string less than
    // INT_MAX>) => bailout
    let key = Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"2147483647".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ));
    FunctionTester::check_true(ft, key, expect_bailout);
    // try_to_name(<non-internalized number string>) => if_keyisindex: number.
    let key = FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"153".as_ptr(),
        AllocationType::Young,
    );
    let mut dummy: u32 = 0;
    check!(String::as_array_index(key.arrow().arrow(), &raw mut dummy), c"key->AsArrayIndex(&dummy)");
    check!(Name::has_hash_code(key.arrow().arrow() as *const Name), c"key->HasHashCode()");
    check!(!is_internalized_string_heap_object(key.deref().base), c"!IsInternalizedString(*key)");
    let index = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<String>(key), expect_index, index);
    // try_to_name(<number string without cached index>) => is_keyisindex: number.
    let key = FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"153".as_ptr(),
        AllocationType::Young,
    );
    check!(!Name::has_hash_code(key.arrow().arrow() as *const Name), c"!key->HasHashCode()");
    FunctionTester::check_true(ft, Handle::<Object>::from_handle::<String>(key), expect_bailout);
    // try_to_name(<non-internalized string>) => bailout.
    let key = Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"test".as_ptr(),
        AllocationType::Young,
    ));
    FunctionTester::check_true(ft, key, expect_bailout);
    // try_to_name(<thin string>) => internalized version.
    let s = FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"foo".as_ptr(),
        AllocationType::Young,
    );
    let internalized = Factory::internalize_string_string(Isolate::factory(isolate), s);
    FunctionTester::check_true_with_c(
        ft,
        Handle::<Object>::from_handle::<String>(s),
        expect_unique,
        Handle::<Object>::from_handle::<String>(internalized),
    );
    // try_to_name(<thin two-byte string>) => internalized version.
    let mut array1: [u16; 3] = [2001, 2002, 2003];
    let s = Factory::new_string_from_two_byte(
        Isolate::factory(isolate),
        array_vector::<u16, 3>(&raw mut array1).to_u16_vector(),
        AllocationType::Young,
    )
    .to_handle_checked();
    let internalized = Factory::internalize_string_string(Isolate::factory(isolate), s);
    FunctionTester::check_true_with_c(
        ft,
        Handle::<Object>::from_handle::<String>(s),
        expect_unique,
        Handle::<Object>::from_handle::<String>(internalized),
    );
}

pub static REGISTER_TEST_TRY_TO_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_try_to_name() {
    CcTest::construct(
        REGISTER_TEST_TRY_TO_NAME.p(),
        Some(test_try_to_name),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryToName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn test_entry_to_index<Dictionary: Copy, const N: i32, const M: i32, const K: u32, T: Copy>()
where
    Dictionary: TestEntryToIndexValue,
    HashTable<Dictionary, T>: EntryToIndex,
{
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let mut entry = CodeStubAssembler::smi_untag(
        m,
        CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: <Dictionary as TestEntryToIndexValue>::value().p() }),
        ),
    );
    let result = CodeStubAssembler::entry_to_index::<N, M>(m, entry);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, result)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    // Test a wide range of entries but staying linear in the first 100 entries.
    let mut entry: u32 = 0;
    while entry < K {
        let result = DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(entry as i32), isolate))
                .to_handle_checked(),
        );
        check_eq!(
            <HashTable<Dictionary, T> as EntryToIndex>::entry_to_index(InternalIndex::new(entry as usize)),
            Smi::to_int(result.deref_object()),
            c"Dictionary::EntryToIndex(InternalIndex(entry)) == Smi::ToInt(*result)"
        );
        entry = rt::f64_to_u32(entry as f64 * 1.01 + 1.0);
    }
}

pub unsafe fn test_name_dictionary_entry_to_index() {
    test_entry_to_index::<
        NameDictionary,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { MAX_CAPACITY },
        NameDictionaryShape,
    >();
}

pub static REGISTER_TEST_NAME_DICTIONARY_ENTRY_TO_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_name_dictionary_entry_to_index() {
    CcTest::construct(
        REGISTER_TEST_NAME_DICTIONARY_ENTRY_TO_INDEX.p(),
        Some(test_name_dictionary_entry_to_index),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NameDictionaryEntryToIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAME_DICTIONARY_ENTRY_TO_INDEX.p());
}

pub unsafe fn test_global_dictionary_entry_to_index() {
    test_entry_to_index::<
        GlobalDictionary,
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
        { MAX_CAPACITY_2 },
        GlobalDictionaryShape,
    >();
}

pub static REGISTER_TEST_GLOBAL_DICTIONARY_ENTRY_TO_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_dictionary_entry_to_index() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_DICTIONARY_ENTRY_TO_INDEX.p(),
        Some(test_global_dictionary_entry_to_index),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"GlobalDictionaryEntryToIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_DICTIONARY_ENTRY_TO_INDEX.p());
}

pub unsafe fn test_name_dictionary_lookup<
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
    Y: Copy,
>()
where
    CodeAssembler: Parameter_2<Dictionary>,
    Dictionary: TestNameDictionaryLookupValue_5
        + TestNameDictionaryLookupValue_6
        + TestNameDictionaryLookupValue_2
        + TestNameDictionaryLookupValue_4
        + NameDictionaryLookupValue_3
        + NameDictionaryLookupValue
        + NameDictionaryLookupValue_4
        + NameDictionaryLookupValue_2
        + NameDictionaryLookupValue_5
        + TestNameDictionaryLookupValue
        + TestNameDictionaryLookupValue_3,
    TNode<FixedArray>: New<TNode<Dictionary>, Dictionary>,
    CodeStubAssembler: LoadName<Dictionary>,
    T: Make_2<Isolate, Dictionary, L>,
    HashTable<Dictionary, U>: EntryToIndex + TryNew<Isolate, Dictionary, Factory> + Rehash<Dictionary> + FirstProbe,
    V: Unwrap,
    dictionary::Dictionary<Dictionary, U>: DetailsAt,
    W: DetailsAtPut<Dictionary, X, N2, N2_2, N2_3>,
    BaseNameDictionary<Dictionary, U>: AddNoUpdateNextEnumerationIndex<Isolate, Handle<Dictionary>>,
    Y: IsMatch<DirectHandle<Name>>,
{
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 4;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let mut dictionary = <CodeAssembler as Parameter_2<Dictionary>>::parameter(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_5>::value().p(),
            }),
        );
        let unique_name = CodeAssembler::parameter_name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_6>::value().p(),
            }),
        );
        let expected_result = CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            3,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_2>::value().p(),
            }),
        );
        let expected_arg = CodeAssembler::parameter_object(
            m as *mut CodeAssembler,
            4,
            SourceLocation::current(source_location {
                __ptr: <Dictionary as TestNameDictionaryLookupValue_4>::value().p(),
            }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m as *mut CodeAssembler)
        );
        CodeStubAssembler::name_dictionary_lookup::<Dictionary, N, M, K>(
            m,
            dictionary,
            unique_name,
            if_found,
            var_name_index,
            if_not_found,
            LookupMode::FindExisting,
        );
        CodeStubAssembler::bind(m, if_found);
        CodeAssembler::goto_if_not(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_smi(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestNameDictionaryLookupResult::Found as i32),
                )),
                SourceLocation::current(source_location {
                    __ptr: <Dictionary as TestNameDictionaryLookupValue>::value().p(),
                }),
            )),
            failed,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                m as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                    m,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index)),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_smi(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestNameDictionaryLookupResult::NotFound as i32),
                )),
                SourceLocation::current(source_location {
                    __ptr: <Dictionary as TestNameDictionaryLookupValue_3>::value().p(),
                }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, passed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::bind(m, failed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, false)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let expect_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestNameDictionaryLookupResult::Found as i32).base),
        isolate,
    );
    let expect_not_found = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(TestNameDictionaryLookupResult::NotFound as i32).base),
        isolate,
    );
    let mut dictionary = <T as Make_2<Isolate, Dictionary, L>>::make(
        isolate,
        40,
        AllocationType::Young,
        MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
    );
    let fake_details = PropertyDetails::empty(PropertyCellType::NoCell);
    let factory = Isolate::factory(isolate);
    let mut keys: [Handle<Name>; 9] = [
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"0".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"42".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-153".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"0.0".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"4.2".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"name".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
    ];
    let mut i: usize = 0;
    while i < arraysize!(keys) {
        let value = DirectHandle::<Object>::from_handle_property_cell(Factory::new_property_cell(
            factory,
            DirectHandle::<Name>::from_handle(*(&raw mut keys as *mut Handle<Name>).add(i)),
            fake_details,
            DirectHandle::<Object>::from_handle_name(*(&raw mut keys as *mut Handle<Name>).add(i)),
            AllocationType::Old,
        ));
        dictionary = BaseNameDictionary::<Dictionary, U>::add_handle::<V, W, X, N2, N2_2, N2_3>(
            isolate,
            dictionary,
            DirectHandle::<Name>::from_handle(*(&raw mut keys as *mut Handle<Name>).add(i)),
            value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .to_handle_checked();
        i += 1;
    }
    let mut i: usize = 0;
    while i < arraysize!(keys) {
        let entry = HashTable::<Dictionary, U>::find_entry::<DirectHandle<Name>, K, Y, BaseNameDictionaryShape>(
            dictionary.arrow().arrow() as *mut HashTable<Dictionary, U>,
            isolate,
            DirectHandle::<Name>::from_handle(*(&raw mut keys as *mut Handle<Name>).add(i)),
        );
        let name_index = <HashTable<Dictionary, U> as EntryToIndex>::entry_to_index(entry) + ENTRY_KEY_INDEX;
        check!(entry.is_found(), c"entry.is_found()");
        let expected_name_index = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(name_index).base),
            isolate,
        );
        FunctionTester::check_true_with_c_and_d(
            ft,
            Handle::<Object>::from_handle::<Dictionary>(dictionary),
            Handle::<Object>::from_handle::<Name>(*(&raw mut keys as *mut Handle<Name>).add(i)),
            expect_found,
            expected_name_index,
        );
        i += 1;
    }
    let mut non_existing_keys: [Handle<Name>; 9] = [
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"1".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"-42".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"153".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-1.0".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"1.3".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"boom".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
    ];
    let mut i: usize = 0;
    while i < arraysize!(non_existing_keys) {
        let entry = HashTable::<Dictionary, U>::find_entry::<DirectHandle<Name>, K, Y, BaseNameDictionaryShape>(
            dictionary.arrow().arrow() as *mut HashTable<Dictionary, U>,
            isolate,
            DirectHandle::<Name>::from_handle(*(&raw mut non_existing_keys as *mut Handle<Name>).add(i)),
        );
        check!(entry.is_not_found(), c"entry.is_not_found()");
        FunctionTester::check_true_with_c(
            ft,
            Handle::<Object>::from_handle::<Dictionary>(dictionary),
            Handle::<Object>::from_handle::<Name>(*(&raw mut non_existing_keys as *mut Handle<Name>).add(i)),
            expect_not_found,
        );
        i += 1;
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestNameDictionaryLookupResult {
    Found,
    NotFound,
}

pub unsafe fn compiler_test_name_dictionary_lookup() {
    test_name_dictionary_lookup::<
        NameDictionary,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        NameDictionary,
        0,
        NameDictionaryShape,
        BaseShape<DirectHandle<Name>>,
        BaseDictionaryShape<DirectHandle<Name>>,
        NameDictionaryShape,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionary::ENTRY_DETAILS_INDEX },
        BaseNameDictionaryShape,
    >();
}

pub static REGISTER_TEST_NAME_DICTIONARY_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_name_dictionary_lookup() {
    CcTest::construct(
        REGISTER_TEST_NAME_DICTIONARY_LOOKUP.p(),
        Some(compiler_test_name_dictionary_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NameDictionaryLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAME_DICTIONARY_LOOKUP.p());
}

pub unsafe fn test_global_dictionary_lookup() {
    test_name_dictionary_lookup::<
        GlobalDictionary,
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
        { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
        { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX },
        GlobalDictionaryShape,
        GlobalDictionaryShape,
        GlobalDictionaryShape,
        (),
        0,
        0,
        0,
        GlobalDictionaryShape,
    >();
}

pub static REGISTER_TEST_GLOBAL_DICTIONARY_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_dictionary_lookup() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_DICTIONARY_LOOKUP.p(),
        Some(test_global_dictionary_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"GlobalDictionaryLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_DICTIONARY_LOOKUP.p());
}

pub unsafe fn test_number_dictionary_lookup() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 4;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let mut dictionary = CodeAssembler::parameter_number_dictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_25_VALUE.p() }),
        );
        let key = CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_149_VALUE.p() }),
            ),
        );
        let expected_result = CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_70_VALUE.p() }),
        );
        let expected_arg = CodeAssembler::parameter_object(
            m as *mut CodeAssembler,
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_15_VALUE.p() }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m as *mut CodeAssembler)
        );
        CodeStubAssembler::number_dictionary_lookup(m, dictionary, key, if_found, var_entry, if_not_found);
        CodeStubAssembler::bind(m, if_found);
        CodeAssembler::goto_if_not(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_smi(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestNumberDictionaryLookupResult::Found as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() }),
            )),
            failed,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                m as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                    m,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        m as *mut CodeAssembler,
                        expected_arg,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry)),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_smi(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestNumberDictionaryLookupResult::NotFound as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_84_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, passed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::bind(m, failed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, false)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
    let fake_value =
        DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(42).base), isolate);
    let fake_details = PropertyDetails::empty(PropertyCellType::NoCell);
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    for i in 0..keys_count {
        let random_key = RandomNumberGenerator::next_int_with_max(rand_gen, Smi::MAX_VALUE);
        *(keys as *mut u32).offset(i as isize) = random_key as u32;
        if HashTable::<NumberDictionary, NumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            dictionary.arrow().arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            *(keys as *mut u32).offset(i as isize),
        )
        .is_found()
        {
            continue;
        }
        dictionary = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
            u32,
            NumberDictionaryBaseShape,
            { NumberDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >(
            isolate,
            dictionary,
            *(keys as *mut u32).offset(i as isize),
            fake_value,
            fake_details,
            std::ptr::null_mut::<InternalIndex>(),
        );
    }
    // Now try querying existing keys.
    for i in 0..keys_count {
        let entry = HashTable::<NumberDictionary, NumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            dictionary.arrow().arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            *(keys as *mut u32).offset(i as isize),
        );
        check!(entry.is_found(), c"entry.is_found()");
        let key = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(*(keys as *mut u32).offset(i as isize) as i32).base),
            isolate,
        );
        let expected_entry = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(entry.as_int()).base),
            isolate,
        );
        FunctionTester::check_true_with_c_and_d(
            ft,
            Handle::<Object>::from_handle::<NumberDictionary>(dictionary),
            key,
            expect_found,
            expected_entry,
        );
    }
    // Now try querying random keys which do not exist in the dictionary.
    let mut i: i32 = 0;
    while i < keys_count {
        let random_key = RandomNumberGenerator::next_int_with_max(rand_gen, Smi::MAX_VALUE);
        let entry = HashTable::<NumberDictionary, NumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            dictionary.arrow().arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            random_key as u32,
        );
        if entry.is_found() {
            continue;
        }
        i += 1;
        let key = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(random_key).base),
            isolate,
        );
        FunctionTester::check_true_with_c(
            ft,
            Handle::<Object>::from_handle::<NumberDictionary>(dictionary),
            key,
            expect_not_found,
        );
    }
}

pub static REGISTER_TEST_NUMBER_DICTIONARY_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_number_dictionary_lookup() {
    CcTest::construct(
        REGISTER_TEST_NUMBER_DICTIONARY_LOOKUP.p(),
        Some(test_number_dictionary_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberDictionaryLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn test_transition_lookup() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 4;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::temp!(t, TempAssembler);
        TempAssembler::construct(t.p(), CodeAssemblerTester::state(asm_tester));
        TempAssembler::generate(t.live());
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
    let root_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    rt::local!(keys, [Handle<Name>; 300]);
    rt::construct_array(keys as *mut Handle<Name>, rt::len(keys), |e_2| *e_2 = Handle::<Name>::new());
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    let factory = Isolate::factory(isolate);
    let any = FieldType::any_with_isolate(isolate);
    for i in 0..keys_count {
        let name: Handle<Name> = if i % 30 == 0 {
            Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old))
        } else if i % 10 == 0 {
            Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old))
        } else {
            let random_key = RandomNumberGenerator::next_int_with_max(rand_gen, Smi::MAX_VALUE);
            Handle::<Name>::from_handle::<String>(CcTest::make_name(c"p".as_ptr(), random_key))
        };
        *(keys as *mut Handle<Name>).offset(i as isize) = name;
        let is_private = Name::is_any_private(name.arrow().arrow());
        let base_attributes: PropertyAttributes = if is_private { DONT_ENUM } else { NONE };
        // Ensure that all the combinations of cases are covered:
        // 1) there is a "base" attributes transition
        // 2) there are other non-base attributes transitions
        if (i & 1) == 0 {
            check!(!Map::copy_with_field(isolate, root_map, DirectHandle::<Name>::from_handle(name), any, base_attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::INSERT_TRANSITION).base.is_null(), c"!Map::CopyWithField(isolate, root_map, name, any, base_attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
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
                check!(!Map::copy_with_field(isolate, root_map, DirectHandle::<Name>::from_handle(name), any, attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::INSERT_TRANSITION).base.is_null(), c"!Map::CopyWithField(isolate, root_map, name, any, attributes, PropertyConstness::kMutable, Representation::Tagged(), INSERT_TRANSITION) .is_null()");
            }
        }
    }
    check!(
        is_transition_array(
            Map::raw_transitions(root_map.arrow().arrow().arrow()).base.get_heap_object_assume_strong()
        ),
        c"IsTransitionArray( root_map->raw_transitions().GetHeapObjectAssumeStrong())"
    );
    let transitions = Handle::<TransitionArray>::with_object(
        cast::<TaggedHeapObject, Tagged<TransitionArray>, TransitionArray, HeapObject>(
            Map::raw_transitions(root_map.arrow().arrow().arrow()).base.get_heap_object_assume_strong(),
        ),
        isolate,
    );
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
        let name = *(keys as *mut Handle<Name>).offset(i as isize);
        let transition_number = TransitionArray::search_name_for_testing(
            transitions.arrow().arrow(),
            name.deref(),
            std::ptr::null_mut::<i32>(),
        );
        if transition_number != TransitionArray::NOT_FOUND {
            let expected_value = Handle::<Smi>::with_object_smi(
                Smi::from_int(TransitionArray::to_key_index(transition_number)),
                isolate,
            );
            FunctionTester::check_true_with_c_and_d(
                ft,
                Handle::<Object>::from_handle::<TransitionArray>(transitions),
                Handle::<Object>::from_handle::<Name>(name),
                expect_found,
                Handle::<Object>::from_handle::<Smi>(expected_value),
            );
            positive_lookup_tested = true;
        } else {
            FunctionTester::check_true_with_c(
                ft,
                Handle::<Object>::from_handle::<TransitionArray>(transitions),
                Handle::<Object>::from_handle::<Name>(name),
                expect_not_found,
            );
            negative_lookup_tested = true;
        }
    }
    check!(positive_lookup_tested, c"positive_lookup_tested");
    check!(negative_lookup_tested, c"negative_lookup_tested");
}

pub static REGISTER_TEST_TRANSITION_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_transition_lookup() {
    CcTest::construct(
        REGISTER_TEST_TRANSITION_LOOKUP.p(),
        Some(test_transition_lookup),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TransitionLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempAssembler {
    pub base: CodeStubAssembler,
}

impl TempAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) {
        let transitions = CodeAssembler::parameter_transition_array(
            &raw mut (*this).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_name(
            &raw mut (*this).base.base_code_assembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() }),
        );
        let expected_result = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() }),
        );
        let expected_arg = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_54_VALUE.p() }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_transition_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeStubAssembler::transition_lookup(
            this as *mut CodeStubAssembler,
            name,
            transitions,
            if_found,
            var_transition_index,
            if_not_found,
        );
        bind!(this, if_found);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_smi(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_test_transition_lookup_result(
                    &raw mut (*this).base.base_code_assembler,
                    TestTransitionLookupResult::Found,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_104_VALUE.p() }),
            )),
            failed,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(expected_arg),
                TNode::<UnionObject>::from_t_node_smi(CodeStubAssembler::smi_tag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_transition_index),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_143_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        bind!(this, if_not_found);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_smi(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_test_transition_lookup_result(
                    &raw mut (*this).base.base_code_assembler,
                    TestTransitionLookupResult::NotFound,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        bind!(this, passed);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(
                &raw mut (*this).base.base_code_assembler,
                true,
            )),
        );
        bind!(this, failed);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(
                &raw mut (*this).base.base_code_assembler,
                false,
            )),
        );
    }
}

impl rt::Destroy for TempAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TempAssembler) { TempAssembler::destroy(this) }
}

pub unsafe fn add_properties(object: DirectHandle<JSObject>, names: *mut Handle<Name>, count: usize) {
    let isolate = Isolate::Current();
    for i in 0..count {
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42usize.wrapping_add(i) as i32).base),
            isolate,
        );
        JSObject::add_property(isolate, object, DirectHandle::<Name>::from_handle(*names.add(i)), value, NONE);
    }
}

pub unsafe fn create_accessor_pair(
    ft: *mut FunctionTester,
    getter_body: *const i8,
    setter_body: *const i8,
) -> Handle<AccessorPair> {
    let pair = FactoryBase::<Factory>::new_accessor_pair(Isolate::factory((*ft).isolate) as *mut FactoryBase<Factory>);
    if !getter_body.is_null() {
        AccessorPair::set_getter(
            pair.arrow().arrow(),
            TaggedObject::from_tagged_impl(FunctionTester::new_function(ft, getter_body).deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if !setter_body.is_null() {
        AccessorPair::set_setter(
            pair.arrow().arrow(),
            TaggedObject::from_tagged_impl(FunctionTester::new_function(ft, setter_body).deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

pub unsafe fn add_properties_with_values(
    object: DirectHandle<JSObject>,
    names: *mut Handle<Name>,
    names_count: usize,
    values: *mut Handle<Object>,
    values_count: usize,
    seed: i32,
) {
    let isolate = Isolate::Current();
    for i in 0..names_count {
        let value =
            DirectHandle::<Object>::from_handle(*values.add(rt::rem((seed as usize).wrapping_add(i), values_count)));
        if is_accessor_pair(value.deref_object()) {
            let pair = cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(value);
            let getter =
                DirectHandle::<Object>::with_object_object(AccessorPair::getter(pair.arrow().arrow().arrow()), isolate);
            let setter =
                DirectHandle::<Object>::with_object_object(AccessorPair::setter(pair.arrow().arrow().arrow()), isolate);
            JSObject::define_own_accessor_ignore_attributes_js_object(
                object,
                DirectHandle::<Name>::from_handle(*names.add(i)),
                getter,
                setter,
                NONE,
            )
            .check();
        } else {
            JSObject::add_property(isolate, object, DirectHandle::<Name>::from_handle(*names.add(i)), value, NONE);
        }
    }
}

pub unsafe fn test_try_has_own_property() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let object = CodeAssembler::parameter_heap_object(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_67_VALUE.p() }),
        );
        let unique_name = CodeAssembler::parameter_name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_14_VALUE.p() }),
        );
        let expected_result = CodeAssembler::unchecked_parameter::<UnionHeapObject>(m as *mut CodeAssembler, 3);
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bailout = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let map = CodeStubAssembler::load_map(m, object);
        let instance_type = CodeStubAssembler::load_map_instance_type(m, map);
        CodeStubAssembler::try_has_own_property(
            m,
            object,
            map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            unique_name,
            if_found,
            if_not_found,
            if_bailout,
        );
        CodeStubAssembler::bind(m, if_found);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryHasOwnPropertyResult::Found as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryHasOwnPropertyResult::NotFound as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_93_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_bailout);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryHasOwnPropertyResult::Bailout as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, passed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::bind(m, failed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, false)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
    let factory = Isolate::factory(isolate);
    let deleted_property_name = Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"deleted".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let mut names: [Handle<Name>; 9] = [
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bb".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ccc".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dddd".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"eeeee".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"name".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
    ];
    rt::scoped!(VectorJSObjectHandleAllocator, objects = VectorJSObjectHandleAllocator::new());
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, inobject_properties));
    let object = Factory::new_js_object_from_map(
        factory,
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check_eq!(
        inobject_properties,
        Map::get_in_object_properties(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(
        !Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"!object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Fast object, all inobject properties.
    let inobject_properties = (rt::len(&raw const names) * 2) as i32;
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, inobject_properties));
    let object = Factory::new_js_object_from_map(
        factory,
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check_eq!(
        inobject_properties,
        Map::get_in_object_properties(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(
        !Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"!object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Fast object, half inobject properties.
    let inobject_properties = (rt::len(&raw const names) / 2) as i32;
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, inobject_properties));
    let object = Factory::new_js_object_from_map(
        factory,
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check_eq!(
        inobject_properties,
        Map::get_in_object_properties(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(
        !Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"!object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Dictionary mode object.
    let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
        factory,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
    ));
    let object = Factory::new_js_object(
        factory,
        function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
    );
    JSObject::normalize_properties(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".as_ptr(),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        DirectHandle::<Name>::from_handle(deleted_property_name),
        DirectHandle::<Object>::from_handle_js_object(object),
        NONE,
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            DirectHandle::<Name>::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        )),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check!(
        Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Global object.
    let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
        factory,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
    ));
    JSFunction::ensure_has_initial_map(isolate, function);
    Map::set_instance_type(
        JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(),
        instance_types::JS_GLOBAL_OBJECT_TYPE,
    );
    Map::set_instance_size(
        JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(),
        JSGlobalObject::HEADER_SIZE,
    );
    Map::set_in_object_unused_property_fields(JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(), 0);
    Map::set_in_object_properties_start_in_words_i32(
        JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(),
        Map::instance_size_in_words(JSFunction::initial_map(function.arrow().arrow().arrow()).arrow()),
    );
    Map::set_is_prototype_map(JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(), true);
    Map::set_is_dictionary_map(JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(), true);
    Map::set_may_have_interesting_properties(JSFunction::initial_map(function.arrow().arrow().arrow()).arrow(), true);
    let object = Handle::<JSObject>::from_handle::<JSGlobalObject>(Factory::new_js_global_object(factory, function));
    add_properties(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        DirectHandle::<Name>::from_handle(deleted_property_name),
        DirectHandle::<Object>::from_handle_js_object(object),
        NONE,
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            DirectHandle::<Name>::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        )),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    check!(
        Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    for object in rt::values(
        VectorJSObjectHandleAllocator::begin(&raw mut objects).__i,
        VectorJSObjectHandleAllocator::end(&raw mut objects).__i,
    ) {
        let mut name_index: usize = 0;
        while name_index < arraysize!(names) {
            let name = *(&raw mut names as *mut Handle<Name>).add(name_index);
            check!(
                Maybe::<bool>::from_just_mut(&mut JSReceiver::has_property_isolate(
                    isolate,
                    DirectHandle::<JSReceiver>::from_handle_js_object(object),
                    DirectHandle::<Name>::from_handle(name)
                )),
                c"JSReceiver::HasProperty(isolate, object, name).FromJust()"
            );
            FunctionTester::check_true_with_c(
                ft,
                Handle::<Object>::from_handle::<JSObject>(object),
                Handle::<Object>::from_handle::<Name>(name),
                expect_found,
            );
            name_index += 1;
        }
    }
    {
        let mut non_existing_names: [Handle<Name>; 7] = [
            Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_a".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_bb".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_ccc".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_dddd".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            )),
            deleted_property_name,
        ];
        for object in rt::values(
            VectorJSObjectHandleAllocator::begin(&raw mut objects).__i,
            VectorJSObjectHandleAllocator::end(&raw mut objects).__i,
        ) {
            let mut key_index: usize = 0;
            while key_index < arraysize!(non_existing_names) {
                let name = *(&raw mut non_existing_names as *mut Handle<Name>).add(key_index);
                check!(
                    !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_property_isolate(
                        isolate,
                        DirectHandle::<JSReceiver>::from_handle_js_object(object),
                        DirectHandle::<Name>::from_handle(name)
                    )),
                    c"!JSReceiver::HasProperty(isolate, object, name).FromJust()"
                );
                FunctionTester::check_true_with_c(
                    ft,
                    Handle::<Object>::from_handle::<JSObject>(object),
                    Handle::<Object>::from_handle::<Name>(name),
                    expect_not_found,
                );
                key_index += 1;
            }
        }
    }
    let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
        factory,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
    ));
    let object = Factory::new_js_proxy(
        factory,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
        DirectHandle::<JSReceiver>::from_handle_js_object(*VectorJSObjectHandleAllocator::index(&raw mut objects, 0)),
        false,
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_PROXY_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::check_true_with_c(
        ft,
        Handle::<Object>::from_handle::<JSProxy>(object),
        Handle::<Object>::from_handle::<Name>(names[0]),
        expect_bailout,
    );
    let object = Handle::<JSObject>::from_handle::<JSGlobalProxy>(Isolate::global_proxy(isolate));
    let _cmp = cmp_eq_impl(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::check_true_with_c(
        ft,
        Handle::<Object>::from_handle::<JSObject>(object),
        Handle::<Object>::from_handle::<Name>(names[0]),
        expect_bailout,
    );
}

pub static REGISTER_TEST_TRY_HAS_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_try_has_own_property() {
    CcTest::construct(
        REGISTER_TEST_TRY_HAS_OWN_PROPERTY.p(),
        Some(test_try_has_own_property),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryHasOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn test_try_get_own_property() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let not_found_symbol = Factory::new_symbol(factory, AllocationType::Old);
    let bailout_symbol = Factory::new_symbol(factory, AllocationType::Old);
    {
        let object = CodeAssembler::parameter_js_receiver(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() }),
        );
        let unique_name = CodeAssembler::parameter_name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
        );
        let context = CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                m as *mut CodeAssembler
            )
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bailout = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let map = CodeStubAssembler::load_map(m, TNode::<HeapObject>::from_t_node_js_receiver(object));
        let instance_type = CodeStubAssembler::load_map_instance_type(m, map);
        CodeStubAssembler::try_get_own_property(
            m,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(object),
            object,
            map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            unique_name,
            if_found,
            var_value,
            if_not_found,
            if_bailout,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        CodeStubAssembler::bind(m, if_found);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            CodeAssembler::unchecked_cast_t_node::<Object, Object>(
                m as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
            ),
        );
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_symbol(CodeAssembler::heap_constant_no_hole::<Symbol>(
                m as *mut CodeAssembler,
                not_found_symbol,
            )),
        );
        CodeStubAssembler::bind(m, if_bailout);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_symbol(CodeAssembler::heap_constant_no_hole::<Symbol>(
                m as *mut CodeAssembler,
                bailout_symbol,
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let deleted_property_name = Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"deleted".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let mut names: [Handle<Name>; 17] = [
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bb".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ccc".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"esajefe".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"eeeee".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p1".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"acshw23e".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dddd".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"name".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p2".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p3".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p4".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
    ];
    let mut values: [Handle<Object>; 14] = [
        Handle::<Object>::from_handle::<JSFunction>(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        )),
        Handle::<Object>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Object>::from_handle::<AccessorPair>(create_accessor_pair(
            ft,
            c"() => 188;".as_ptr(),
            c"() => 199;".as_ptr(),
        )),
        Handle::<Object>::from_handle::<JSFunction>(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"bb".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            )),
        )),
        Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ccc".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Object>::from_handle::<AccessorPair>(create_accessor_pair(
            ft,
            c"() => 88;".as_ptr(),
            std::ptr::null::<i8>(),
        )),
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(1), isolate)),
        Handle::<Object>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Object>::from_handle::<AccessorPair>(create_accessor_pair(
            ft,
            std::ptr::null::<i8>(),
            c"() => 99;".as_ptr(),
        )),
        Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            4.2,
        )),
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(153), isolate)),
        Handle::<Object>::from_handle::<JSObject>(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
                factory,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                    factory as *mut FactoryBase<Factory>,
                )),
            )),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )),
        Handle::<Object>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
    ];
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    rt::scoped!(VectorJSObjectHandleAllocator, objects = VectorJSObjectHandleAllocator::new());
    // Fast object, no inobject properties.
    let inobject_properties: i32 = 0;
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, inobject_properties));
    let object = Factory::new_js_object_from_map(
        factory,
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
        &raw mut values as *mut Handle<Object>,
        arraysize!(values),
        RandomNumberGenerator::next_int(rand_gen),
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check_eq!(
        inobject_properties,
        Map::get_in_object_properties(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(
        !Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"!object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Fast object, all inobject properties.
    let inobject_properties = (rt::len(&raw const names) * 2) as i32;
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, inobject_properties));
    let object = Factory::new_js_object_from_map(
        factory,
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
        &raw mut values as *mut Handle<Object>,
        arraysize!(values),
        RandomNumberGenerator::next_int(rand_gen),
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check_eq!(
        inobject_properties,
        Map::get_in_object_properties(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(
        !Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"!object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Fast object, half inobject properties.
    let inobject_properties = (rt::len(&raw const names) / 2) as i32;
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, inobject_properties));
    let object = Factory::new_js_object_from_map(
        factory,
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
        &raw mut values as *mut Handle<Object>,
        arraysize!(values),
        RandomNumberGenerator::next_int(rand_gen),
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check_eq!(
        inobject_properties,
        Map::get_in_object_properties(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"inobject_properties == object->map()->GetInObjectProperties()"
    );
    check!(
        !Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"!object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Dictionary mode object.
    let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
        factory,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
    ));
    let object = Factory::new_js_object(
        factory,
        function,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    add_properties_with_values(
        DirectHandle::<JSObject>::from_handle(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
        &raw mut values as *mut Handle<Object>,
        arraysize!(values),
        RandomNumberGenerator::next_int(rand_gen),
    );
    JSObject::normalize_properties(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
        0,
        c"test".as_ptr(),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        DirectHandle::<Name>::from_handle(deleted_property_name),
        DirectHandle::<Object>::from_handle_js_object(object),
        NONE,
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            DirectHandle::<Name>::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        )),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == object->map()->instance_type()");
    check!(
        Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back(&raw mut objects, object);
    // Global object.
    let object = Isolate::global_object(isolate);
    add_properties_with_values(
        DirectHandle::<JSObject>::from_handle_js_global_object(object),
        &raw mut names as *mut Handle<Name>,
        arraysize!(names),
        &raw mut values as *mut Handle<Object>,
        arraysize!(values),
        RandomNumberGenerator::next_int(rand_gen),
    );
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_global_object(object),
        DirectHandle::<Name>::from_handle(deleted_property_name),
        DirectHandle::<Object>::from_handle_js_global_object(object),
        NONE,
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::delete_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_global_object(object),
            DirectHandle::<Name>::from_handle(deleted_property_name),
            LanguageMode::Sloppy
        )),
        c"JSObject::DeleteProperty(isolate, object, deleted_property_name, LanguageMode::kSloppy) .FromJust()"
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    check!(
        Map::is_dictionary_map(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
        c"object->map()->is_dictionary_map()"
    );
    VectorJSObjectHandleAllocator::push_back_move_move(
        &raw mut objects,
        Handle::<JSObject>::from_handle::<JSGlobalObject>(object),
    );
    // TODO(ishell): test proxy and interceptors when they are supported.

    for object in rt::values(
        VectorJSObjectHandleAllocator::begin(&raw mut objects).__i,
        VectorJSObjectHandleAllocator::end(&raw mut objects).__i,
    ) {
        let mut name_index: usize = 0;
        while name_index < arraysize!(names) {
            let name = *(&raw mut names as *mut Handle<Name>).add(name_index);
            let expected_value = DirectHandle::<Object>::from_handle(
                JSReceiver::get_property(
                    isolate,
                    DirectHandle::<JSReceiver>::from_handle_js_object(object),
                    DirectHandle::<Name>::from_handle(name),
                )
                .to_handle_checked(),
            );
            let value = DirectHandle::<Object>::from_handle(
                FunctionTester::call_with_arg1_js_object(ft, object, name).to_handle_checked(),
            );
            check!(
                Object::same_value(expected_value.deref_object(), value.deref_object()),
                c"Object::SameValue(*expected_value, *value)"
            );
            name_index += 1;
        }
    }
    {
        let mut non_existing_names: [Handle<Name>; 7] = [
            Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_a".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_bb".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_ccc".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            )),
            Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ne_dddd".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            )),
            deleted_property_name,
        ];
        for object in rt::values(
            VectorJSObjectHandleAllocator::begin(&raw mut objects).__i,
            VectorJSObjectHandleAllocator::end(&raw mut objects).__i,
        ) {
            let mut key_index: usize = 0;
            while key_index < arraysize!(non_existing_names) {
                let name = *(&raw mut non_existing_names as *mut Handle<Name>).add(key_index);
                let expected_value = DirectHandle::<Object>::from_handle(
                    JSReceiver::get_property(
                        isolate,
                        DirectHandle::<JSReceiver>::from_handle_js_object(object),
                        DirectHandle::<Name>::from_handle(name),
                    )
                    .to_handle_checked(),
                );
                check!(is_undefined_object(expected_value.deref_object()), c"IsUndefined(*expected_value)");
                let value = DirectHandle::<Object>::from_handle(
                    FunctionTester::call_with_arg1_js_object(ft, object, name).to_handle_checked(),
                );
                let _cmp = cmp_eq_impl_tagged_object::<Symbol>(not_found_symbol.deref(), value.deref_object());
                rt::check!(_cmp, v8_fatal, c"*not_found_symbol == *value");
                key_index += 1;
            }
        }
    }
    let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
        factory,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
    ));
    let object = Factory::new_js_proxy(
        factory,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
        DirectHandle::<JSReceiver>::from_handle_js_object(*VectorJSObjectHandleAllocator::index(&raw mut objects, 0)),
        false,
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_PROXY_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    let value = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_js_proxy(ft, object, names[0]).to_handle_checked(),
    );
    // Proxies are not supported yet.
    let _cmp = cmp_eq_impl_tagged_object::<Symbol>(bailout_symbol.deref(), value.deref_object());
    rt::check!(_cmp, v8_fatal, c"*bailout_symbol == *value");
    let object = Handle::<JSObject>::from_handle::<JSGlobalProxy>(Isolate::global_proxy(isolate));
    let _cmp = cmp_eq_impl(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    // Global proxies are not supported yet.
    let value = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_js_object(ft, object, names[0]).to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_tagged_object::<Symbol>(bailout_symbol.deref(), value.deref_object());
    rt::check!(_cmp, v8_fatal, c"*bailout_symbol == *value");
}

pub static REGISTER_TEST_TRY_GET_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_try_get_own_property() {
    CcTest::construct(
        REGISTER_TEST_TRY_GET_OWN_PROPERTY.p(),
        Some(test_try_get_own_property),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryGetOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_GET_OWN_PROPERTY.p());
}

pub unsafe fn add_element(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    index: u32,
    value: DirectHandle<Object>,
    attributes: PropertyAttributes,
) {
    JSObject::add_data_element(isolate, object, index, value, attributes);
}

pub unsafe fn test_try_lookup_element() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let object = CodeAssembler::parameter_heap_object(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_116_VALUE.p() }),
        );
        let index = CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() }),
            ),
        );
        let expected_result = CodeAssembler::unchecked_parameter::<UnionHeapObject>(m as *mut CodeAssembler, 3);
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bailout = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_absent = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let map = CodeStubAssembler::load_map(m, object);
        let instance_type = CodeStubAssembler::load_map_instance_type(m, map);
        CodeStubAssembler::try_lookup_element(
            m,
            object,
            map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            index,
            if_found,
            if_absent,
            if_not_found,
            if_bailout,
        );
        CodeStubAssembler::bind(m, if_found);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryLookupElementResult::Found as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_159_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_absent);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryLookupElementResult::Absent as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryLookupElementResult::NotFound as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_141_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_bailout);
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_result),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    m as *mut CodeAssembler,
                    Smi::from_int(TestTryLookupElementResult::Bailout as i32),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_96_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, passed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::bind(m, failed);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, false)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let factory = Isolate::factory(isolate);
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
    let object = Factory::new_js_array(factory, 0, ElementsKind::PACKED_SMI_ELEMENTS, AllocationType::Young);
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        0,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        1,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::PACKED_SMI_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi0, expect_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            1
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi1, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            7
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi7, expect_not_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            13
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi13, expect_not_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            42
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi42, expect_not_found);
    let object = Factory::new_js_array(factory, 0, ElementsKind::HOLEY_SMI_ELEMENTS, AllocationType::Young);
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        0,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        13,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::HOLEY_SMI_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"HOLEY_SMI_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi0, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            1
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi1, expect_not_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            7
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi7, expect_not_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            13
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi13, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            42
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi42, expect_not_found);
    let object = Factory::new_js_array(factory, 0, ElementsKind::PACKED_ELEMENTS, AllocationType::Young);
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        0,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        1,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::PACKED_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"PACKED_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi0, expect_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            1
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi1, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            7
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi7, expect_not_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            13
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi13, expect_not_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            42
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi42, expect_not_found);
    let object = Factory::new_js_array(factory, 0, ElementsKind::HOLEY_ELEMENTS, AllocationType::Young);
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        0,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_array(object),
        13,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::HOLEY_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi0, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            1
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi1, expect_not_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            7
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi7, expect_not_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            13
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi13, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_array(object),
            42
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSArray>(object), smi42, expect_not_found);
    let buffer = ArrayBuffer::make_usize(
        isolate as *mut v8_isolate::Isolate,
        8,
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let object = Factory::new_js_typed_array(
        factory,
        EXTERNAL_INT32_ARRAY,
        Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const buffer)),
        0,
        2,
        false,
    );
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::INT32_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"INT32_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_typed_array(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSTypedArray>(object), smi0, expect_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_typed_array(object),
            1
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSTypedArray>(object), smi1, expect_found);
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        -10,
        isolate,
        ft,
        expect_absent
    );
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        13,
        isolate,
        ft,
        expect_absent
    );
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        42,
        isolate,
        ft,
        expect_absent
    );
    {
        let _backing_store = rt::scoped(ArrayBufferBase::get_backing_store(Local::<ArrayBuffer>::arrow(
            &raw const buffer,
        ) as *mut ArrayBufferBase));
        ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const buffer), Local::<Value>::new()).check();
    }
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        0,
        isolate,
        ft,
        expect_absent
    );
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        1,
        isolate,
        ft,
        expect_absent
    );
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        -10,
        isolate,
        ft,
        expect_absent
    );
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        13,
        isolate,
        ft,
        expect_absent
    );
    check_absent!(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_typed_array(object),
        Handle::<Object>::from_handle::<JSTypedArray>(object),
        42,
        isolate,
        ft,
        expect_absent
    );
    let constructor = DirectHandle::<JSFunction>::from_handle(Isolate::string_function(isolate));
    let object = Factory::new_js_object(
        factory,
        constructor,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    let str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"ab".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ));
    JSPrimitiveWrapper::set_value(
        cast::<Handle<JSObject>, Handle<JSPrimitiveWrapper>, JSPrimitiveWrapper, JSObject>(object).arrow().arrow(),
        TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<String>(str_.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        13,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::FAST_STRING_WRAPPER_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"FAST_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi0, expect_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            1
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi1, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            7
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi7, expect_not_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            13
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi13, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            42
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi42, expect_not_found);
    let constructor = DirectHandle::<JSFunction>::from_handle(Isolate::string_function(isolate));
    let object = Factory::new_js_object(
        factory,
        constructor,
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    let str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"ab".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ));
    JSPrimitiveWrapper::set_value(
        cast::<Handle<JSObject>, Handle<JSPrimitiveWrapper>, JSPrimitiveWrapper, JSObject>(object).arrow().arrow(),
        TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<String>(str_.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    add_element(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        13,
        DirectHandle::<Object>::from_handle(smi0),
        NONE,
    );
    JSObject::normalize_elements(isolate, DirectHandle::<JSObject>::from_handle(object));
    let _cmp = cmp_eq_impl_elements_kind(
        ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS,
        Map::elements_kind(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"SLOW_STRING_WRAPPER_ELEMENTS == object->map()->elements_kind()");
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            0
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 0).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi0, expect_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            1
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 1).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi1, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            7
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 7).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi7, expect_not_found);
    rt::check!(
        Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            13
        )),
        v8_fatal,
        c"JSReceiver::HasElement(isolate, object, 13).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi13, expect_found);
    rt::check!(
        !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_element(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_object(object),
            42
        )),
        v8_fatal,
        c"!JSReceiver::HasElement(isolate, object, 42).FromJust()"
    );
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi42, expect_not_found);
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

    let handler = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
        factory,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
    ));
    let object = Factory::new_js_proxy(
        factory,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
        DirectHandle::<JSReceiver>::from_direct_handle_js_array(handler),
        false,
    );
    let _cmp = cmp_eq_impl(
        instance_types::JS_PROXY_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSProxy>(object), smi0, expect_bailout);
    let object = Handle::<JSObject>::from_handle::<JSGlobalObject>(Isolate::global_object(isolate));
    let _cmp = cmp_eq_impl(
        instance_types::JS_GLOBAL_OBJECT_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_GLOBAL_OBJECT_TYPE == object->map()->instance_type()");
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi0, expect_bailout);
    let object = Handle::<JSObject>::from_handle::<JSGlobalProxy>(Isolate::global_proxy(isolate));
    let _cmp = cmp_eq_impl(
        instance_types::JS_GLOBAL_PROXY_TYPE,
        Map::instance_type(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"JS_GLOBAL_PROXY_TYPE == object->map()->instance_type()");
    FunctionTester::check_true_with_c(ft, Handle::<Object>::from_handle::<JSObject>(object), smi0, expect_bailout);
}

pub static REGISTER_TEST_TRY_LOOKUP_ELEMENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_try_lookup_element() {
    CcTest::construct(
        REGISTER_TEST_TRY_LOOKUP_ELEMENT.p(),
        Some(test_try_lookup_element),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TryLookupElement".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

macro_rules! check_absent {
    ($object:expr, $object_2:expr, $index:expr, $isolate:expr, $ft:expr, $expect_absent:expr) => {{
        let smi = crate::src::handles::handles::Handle::<crate::src::objects::smi::Smi>::with_object_smi(
            crate::src::objects::smi::Smi::from_int($index),
            $isolate,
        );
        rt::local!(
            crate::src::objects::lookup::PropertyKey,
            key = crate::src::objects::lookup::PropertyKey::construct_handle_2::<crate::src::objects::smi::Smi>(
                $isolate, smi
            )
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
            !crate::include::v8_maybe::Maybe::<bool>::from_just_mut(
                &mut crate::src::objects::js_objects::JSReceiver::has_property(it)
            ),
            crate::src::base::logging::v8_fatal,
            c"!JSReceiver::HasProperty(&it).FromJust()"
        );
        crate::test_::cctest::compiler::function_tester::FunctionTester::check_true_with_c(
            $ft,
            $object_2,
            crate::src::handles::handles::Handle::<crate::src::objects::objects::Object>::from_handle::<
                crate::src::objects::smi::Smi,
            >(smi),
            $expect_absent,
        );
    }};
}
pub(crate) use check_absent;

pub unsafe fn test_allocate_js_object_from_map() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let map = CodeAssembler::parameter_map(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() }),
        );
        let properties = CodeAssembler::parameter_heap_object(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_105_VALUE.p() }),
        );
        let elements = CodeAssembler::parameter_fixed_array(
            m as *mut CodeAssembler,
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_17_VALUE.p() }),
        );
        let result = CodeStubAssembler::allocate_js_object_from_map(
            m,
            map,
            optional::<TNode<HeapObject>>::from_v_ref(properties),
            optional::<TNode<FixedArray>>::from_v_ref(elements),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        rt::object!(done = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred));
        CodeAssembler::goto_if_not(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_array_map(m, map)),
            done,
            GotoHint::None,
        );
        // JS array verification requires the length field to be set.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            m,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSArray, length) as i32,
            CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0),
        );
        CodeAssembler::goto(m as *mut CodeAssembler, done);
        CodeStubAssembler::bind(m, done);
        CodeAssembler::return_(m as *mut CodeAssembler, TNode::<Object>::from_t_node_js_object(result));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut maps: [Handle<Map>; 2] = [
        handle::<Tagged<Map>, Map>(JSFunction::initial_map(Isolate::object_function(isolate).arrow().arrow()), isolate),
        handle::<Tagged<Map>, Map>(JSFunction::initial_map(Isolate::array_function(isolate).arrow().arrow()), isolate),
    ];
    let empty_fixed_array = FactoryBase::<Factory>::empty_fixed_array(factory as *mut FactoryBase<Factory>);
    let empty_property_array = DirectHandle::<PropertyArray>::from_handle(
        FactoryBase::<Factory>::empty_property_array::<Isolate>(factory as *mut FactoryBase<Factory>),
    );
    let mut i: usize = 0;
    while i < arraysize!(maps) {
        let map = *(&raw mut maps as *mut Handle<Map>).add(i);
        let result = DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
            FunctionTester::call_with_arg1_map_fixed_array(ft, map, empty_fixed_array, empty_fixed_array)
                .to_handle_checked(),
        ));
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            HeapObject::map(result.arrow().arrow().arrow() as *const HeapObject),
            map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"result->map() == *map");
        let _cmp = cmp_eq_impl_tagged_tagged::<PropertyArray, PropertyArray>(
            JSReceiver::property_array(result.arrow().arrow().arrow() as *const JSReceiver),
            empty_property_array.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"result->property_array() == *empty_property_array");
        let _cmp = cmp_eq_impl_tagged_tagged::<FixedArrayBase, FixedArray>(
            JSObject::elements(result.arrow().arrow().arrow()),
            empty_fixed_array.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"result->elements() == *empty_fixed_array");
        check!(
            JSReceiver::has_fast_properties(result.arrow().arrow().arrow() as *const JSReceiver),
            c"result->HasFastProperties()"
        );
        i += 1;
    }
    // TODO(cbruni): handle in-object properties
    let object = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(
        Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run_str(
            c"var object = {a:1,b:2, 1:1, 2:2}; object".as_ptr(),
        )) as *const Data),
    );
    JSObject::normalize_properties(
        isolate,
        object,
        PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
        0,
        c"Normalize".as_ptr(),
    );
    let properties =
        Handle::<HeapObject>::from_handle::<NameDictionary>(handle::<Tagged<NameDictionary>, NameDictionary>(
            JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
            isolate,
        ));
    let result = DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
        FunctionTester::call_with_arg1_map_heap_object(
            ft,
            handle::<Tagged<Map>, Map>(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate),
            properties,
            handle::<Tagged<FixedArrayBase>, FixedArrayBase>(
                JSObject::elements(object.arrow().arrow().arrow()),
                isolate,
            ),
        )
        .to_handle_checked(),
    ));
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
        HeapObject::map(result.arrow().arrow().arrow() as *const HeapObject),
        HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
    );
    rt::check!(_cmp, v8_fatal, c"result->map() == object->map()");
    let _cmp = cmp_eq_impl_tagged_tagged::<NameDictionary, NameDictionary>(
        JSReceiver::property_dictionary(result.arrow().arrow().arrow() as *const JSReceiver),
        JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
    );
    rt::check!(_cmp, v8_fatal, c"result->property_dictionary() == object->property_dictionary()");
    check!(
        !JSReceiver::has_fast_properties(result.arrow().arrow().arrow() as *const JSReceiver),
        c"!result->HasFastProperties()"
    );
}

pub static REGISTER_TEST_ALLOCATE_JS_OBJECT_FROM_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocate_js_object_from_map() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATE_JS_OBJECT_FROM_MAP.p(),
        Some(test_allocate_js_object_from_map),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateJSObjectFromMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_JS_OBJECT_FROM_MAP.p());
}

pub unsafe fn test_allocation_folding_csa() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    let num_arrays: u32 = 7;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let length = CodeStubAssembler::smi_untag(
        m,
        CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        ),
    );
    let result = CodeAssembler::unchecked_cast_t_node::<FixedArrayBase, FixedArray>(
        m as *mut CodeAssembler,
        CodeStubAssembler::allocate_fixed_array_int_ptr_t(
            m,
            ElementsKind::PACKED_ELEMENTS,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
        ),
    );
    let mut i: u32 = 1;
    while i <= num_arrays {
        let array_length = (i as i32).wrapping_mul(TAGGED_SIZE);
        let array = CodeStubAssembler::allocate_byte_array(
            m,
            CodeAssembler::uint_ptr_constant(m as *mut CodeAssembler, array_length as usize),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_fixed_array_element_object(
            m,
            result,
            i.wrapping_sub(1) as i32,
            TNode::<Object>::from_t_node_byte_array(array),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        i += 1;
    }
    CodeAssembler::return_(m as *mut CodeAssembler, TNode::<Object>::from_t_node_fixed_array(result));
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let fixed_array_length = Handle::<Smi>::with_object_smi(Smi::from_uint(num_arrays), isolate);
    let result =
        DirectHandle::<FixedArray>::from_handle(cast::<Handle<Object>, Handle<FixedArray>, FixedArray, Object>(
            FunctionTester::call_with_arg1_smi(ft, fixed_array_length).to_handle_checked(),
        ));
    check_eq_2!(
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow().arrow().arrow() as *const FixedArrayBase
        )),
        num_arrays,
        c"result->length().value() == kNumArrays"
    );
    check!(
        is_aligned_usize_i32(HeapObject::address(result.arrow().arrow().arrow() as *const HeapObject), TAGGED_SIZE),
        c"IsAligned(result->address(), kTaggedSize)"
    );
    let mut prev_array = <Tagged<ByteArray>>::new();
    let mut i: u32 = 1;
    while i <= num_arrays {
        let current_array =
            cast::<TaggedObject, Tagged<ByteArray>, ByteArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                result.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i.wrapping_sub(1),
            ));
        check!(
            is_aligned_usize_i32(current_array.base.address(), TAGGED_SIZE),
            c"IsAligned(current_array.address(), kTaggedSize)"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                current_array.arrow() as *const FixedArrayBase
            )),
            i * TAGGED_SIZE as u32,
            c"current_array->length().value() == i * kTaggedSize"
        );
        if i != 1 {
            // TODO(v8:13070): Align prev_array.allocated_size() to the allocation
            // size.
            check_eq_3!(
                prev_array.base.address().wrapping_add(<PrimitiveArrayBase<ByteArray, u8>>::allocated_size(
                    prev_array.arrow() as *const PrimitiveArrayBase<ByteArray, u8>
                ) as usize),
                current_array.base.address(),
                c"prev_array.address() + prev_array->AllocatedSize() == current_array.address()"
            );
        }
        prev_array = current_array;
        i += 1;
    }
}

pub static REGISTER_TEST_ALLOCATION_FOLDING_CSA: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocation_folding_csa() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATION_FOLDING_CSA.p(),
        Some(test_allocation_folding_csa),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocationFoldingCSA".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATION_FOLDING_CSA.p());
}

/// Tests that allocation code emitted by {csa_alloc} yields ordered hash tables
/// identical to those produced by {alloc}.
pub unsafe fn test_dictionary_allocation<Dictionary: Copy>(
    csa_alloc: *const function_4<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<Dictionary>>,
    alloc_: *const function_4<*mut Isolate, i32, Handle<Dictionary>>,
    max_capacity: i32,
) where
    Dictionary: TestDictionaryAllocationValue,
    TNode<Object>: New<TNode<Dictionary>, Dictionary>,
{
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let capacity = CodeAssembler::parameter::<Smi>(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: <Dictionary as TestDictionaryAllocationValue>::value().p() }),
    );
    let result = function_4::<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<Dictionary>>::call_3(
        csa_alloc,
        m,
        CodeStubAssembler::smi_untag(m, capacity),
    );
    CodeAssembler::return_(m as *mut CodeAssembler, <TNode<Object> as New<TNode<Dictionary>, Dictionary>>::new(result));
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut i: i32 = 0;
    while i < max_capacity {
        let result =
            DirectHandle::<HeapObject>::from_handle(cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(i), isolate))
                    .to_handle_checked(),
            ));
        let dict = DirectHandle::<Dictionary>::from_handle(
            function_4::<*mut Isolate, i32, Handle<Dictionary>>::call_2(alloc_, isolate, i),
        );
        // Both dictionaries should be memory equal.
        let size = HeapObject::size(dict.arrow().arrow().arrow() as *const HeapObject);
        check_eq!(
            0,
            rt::memcmp(
                HeapObject::address(dict.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                HeapObject::address(result.arrow().arrow_heap_object().arrow()) as *mut rt::c_void,
                size as usize
            ),
            c"0 == memcmp(reinterpret_cast<void*>(dict->address()), reinterpret_cast<void*>(result->address()), size)"
        );
        i = rt::f64_to_i32(i as f64 * 1.1 + 1.0);
    }
}

pub unsafe fn test_allocate_name_dictionary() {
    let csa_alloc = TestAllocateNameDictionaryClosure_2 { _empty: 0 };
    let alloc_ = TestAllocateNameDictionaryClosure { _empty: 0 };
    {
        rt::temp!(t, function_57);
        rt::temp!(t_2, function_45);
        function_57::construct::<TestAllocateNameDictionaryClosure_2>(t.p(), csa_alloc);
        test_dictionary_allocation::<NameDictionary>(
            t.live(),
            {
                function_45::construct::<TestAllocateNameDictionaryClosure>(t_2.p(), alloc_);
                t_2.live()
            },
            256,
        );
    }
}

pub static REGISTER_TEST_ALLOCATE_NAME_DICTIONARY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocate_name_dictionary() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATE_NAME_DICTIONARY.p(),
        Some(test_allocate_name_dictionary),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateNameDictionary".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_NAME_DICTIONARY.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateNameDictionaryClosure_2 {
    pub _empty: u8,
}

impl TestAllocateNameDictionaryClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<NameDictionary> {
        CodeStubAssembler::allocate_name_dictionary_int_ptr_t(
            m,
            cap,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateNameDictionaryClosure {
    pub _empty: u8,
}

impl TestAllocateNameDictionaryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<NameDictionary> {
        NameDictionary::make::<Isolate>(
            isolate,
            capacity,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
    }
}

impl Call<*mut CodeStubAssembler, TNode<IntPtrT>, TNode<NameDictionary>> for TestAllocateNameDictionaryClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<NameDictionary> {
        TestAllocateNameDictionaryClosure_2::call(this, m, cap)
    }
}

impl Call<*mut Isolate, i32, Handle<NameDictionary>> for TestAllocateNameDictionaryClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<NameDictionary> {
        TestAllocateNameDictionaryClosure::call(this, isolate, capacity)
    }
}

pub unsafe fn test_allocate_ordered_name_dictionary() {
    let csa_alloc = TestAllocateOrderedNameDictionaryClosure_2 { _empty: 0 };
    let alloc_ = TestAllocateOrderedNameDictionaryClosure { _empty: 0 };
    {
        rt::temp!(t, function_62);
        rt::temp!(t_2, function_48);
        function_62::construct::<TestAllocateOrderedNameDictionaryClosure_2>(t.p(), csa_alloc);
        test_dictionary_allocation::<OrderedNameDictionary>(
            t.live(),
            {
                function_48::construct::<TestAllocateOrderedNameDictionaryClosure>(t_2.p(), alloc_);
                t_2.live()
            },
            256,
        );
    }
}

pub static REGISTER_TEST_ALLOCATE_ORDERED_NAME_DICTIONARY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocate_ordered_name_dictionary() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATE_ORDERED_NAME_DICTIONARY.p(),
        Some(test_allocate_ordered_name_dictionary),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateOrderedNameDictionary".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ORDERED_NAME_DICTIONARY.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedNameDictionaryClosure_2 {
    pub _empty: u8,
}

impl TestAllocateOrderedNameDictionaryClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: *mut CodeStubAssembler,
        cap: TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        CodeStubAssembler::allocate_ordered_name_dictionary(m, cap)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedNameDictionaryClosure {
    pub _empty: u8,
}

impl TestAllocateOrderedNameDictionaryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedNameDictionary> {
        OrderedNameDictionary::allocate(isolate, capacity, AllocationType::Young).to_handle_checked()
    }
}

impl Call<*mut CodeStubAssembler, TNode<IntPtrT>, TNode<OrderedNameDictionary>>
    for TestAllocateOrderedNameDictionaryClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedNameDictionary> {
        TestAllocateOrderedNameDictionaryClosure_2::call(this, m, cap)
    }
}

impl Call<*mut Isolate, i32, Handle<OrderedNameDictionary>> for TestAllocateOrderedNameDictionaryClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedNameDictionary> {
        TestAllocateOrderedNameDictionaryClosure::call(this, isolate, capacity)
    }
}

pub unsafe fn test_allocate_ordered_hash_set() {
    // ignoring capacitites, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashSetClosure_2 { _empty: 0 };
    let alloc_ = TestAllocateOrderedHashSetClosure { _empty: 0 };
    {
        rt::temp!(t, function_61);
        rt::temp!(t_2, function_47);
        function_61::construct::<TestAllocateOrderedHashSetClosure_2>(t.p(), csa_alloc);
        test_dictionary_allocation::<OrderedHashSet>(
            t.live(),
            {
                function_47::construct::<TestAllocateOrderedHashSetClosure>(t_2.p(), alloc_);
                t_2.live()
            },
            1,
        );
    }
}

pub static REGISTER_TEST_ALLOCATE_ORDERED_HASH_SET: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocate_ordered_hash_set() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATE_ORDERED_HASH_SET.p(),
        Some(test_allocate_ordered_hash_set),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateOrderedHashSet".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ORDERED_HASH_SET.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashSetClosure_2 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashSetClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedHashSet> {
        CodeStubAssembler::allocate_ordered_hash_set(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashSetClosure {
    pub _empty: u8,
}

impl TestAllocateOrderedHashSetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedHashSet> {
        OrderedHashSet::allocate(isolate, INITIAL_CAPACITY, AllocationType::Young).to_handle_checked()
    }
}

impl Call<*mut CodeStubAssembler, TNode<IntPtrT>, TNode<OrderedHashSet>> for TestAllocateOrderedHashSetClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedHashSet> {
        TestAllocateOrderedHashSetClosure_2::call(this, m, cap)
    }
}

impl Call<*mut Isolate, i32, Handle<OrderedHashSet>> for TestAllocateOrderedHashSetClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedHashSet> {
        TestAllocateOrderedHashSetClosure::call(this, isolate, capacity)
    }
}

pub unsafe fn test_allocate_ordered_hash_map() {
    // ignoring capacities, as the API cannot take them
    let csa_alloc = TestAllocateOrderedHashMapClosure_2 { _empty: 0 };
    let alloc_ = TestAllocateOrderedHashMapClosure { _empty: 0 };
    {
        rt::temp!(t, function_60);
        rt::temp!(t_2, function_46);
        function_60::construct::<TestAllocateOrderedHashMapClosure_2>(t.p(), csa_alloc);
        test_dictionary_allocation::<OrderedHashMap>(
            t.live(),
            {
                function_46::construct::<TestAllocateOrderedHashMapClosure>(t_2.p(), alloc_);
                t_2.live()
            },
            1,
        );
    }
}

pub static REGISTER_TEST_ALLOCATE_ORDERED_HASH_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocate_ordered_hash_map() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATE_ORDERED_HASH_MAP.p(),
        Some(test_allocate_ordered_hash_map),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateOrderedHashMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ORDERED_HASH_MAP.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashMapClosure_2 {
    pub _empty: u8,
}

impl TestAllocateOrderedHashMapClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedHashMap> {
        CodeStubAssembler::allocate_ordered_hash_map(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocateOrderedHashMapClosure {
    pub _empty: u8,
}

impl TestAllocateOrderedHashMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedHashMap> {
        OrderedHashMap::allocate(isolate, INITIAL_CAPACITY, AllocationType::Young).to_handle_checked()
    }
}

impl Call<*mut CodeStubAssembler, TNode<IntPtrT>, TNode<OrderedHashMap>> for TestAllocateOrderedHashMapClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *mut CodeStubAssembler, cap: TNode<IntPtrT>) -> TNode<OrderedHashMap> {
        TestAllocateOrderedHashMapClosure_2::call(this, m, cap)
    }
}

impl Call<*mut Isolate, i32, Handle<OrderedHashMap>> for TestAllocateOrderedHashMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, isolate: *mut Isolate, capacity: i32) -> Handle<OrderedHashMap> {
        TestAllocateOrderedHashMapClosure::call(this, isolate, capacity)
    }
}

pub unsafe fn test_pop_and_return_from_js_builtin_with_stack_parameters() {
    let isolate = CcTest::init_isolate_once();
    let num_stack_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_stack_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::pop_and_return(
            m as *mut CodeAssembler,
            CodeStubAssembler::smi_untag(
                m,
                CodeAssembler::parameter::<Smi>(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_115_VALUE.p() }),
                ),
            )
            .to_node_ptr(),
            CodeAssembler::smi_constant_smi(m as *mut CodeAssembler, Smi::from_int(1234)).to_node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    CodeAssemblerTester::generate_code(asm_tester);
}

pub static REGISTER_TEST_POP_AND_RETURN_FROM_JS_BUILTIN_WITH_STACK_PARAMETERS: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_pop_and_return_from_js_builtin_with_stack_parameters() {
    CcTest::construct(
        REGISTER_TEST_POP_AND_RETURN_FROM_JS_BUILTIN_WITH_STACK_PARAMETERS.p(),
        Some(test_pop_and_return_from_js_builtin_with_stack_parameters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnFromJSBuiltinWithStackParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_FROM_JS_BUILTIN_WITH_STACK_PARAMETERS.p());
}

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
            &FlattenIntoArrayWithMapFnDescriptor::new().base.base,
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::pop_and_return(
            m as *mut CodeAssembler,
            CodeStubAssembler::smi_untag(
                m,
                CodeAssembler::parameter::<Smi>(
                    m as *mut CodeAssembler,
                    0,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_99_VALUE.p() }),
                ),
            )
            .to_node_ptr(),
            CodeAssembler::smi_constant_smi(m as *mut CodeAssembler, Smi::from_int(1234)).to_node_ptr(),
        );
    }
    // Attempt to generate code must trigger CHECK failure in RawMachineAssebler.
    // PopAndReturn is not allowed in builtins with JS linkage and declared stack
    // parameters.
    CodeAssemblerTester::generate_code(asm_tester);
}

pub static REGISTER_TEST_POP_AND_RETURN_FROM_TFC_BUILTIN_WITH_STACK_PARAMETERS: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_pop_and_return_from_tfc_builtin_with_stack_parameters() {
    CcTest::construct(
        REGISTER_TEST_POP_AND_RETURN_FROM_TFC_BUILTIN_WITH_STACK_PARAMETERS.p(),
        Some(test_pop_and_return_from_tfc_builtin_with_stack_parameters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnFromTFCBuiltinWithStackParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_FROM_TFC_BUILTIN_WITH_STACK_PARAMETERS.p());
}

pub unsafe fn make_constant_node_object(m: *mut CodeStubAssembler, value: Handle<Object>) -> TNode<Object> {
    if is_object::<Smi>(value) {
        return TNode::from_t_node_smi(CodeAssembler::smi_constant_i32(
            m as *mut CodeAssembler,
            Smi::to_int(value.deref_object()),
        ));
    }
    TNode::from_t_node_heap_object(CodeAssembler::heap_constant_no_hole_heap_object(
        m as *mut CodeAssembler,
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(value),
    ))
}

pub unsafe fn make_constant_node_smi(m: *mut CodeStubAssembler, value: Handle<Smi>) -> TNode<Smi> {
    CodeAssembler::smi_constant_i32(
        m as *mut CodeAssembler,
        Smi::to_int(TaggedObject::from_tagged_impl(value.deref_smi().base)),
    )
}

pub unsafe fn make_constant_node_js_any(
    m: *mut CodeStubAssembler,
    value: Handle<UnionHeapNumberBigInt>,
) -> TNode<UnionHeapNumberBigInt> {
    if is_js_any::<Smi, CastTraitsSmi>(value) {
        return TNode::from_t_node_smi(CodeAssembler::smi_constant_i32(
            m as *mut CodeAssembler,
            Smi::to_int(value.deref_3().base),
        ));
    }
    TNode::from_t_node_js_any_not_smi(CodeAssembler::heap_constant_no_hole::<UnionBigInt_2>(
        m as *mut CodeAssembler,
        cast::<Handle<UnionHeapNumberBigInt>, Handle<UnionBigInt_2>, UnionBigInt_2, UnionHeapNumberBigInt>(value),
    ))
}

/// Builds a CSA function that calls |target| function with given arguments
/// |number_of_iterations| times and checks that the stack pointer values before
/// the calls and after the calls are the same.
/// Then this new function is called multiple times.
pub unsafe fn call_function_with_stack_pointer_checks(
    isolate: *mut Isolate,
    mut expected_result: Handle<Object>,
    mut target: Handle<UnionHeapNumberBigInt>,
    mut receiver: Handle<UnionHeapNumberBigInt>,
    mut args: Handle<Smi>,
    mut args_6: Handle<Smi>,
    mut args_7: Handle<Smi>,
    mut args_8: Handle<Smi>,
) {
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            &JSTrampolineDescriptor::new().base.base.base,
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let mut context = CodeAssembler::parameter_context(
            m as *mut CodeAssembler,
            JSTrampolineDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() }),
        );
        // get_stack_pointer is available only when V8_CC_GNU is defined.
        let get_stack_ptr = CodeAssembler::external_constant(
            m as *mut CodeAssembler,
            ExternalReference::create_usize(
                rt::fn_address(get_stack_pointer as unsafe fn() -> usize),
                ExternalReferenceType::BUILTIN_CALL,
            ),
        );
        // CSA doesn't have instructions for reading current stack pointer value,
        // so we use a C function that returns address of its local variable.
        // This is a good-enough approximation for the stack pointer.
        let type_intptr = MachineType::IntPtr();
        let stack_pointer0 = CodeAssembler::unchecked_cast::<WordT>(
            m as *mut CodeAssembler,
            CodeAssembler::call_c_function_2(
                m as *mut CodeAssembler,
                get_stack_ptr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_intptr),
            ),
        );
        // CSA::call_c_function() aligns stack pointer before the call, so off-by one
        // errors will not be detected. In order to handle this we do the calls in a
        // loop in order to exaggerate the effect of potentially broken stack
        // pointer so that the get_stack_pointer function will be able to notice it.
        {
            rt::temp!(t, function_91);
            CodeStubAssembler::build_fast_loop(
                m,
                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 0),
                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 153),
                {
                    function_91::construct::<CallFunctionWithStackPointerChecksClosure>(
                        t.p(),
                        CallFunctionWithStackPointerChecksClosure {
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
                    t.live()
                },
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        let stack_pointer1 = CodeAssembler::unchecked_cast::<WordT>(
            m as *mut CodeAssembler,
            CodeAssembler::call_c_function_2(
                m as *mut CodeAssembler,
                get_stack_ptr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_intptr),
            ),
        );
        CodeStubAssembler::fast_check(
            m,
            CodeAssembler::word_equal(m as *mut CodeAssembler, stack_pointer0, stack_pointer1),
        );
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 42)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            1
        )
    );
    let mut result = DirectHandle::<Object>::new();
    for _ in 0..100i32 {
        result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), result.deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == *result");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionWithStackPointerChecksClosure {
    pub m: *mut CodeStubAssembler,
    pub context: *mut TNode<Context>,
    pub target: *mut Handle<UnionHeapNumberBigInt>,
    pub receiver: *mut Handle<UnionHeapNumberBigInt>,
    pub args_4: *mut Handle<Smi>,
    pub args_5: *mut Handle<Smi>,
    pub args_6: *mut Handle<Smi>,
    pub args_7: *mut Handle<Smi>,
    pub expected_result: *mut Handle<Object>,
}

impl CallFunctionWithStackPointerChecksClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let result = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_t_node_js_any::<Smi>(
            (*this).m,
            *(*this).context,
            make_constant_node_js_any((*this).m, *(*this).target),
            make_constant_node_js_any((*this).m, *(*this).receiver),
            make_constant_node_smi((*this).m, *(*this).args_4),
            make_constant_node_smi((*this).m, *(*this).args_5),
            make_constant_node_smi((*this).m, *(*this).args_6),
            make_constant_node_smi((*this).m, *(*this).args_7),
        ));
        CodeStubAssembler::fast_check(
            (*this).m,
            CodeStubAssembler::tagged_equal(
                (*this).m,
                TNode::<UnionObject>::from_t_node_object(result),
                TNode::<UnionObject>::from_t_node_object(make_constant_node_object(
                    (*this).m,
                    *(*this).expected_result,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
            ),
        );
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for CallFunctionWithStackPointerChecksClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        CallFunctionWithStackPointerChecksClosure::call(this, index)
    }
}

pub unsafe fn test_pop_and_return_constant() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            &JSTrampolineDescriptor::new().base.base.base,
            c"test".as_ptr()
        )
    );
    let formal_params: i32 = 0;
    let actual_params: i32 = 4 + kJSArgcReceiverSlots;
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        CodeStubAssembler::fast_check(
            m,
            CodeAssembler::word32_equal_word32_t(
                m as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(argc),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    m as *mut CodeAssembler,
                    actual_params,
                )),
            ),
        );
        let pop_count = actual_params;
        CodeAssembler::pop_and_return(
            m as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, pop_count as isize).to_node_ptr(),
            CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1234).to_node_ptr(),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            formal_params
        )
    );
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle::<UnionHeapNumberBigInt>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let expected_result = Handle::<Smi>::with_object_smi(Smi::from_int(1234), isolate);
    // Pass kActualParams arguments.
    call_function_with_stack_pointer_checks(
        isolate,
        Handle::<Object>::from_handle::<Smi>(expected_result),
        Handle::<UnionHeapNumberBigInt>::from_handle::<JSFunction>((*ft).function),
        receiver,
        Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(3), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(4), isolate),
    );
}

pub static REGISTER_TEST_POP_AND_RETURN_CONSTANT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_pop_and_return_constant() {
    CcTest::construct(
        REGISTER_TEST_POP_AND_RETURN_CONSTANT.p(),
        Some(test_pop_and_return_constant),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnConstant".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_CONSTANT.p());
}

pub unsafe fn test_pop_and_return_variable() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            &JSTrampolineDescriptor::new().base.base.base,
            c"test".as_ptr()
        )
    );
    let formal_params: i32 = 0;
    let actual_params: i32 = 4 + kJSArgcReceiverSlots;
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        CodeStubAssembler::fast_check(
            m,
            CodeAssembler::word32_equal_word32_t(
                m as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(argc),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    m as *mut CodeAssembler,
                    actual_params,
                )),
            ),
        );
        let pop_count = actual_params;
        CodeAssembler::pop_and_return(
            m as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, pop_count as isize).to_node_ptr(),
            CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1234).to_node_ptr(),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            formal_params
        )
    );
    // Now call this function multiple time also checking that the stack pointer
    // didn't change after the calls.
    let receiver = Handle::<UnionHeapNumberBigInt>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let expected_result = Handle::<Smi>::with_object_smi(Smi::from_int(1234), isolate);
    // Pass kActualParams arguments.
    call_function_with_stack_pointer_checks(
        isolate,
        Handle::<Object>::from_handle::<Smi>(expected_result),
        Handle::<UnionHeapNumberBigInt>::from_handle::<JSFunction>((*ft).function),
        receiver,
        Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(3), isolate),
        Handle::<Smi>::with_object_smi(Smi::from_int(4), isolate),
    );
}

pub static REGISTER_TEST_POP_AND_RETURN_VARIABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_pop_and_return_variable() {
    CcTest::construct(
        REGISTER_TEST_POP_AND_RETURN_VARIABLE.p(),
        Some(test_pop_and_return_variable),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopAndReturnVariable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_AND_RETURN_VARIABLE.p());
}

pub unsafe fn test_one_to_two_byte_string_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = StringBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    StringBuiltinsAssembler::copy_string_characters::<String>(
        m,
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_23_VALUE.p() }),
        ),
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_11_VALUE.p() }),
        ),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 5),
        StringEncoding::ONE_BYTE_ENCODING,
        StringEncoding::TWO_BYTE_ENCODING,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_smi(
            &raw mut (*m).base.base_code_assembler,
            Smi::from_int(0),
        )),
    );
    let string1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"abcde".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    let mut array: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2 = Factory::new_string_from_two_byte(
        Isolate::factory(isolate),
        array_vector::<u16, 5>(&raw mut array).to_u16_vector(),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call_with_arg1_string_string(ft, string1, string2);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _cmp = cmp_eq_impl_u8(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(0),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = cmp_eq_impl_u8(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(1),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = cmp_eq_impl_u8(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(2),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = cmp_eq_impl_u8(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(3),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = cmp_eq_impl_u8(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(4),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[4]"
    );
}

pub static REGISTER_TEST_ONE_TO_TWO_BYTE_STRING_COPY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_one_to_two_byte_string_copy() {
    CcTest::construct(
        REGISTER_TEST_ONE_TO_TWO_BYTE_STRING_COPY.p(),
        Some(test_one_to_two_byte_string_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"OneToTwoByteStringCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ONE_TO_TWO_BYTE_STRING_COPY.p());
}

pub unsafe fn test_one_to_one_byte_string_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = StringBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    StringBuiltinsAssembler::copy_string_characters::<String>(
        m,
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_138_VALUE.p() }),
        ),
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
        ),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 5),
        StringEncoding::ONE_BYTE_ENCODING,
        StringEncoding::ONE_BYTE_ENCODING,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_smi(
            &raw mut (*m).base.base_code_assembler,
            Smi::from_int(0),
        )),
    );
    let string1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"abcde".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2 = FactoryBase::<Factory>::new_string_from_one_byte(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        array_vector::<u8, 5>(&raw mut array).to_u8_vector(),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call_with_arg1_string_string(ft, string1, string2);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(0),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(1),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(2),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(3),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(4),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[4]"
    );
}

pub static REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_one_to_one_byte_string_copy() {
    CcTest::construct(
        REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY.p(),
        Some(test_one_to_one_byte_string_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"OneToOneByteStringCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY.p());
}

pub unsafe fn test_one_to_one_byte_string_copy_non_zero_start() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = StringBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    StringBuiltinsAssembler::copy_string_characters::<String>(
        m,
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() }),
        ),
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_58_VALUE.p() }),
        ),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 3),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 2),
        StringEncoding::ONE_BYTE_ENCODING,
        StringEncoding::ONE_BYTE_ENCODING,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_smi(
            &raw mut (*m).base.base_code_assembler,
            Smi::from_int(0),
        )),
    );
    let string1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"abcde".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    let mut array: [u8; 5] = [100, 101, 102, 103, 104];
    let string2 = FactoryBase::<Factory>::new_string_from_one_byte(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        array_vector::<u8, 5>(&raw mut array).to_u8_vector(),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call_with_arg1_string_string(ft, string1, string2);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(0),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = cmp_eq_impl_2(
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(1),
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqOneByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[4]"
    );
    let _cmp = cmp_eq_impl_i32_2(
        100,
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(_cmp, v8_fatal, c"100 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[0]");
    let _cmp = cmp_eq_impl_i32_2(
        101,
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(_cmp, v8_fatal, c"101 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[1]");
    let _cmp = cmp_eq_impl_i32_2(
        102,
        *SeqOneByteString::get_chars(
            cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(_cmp, v8_fatal, c"102 == Cast<SeqOneByteString>(string2)->GetChars(no_gc)[2]");
}

pub static REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY_NON_ZERO_START: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_one_to_one_byte_string_copy_non_zero_start() {
    CcTest::construct(
        REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY_NON_ZERO_START.p(),
        Some(test_one_to_one_byte_string_copy_non_zero_start),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"OneToOneByteStringCopyNonZeroStart".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ONE_TO_ONE_BYTE_STRING_COPY_NON_ZERO_START.p());
}

pub unsafe fn test_two_to_two_byte_string_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = StringBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    StringBuiltinsAssembler::copy_string_characters::<String>(
        m,
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() }),
        ),
        CodeAssembler::parameter_string(
            &raw mut (*m).base.base_code_assembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_22_VALUE.p() }),
        ),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 0),
        CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 5),
        StringEncoding::TWO_BYTE_ENCODING,
        StringEncoding::TWO_BYTE_ENCODING,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_smi(
            &raw mut (*m).base.base_code_assembler,
            Smi::from_int(0),
        )),
    );
    let mut array1: [u16; 5] = [2000, 2001, 2002, 2003, 2004];
    let string1 = Factory::new_string_from_two_byte(
        Isolate::factory(isolate),
        array_vector::<u16, 5>(&raw mut array1).to_u16_vector(),
        AllocationType::Young,
    )
    .to_handle_checked();
    let mut array2: [u16; 5] = [1000, 1001, 1002, 1003, 1004];
    let string2 = Factory::new_string_from_two_byte(
        Isolate::factory(isolate),
        array_vector::<u16, 5>(&raw mut array2).to_u16_vector(),
        AllocationType::Young,
    )
    .to_handle_checked();
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call_with_arg1_string_string(ft, string1, string2);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _cmp = cmp_eq_impl(
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(0),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[0] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[0]"
    );
    let _cmp = cmp_eq_impl(
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(1),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(1),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[1] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[1]"
    );
    let _cmp = cmp_eq_impl(
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(2),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(2),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[2] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[2]"
    );
    let _cmp = cmp_eq_impl(
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(3),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(3),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[3] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[3]"
    );
    let _cmp = cmp_eq_impl(
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string1).arrow().arrow(),
            no_gc,
        )
        .add(4),
        *SeqTwoByteString::get_chars(
            cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>(string2).arrow().arrow(),
            no_gc,
        )
        .add(4),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"Cast<SeqTwoByteString>(string1)->GetChars(no_gc)[4] == Cast<SeqTwoByteString>(string2)->GetChars(no_gc)[4]"
    );
}

pub static REGISTER_TEST_TWO_TO_TWO_BYTE_STRING_COPY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_two_to_two_byte_string_copy() {
    CcTest::construct(
        REGISTER_TEST_TWO_TO_TWO_BYTE_STRING_COPY.p(),
        Some(test_two_to_two_byte_string_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TwoToTwoByteStringCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TWO_TO_TWO_BYTE_STRING_COPY.p());
}

pub unsafe fn test_arguments() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            &JSTrampolineDescriptor::new().base.base.base,
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        rt::local!(arguments = CodeStubArguments::construct_int32_t(m, argc));
        CodeStubAssembler::fast_check(
            m,
            CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_js_any(CodeStubArguments::at_index_i32(arguments, 0)),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 12)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_132_VALUE.p() }),
            ),
        );
        CodeStubAssembler::fast_check(
            m,
            CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_js_any(CodeStubArguments::at_index_i32(arguments, 1)),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 13)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_97_VALUE.p() }),
            ),
        );
        CodeStubAssembler::fast_check(
            m,
            CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_js_any(CodeStubArguments::at_index_i32(arguments, 2)),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 14)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_120_VALUE.p() }),
            ),
        );
        CodeStubArguments::pop_and_return(arguments, CodeStubArguments::get_receiver(arguments));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    let mut result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi_smi_smi_3(
            ft,
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
        )
        .to_handle_checked(),
    );
    // When calling with undefined object as the receiver, the call_function
    // builtin swaps it to the global proxy object.
    let _cmp =
        cmp_eq_impl_tagged_object::<JSGlobalProxy>(Isolate::global_proxy(isolate).deref(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi_smi_smi_2(
            ft,
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
        )
        .to_handle_checked(),
    );
    let _cmp =
        cmp_eq_impl_tagged_object::<JSGlobalProxy>(Isolate::global_proxy(isolate).deref(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*isolate->global_proxy() == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi_smi_smi(
            ft,
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(16), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(17), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(18), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(19), isolate),
        )
        .to_handle_checked(),
    );
    let _cmp =
        cmp_eq_impl_tagged_object::<JSGlobalProxy>(Isolate::global_proxy(isolate).deref(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*isolate->global_proxy() == *result");
}

pub static REGISTER_TEST_ARGUMENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_arguments() {
    CcTest::construct(
        REGISTER_TEST_ARGUMENTS.p(),
        Some(test_arguments),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"Arguments".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARGUMENTS.p());
}

pub unsafe fn test_arguments_for_each() {
    let isolate = CcTest::init_isolate_once();
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            &JSTrampolineDescriptor::new().base.base.base,
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            m as *mut CodeAssembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        rt::local!(arguments = CodeStubArguments::construct_int32_t(m, argc));
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            sum = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                m as *mut CodeAssembler
            )
        );
        let list = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[sum as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size: 1,
            },
            CodeAssembler::zone(m as *const CodeAssembler),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(sum, CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0));
        {
            rt::temp!(t, function_104);
            function_104::construct::<TestArgumentsForEachClosure>(t.p(), TestArgumentsForEachClosure { sum, m });
            CodeStubArguments::for_each_code_assembler_variable(
                arguments,
                &raw const list,
                t.live(),
                TNode::<IntPtrT>::new(),
                TNode::<IntPtrT>::new(),
            );
        }
        CodeStubArguments::pop_and_return(
            arguments,
            TNode::<UnionHeapNumberBigInt>::from_t_node_smi(TypedCodeAssemblerVariable::<Smi>::value(sum)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    let mut result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi_smi_smi_3(
            ft,
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(12 + 13 + 14), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(12 + 13 + 14) == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi_smi_smi_2(
            ft,
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(12 + 13 + 14 + 15), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(12 + 13 + 14 + 15) == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi_smi_smi(
            ft,
            Handle::<Smi>::with_object_smi(Smi::from_int(12), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(13), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(14), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(15), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(16), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(17), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(18), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(19), isolate),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(12 + 13 + 14 + 15 + 16 + 17 + 18 + 19) == *result");
}

pub static REGISTER_TEST_ARGUMENTS_FOR_EACH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_arguments_for_each() {
    CcTest::construct(
        REGISTER_TEST_ARGUMENTS_FOR_EACH.p(),
        Some(test_arguments_for_each),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ArgumentsForEach".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARGUMENTS_FOR_EACH.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArgumentsForEachClosure {
    pub sum: *mut TypedCodeAssemblerVariable<Smi>,
    pub m: *mut CodeStubAssembler,
}

impl TestArgumentsForEachClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        TypedCodeAssemblerVariable::<Smi>::assign(
            (*this).sum,
            CodeStubAssembler::smi_add(
                (*this).m,
                TypedCodeAssemblerVariable::<Smi>::value((*this).sum),
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    (*this).m as *mut CodeAssembler,
                    arg,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
    }
}

impl Call_2<TNode<Object>> for TestArgumentsForEachClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: TNode<Object>) { TestArgumentsForEachClosure::call(this, arg) }
}

pub unsafe fn test_is_debug_active() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    rt::object!(
        if_active = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
    );
    rt::object!(
        if_not_active = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
    );
    CodeAssembler::branch_integral_t(
        m as *mut CodeAssembler,
        TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_debug_active(m)),
        if_active,
        if_not_active,
        BranchHint::None,
    );
    CodeStubAssembler::bind(m, if_active);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(m)),
    );
    CodeStubAssembler::bind(m, if_not_active);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(m)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check!(!Debug::is_active(Isolate::debug(isolate)), c"!isolate->debug()->is_active()");
    let mut result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    let debug_is_active = ExternalReference::address(&ExternalReference::debug_is_active_address(isolate)) as *mut bool;
    // Cheat to enable debug (TODO: do this properly).
    *debug_is_active = true;
    result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
    let _cmp = cmp_eq_impl_read_only_tagged_object::<True>(
        ReadOnlyRoots::from_isolate(isolate).true_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    // Reset debug mode.
    *debug_is_active = false;
}

pub static REGISTER_TEST_IS_DEBUG_ACTIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_debug_active() {
    CcTest::construct(
        REGISTER_TEST_IS_DEBUG_ACTIVE.p(),
        Some(test_is_debug_active),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsDebugActive".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let _cmp = cmp_lt_impl_usize(old, SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD);
    rt::check!(_cmp, v8_fatal, c"old < kShortBuiltinCallsOldSpaceSizeThreshold");
    // If the physical memory is >= kPhysicalMemoryThreshold then the old space
    // size must be below the kShortBuiltinCallsOldSpaceThreshold.
    old = Heap::old_generation_size_from_physical_memory(physical_memory_threshold);
    let _cmp = cmp_ge_impl(old, SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD);
    rt::check!(_cmp, v8_fatal, c"old >= kShortBuiltinCallsOldSpaceSizeThreshold");
    old = Heap::old_generation_size_from_physical_memory(physical_memory_threshold + MB as usize);
    let _cmp = cmp_ge_impl(old, SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD);
    rt::check!(_cmp, v8_fatal, c"old >= kShortBuiltinCallsOldSpaceSizeThreshold");
}

pub static REGISTER_TEST_SHORT_BUILTIN_CALLS_THRESHOLD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_short_builtin_calls_threshold() {
    CcTest::construct(
        REGISTER_TEST_SHORT_BUILTIN_CALLS_THRESHOLD.p(),
        Some(test_short_builtin_calls_threshold),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ShortBuiltinCallsThreshold".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHORT_BUILTIN_CALLS_THRESHOLD.p());
}

pub unsafe fn test_call_builtin() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let receiver = CodeAssembler::parameter_object(
        &raw mut (*m).base.base_code_assembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_81_VALUE.p() }),
    );
    let name = CodeAssembler::parameter_name(
        &raw mut (*m).base.base_code_assembler,
        2,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
    );
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let value = CodeAssembler::call_builtin::<Object, Name, Object>(
        &raw mut (*m).base.base_code_assembler,
        builtin::GetProperty,
        TNode::<Object>::from_t_node_context(context),
        receiver,
        name,
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, value);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let factory = Isolate::factory(isolate);
    let name = Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ));
    let value =
        DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    let object = Factory::new_js_object_with_null_proto(factory);
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        DirectHandle::<Name>::from_handle(name),
        value,
        NONE,
    );
    let result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_js_object(ft, object, name).to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_object(value.deref_object(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*value == *result");
}

pub static REGISTER_TEST_CALL_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_call_builtin() {
    CcTest::construct(
        REGISTER_TEST_CALL_BUILTIN.p(),
        Some(test_call_builtin),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CallBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CALL_BUILTIN.p());
}

pub unsafe fn test_tail_call_builtin() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let receiver = CodeAssembler::parameter_object(
        &raw mut (*m).base.base_code_assembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() }),
    );
    let name = CodeAssembler::parameter_name(
        &raw mut (*m).base.base_code_assembler,
        2,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_156_VALUE.p() }),
    );
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    CodeAssembler::tail_call_builtin_builtin::<Object, Name>(
        &raw mut (*m).base.base_code_assembler,
        builtin::GetProperty,
        TNode::<Object>::from_t_node_context(context),
        receiver,
        name,
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let factory = Isolate::factory(isolate);
    let name = Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ));
    let value =
        DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(153).base), isolate);
    let object = Factory::new_js_object_with_null_proto(factory);
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(object),
        DirectHandle::<Name>::from_handle(name),
        value,
        NONE,
    );
    let result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_js_object(ft, object, name).to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_object(value.deref_object(), result.deref_object());
    rt::check!(_cmp, v8_fatal, c"*value == *result");
}

pub static REGISTER_TEST_TAIL_CALL_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tail_call_builtin() {
    CcTest::construct(
        REGISTER_TEST_TAIL_CALL_BUILTIN.p(),
        Some(test_tail_call_builtin),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TailCallBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TAIL_CALL_BUILTIN.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendJSArrayCodeStubAssembler {
    pub base: CodeStubAssembler,
    pub kind: ElementsKind,
}

impl AppendJSArrayCodeStubAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, kind: ElementsKind) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        (*this).kind = kind;
    }

    #[inline]
    pub unsafe fn test_append_js_array_impl(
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
        let array = Factory::new_js_array_elements_kind(
            Isolate::factory(isolate),
            (*this).kind,
            2,
            initial_size as u32,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            AllocationType::Young,
        );
        Object::set_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_array(array),
            0,
            DirectHandle::<Object>::from_direct_handle_smi(DirectHandle::<Smi>::with_object_smi(
                Smi::from_int(1),
                isolate,
            )),
            ShouldThrow::DontThrow,
        )
        .check();
        Object::set_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_array(array),
            1,
            DirectHandle::<Object>::from_direct_handle_smi(DirectHandle::<Smi>::with_object_smi(
                Smi::from_int(2),
                isolate,
            )),
            ShouldThrow::DontThrow,
        )
        .check();
        rt::local!(
            args = CodeStubArguments::construct(
                this as *mut CodeStubAssembler,
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    (Self::NUM_PARAMS + kJSArgcReceiverSlots) as isize
                )
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            arg_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            arg_index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        let length = CodeStubAssembler::build_append_js_array_code_stub_arguments(
            this as *mut CodeStubAssembler,
            (*this).kind,
            CodeAssembler::heap_constant_no_hole::<JSArray>(&raw mut (*this).base.base_code_assembler, array),
            args,
            arg_index,
            bailout,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_smi(length));
        bind!(this, bailout);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                this as *mut CodeStubAssembler,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(arg_index),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 2),
                ),
            )),
        );
        rt::object!(
            ft = FunctionTester::construct_with_code(
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(csa_tester)),
                Self::NUM_PARAMS
            )
        );
        let result = DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_object_object_object_2(ft, o1, o2, o3, o4).to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            (*this).kind,
            JSObject::get_elements_kind(array.arrow().arrow() as *const JSObject),
        );
        rt::check!(_cmp, v8_fatal, c"kind_ == array->GetElementsKind()");
        check_eq!(
            result_size,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
            c"result_size == i::Cast<Smi>(*result).value()"
        );
        check_eq!(
            result_size,
            Smi::to_int(JSArray::length(array.arrow().arrow()).base),
            c"result_size == Smi::ToInt(array->length())"
        );
        let mut obj = DirectHandle::<Object>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::<JSReceiver>::from_handle_js_array(array), 2)
                .to_handle_checked(),
        );
        let undefined_value = DirectHandle::<HeapObject>::with_object_heap_object(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base,
            isolate,
        );
        let _cmp = cmp_eq_impl_object(
            if result_size < 3 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o1.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 3 ? *undefined_value : *o1 == *obj");
        obj = DirectHandle::<Object>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::<JSReceiver>::from_handle_js_array(array), 3)
                .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_object(
            if result_size < 4 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o2.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 4 ? *undefined_value : *o2 == *obj");
        obj = DirectHandle::<Object>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::<JSReceiver>::from_handle_js_array(array), 4)
                .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_object(
            if result_size < 5 {
                TaggedObject::from_tagged_impl(undefined_value.deref_heap_object().base)
            } else {
                o3.deref_object()
            },
            obj.deref_object(),
        );
        rt::check!(_cmp, v8_fatal, c"result_size < 5 ? *undefined_value : *o3 == *obj");
        obj = DirectHandle::<Object>::from_handle(
            JSReceiver::get_element(isolate, DirectHandle::<JSReceiver>::from_handle_js_array(array), 5)
                .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_object(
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
        isolate: *mut Isolate,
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
                c"test".as_ptr()
            )
        );
        rt::object!(m = Self::construct(CodeAssemblerTester::state(asm_tester), kind));
        Self::test_append_js_array_impl(
            m,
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

impl rt::Destroy for AppendJSArrayCodeStubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AppendJSArrayCodeStubAssembler) { AppendJSArrayCodeStubAssembler::destroy(this) }
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_element() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT.p(),
        Some(test_build_append_js_array_fast_element),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastElement".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT_GROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_element_grow() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT_GROW.p(),
        Some(test_build_append_js_array_fast_element_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastElementGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_ELEMENT_GROW.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_smi_element() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT.p(),
        Some(test_build_append_js_array_fast_smi_element),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElement".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_GROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_smi_element_grow() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_GROW.p(),
        Some(test_build_append_js_array_fast_smi_element_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElementGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_GROW.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_smi_element_object() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT.p(),
        Some(test_build_append_js_array_fast_smi_element_object),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElementObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT_GROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_smi_element_object_grow() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT_GROW.p(),
        Some(test_build_append_js_array_fast_smi_element_object_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastSmiElementObjectGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_SMI_ELEMENT_OBJECT_GROW.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_double_elements() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS.p(),
        Some(test_build_append_js_array_fast_double_elements),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastDoubleElements".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_GROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_double_elements_grow() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_GROW.p(),
        Some(test_build_append_js_array_fast_double_elements_grow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastDoubleElementsGrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_GROW.p());
}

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

pub static REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_build_append_js_array_fast_double_elements_object() {
    CcTest::construct(
        REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_OBJECT.p(),
        Some(test_build_append_js_array_fast_double_elements_object),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BuildAppendJSArrayFastDoubleElementsObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILD_APPEND_JS_ARRAY_FAST_DOUBLE_ELEMENTS_OBJECT.p());
}

pub unsafe fn custom_promise_hook_plain(p0: i32, p1: usize, p2: usize) {
    custom_promise_hook(PromiseHookType::promise_hook_type(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn custom_promise_hook(type_: PromiseHookType, promise: Local<Promise>, parent_promise: Local<Value>) {}

pub unsafe fn test_is_promise_hook_enabled() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
            m,
            CodeStubAssembler::is_isolate_promise_hook_enabled_or_has_async_event_delegate(m),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    Isolate::set_promise_hook(isolate, Some(custom_promise_hook_plain));
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<True>(
        ReadOnlyRoots::from_isolate(isolate).true_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    Isolate::set_promise_hook(isolate, None);
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

pub static REGISTER_TEST_IS_PROMISE_HOOK_ENABLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_promise_hook_enabled() {
    CcTest::construct(
        REGISTER_TEST_IS_PROMISE_HOOK_ENABLED.p(),
        Some(test_is_promise_hook_enabled),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsPromiseHookEnabled".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_PROMISE_HOOK_ENABLED.p());
}

pub unsafe fn test_new_js_promise() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_2(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, TNode::<Object>::from_t_node_js_promise(promise));
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    check!(is_js_promise(result.deref_object()), c"IsJSPromise(*result)");
}

pub static REGISTER_TEST_NEW_JS_PROMISE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_new_js_promise() {
    CcTest::construct(
        REGISTER_TEST_NEW_JS_PROMISE.p(),
        Some(test_new_js_promise),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewJSPromise".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_JS_PROMISE.p());
}

pub unsafe fn test_new_js_promise2() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_3(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        PromiseState::Rejected,
        TNode::<UnionHeapNumberBigInt>::from_t_node_smi(CodeAssembler::smi_constant_i32(
            &raw mut (*m).base.base_code_assembler,
            1,
        )),
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, TNode::<Object>::from_t_node_js_promise(promise));
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    check!(is_js_promise(result.deref_object()), c"IsJSPromise(*result)");
    let js_promise = cast::<DirectHandle<Object>, DirectHandle<JSPromise>, JSPromise, Object>(result);
    let _cmp = cmp_eq_impl_promise_state(PromiseState::Rejected, JSPromise::status(js_promise.arrow().arrow().arrow()));
    rt::check!(_cmp, v8_fatal, c"v8::Promise::kRejected == js_promise->status()");
    let _cmp = cmp_eq_impl_smi_object(Smi::from_int(1), JSPromise::result(js_promise.arrow().arrow().arrow()));
    rt::check!(_cmp, v8_fatal, c"Smi::FromInt(1) == js_promise->result()");
    check!(!JSPromise::has_handler(js_promise.arrow().arrow().arrow()), c"!js_promise->has_handler()");
}

pub static REGISTER_TEST_NEW_JS_PROMISE2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_new_js_promise2() {
    CcTest::construct(
        REGISTER_TEST_NEW_JS_PROMISE2.p(),
        Some(test_new_js_promise2),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewJSPromise2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_JS_PROMISE2.p());
}

pub unsafe fn test_is_symbol() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let symbol = CodeAssembler::parameter_heap_object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_108_VALUE.p() }),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
            m,
            TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                &raw mut (*m).base_torque_generated_exported_macros_assembler,
                symbol,
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_symbol(ft, Factory::new_symbol(Isolate::factory(isolate), AllocationType::Old))
            .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<True>(
        ReadOnlyRoots::from_isolate(isolate).true_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_internalized_string(
            ft,
            FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

pub static REGISTER_TEST_IS_SYMBOL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_symbol() {
    CcTest::construct(
        REGISTER_TEST_IS_SYMBOL.p(),
        Some(test_is_symbol),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsSymbol".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_SYMBOL.p());
}

pub unsafe fn test_is_private_symbol() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let symbol = CodeAssembler::parameter_heap_object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_72_VALUE.p() }),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
            m,
            TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*m).base_torque_generated_exported_macros_assembler,
                symbol,
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_symbol(ft, Factory::new_symbol(Isolate::factory(isolate), AllocationType::Old))
            .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_internalized_string(
            ft,
            FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
    result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_symbol(
            ft,
            Factory::new_private_symbol(Isolate::factory(isolate), AllocationType::Old),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<True>(
        ReadOnlyRoots::from_isolate(isolate).true_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).true_value() == *result");
}

pub static REGISTER_TEST_IS_PRIVATE_SYMBOL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_private_symbol() {
    CcTest::construct(
        REGISTER_TEST_IS_PRIVATE_SYMBOL.p(),
        Some(test_is_private_symbol),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsPrivateSymbol".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_PRIVATE_SYMBOL.p());
}

pub unsafe fn test_promise_has_handler() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
            m as *mut CodeStubAssembler,
            TorqueGeneratedExportedMacrosAssembler::PromiseHasHandler(
                &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
                promise,
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        result.deref_object(),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).false_value() == *result");
}

pub static REGISTER_TEST_PROMISE_HAS_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_promise_has_handler() {
    CcTest::construct(
        REGISTER_TEST_PROMISE_HAS_HANDLER.p(),
        Some(test_promise_has_handler),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PromiseHasHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROMISE_HAS_HANDLER.p());
}

pub unsafe fn test_create_promise_resolving_functions_context() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let native_context = CodeStubAssembler::load_native_context(m as *mut CodeStubAssembler, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    let promise_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctionsContext(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        promise,
        CodeAssembler::boolean_constant(&raw mut (*m).base.base_code_assembler, false),
        native_context,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_context(promise_context),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
    check!(is_context(result.deref_object()), c"IsContext(*result)");
    let context_js = cast::<DirectHandle<Object>, DirectHandle<Context>, Context, Object>(result);
    let _cmp = cmp_eq_impl_object_tagged::<ScopeInfo>(
        Isolate::root(isolate, RootIndex::EmptyScopeInfo),
        Context::scope_info(context_js.arrow().arrow().arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = cmp_eq_impl_tagged_tagged::<NativeContext, NativeContext>(
        Isolate::native_context(isolate).deref(),
        Context::native_context(context_js.arrow().arrow().arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"*isolate->native_context() == context_js->native_context()");
    check!(
        is_js_promise(Context::get_no_cell(
            context_js.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32
        )),
        c"IsJSPromise( context_js->GetNoCell(PromiseBuiltins::kPromiseIfNotResolvedSlot))"
    );
    let _cmp = cmp_eq_impl_read_only_tagged_object::<False>(
        ReadOnlyRoots::from_isolate(isolate).false_value(),
        Context::get_no_cell(context_js.arrow().arrow().arrow(), PromiseBuiltins::DEBUG_EVENT_SLOT as i32),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"ReadOnlyRoots(isolate).false_value() == context_js->GetNoCell(PromiseBuiltins::kDebugEventSlot)"
    );
}

pub static REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_create_promise_resolving_functions_context() {
    CcTest::construct(
        REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS_CONTEXT.p(),
        Some(test_create_promise_resolving_functions_context),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CreatePromiseResolvingFunctionsContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS_CONTEXT.p());
}

pub unsafe fn test_create_promise_resolving_functions() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let native_context = CodeStubAssembler::load_native_context(m as *mut CodeStubAssembler, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    let funcs = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctions(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        promise,
        CodeAssembler::boolean_constant(&raw mut (*m).base.base_code_assembler, false),
        native_context,
    );
    let resolve = funcs.resolve;
    let reject = funcs.reject;
    let size = CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 2);
    let arr =
        <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
            FixedArrayBase,
        >(
            &raw mut (*m).base.base_code_assembler,
            CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                m as *mut CodeStubAssembler,
                ElementsKind::PACKED_ELEMENTS,
                size,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
            ),
            rt::EMPTY.as_ptr(),
        ));
    CodeStubAssembler::store_fixed_array_element_object(
        m as *mut CodeStubAssembler,
        arr,
        0,
        TNode::<Object>::from_t_node_js_function(resolve),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
        CheckBounds::Always,
    );
    CodeStubAssembler::store_fixed_array_element_object(
        m as *mut CodeStubAssembler,
        arr,
        1,
        TNode::<Object>::from_t_node_js_function(reject),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
        CheckBounds::Always,
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, TNode::<Object>::from_t_node_fixed_array(arr));
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result_obj = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    check!(is_fixed_array(result_obj.deref_object()), c"IsFixedArray(*result_obj)");
    let result_arr = cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(result_obj);
    check!(
        is_js_function(<TaggedArrayBase<FixedArray, Object>>::get(
            result_arr.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        )),
        c"IsJSFunction(result_arr->get(0))"
    );
    check!(
        is_js_function(<TaggedArrayBase<FixedArray, Object>>::get(
            result_arr.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        c"IsJSFunction(result_arr->get(1))"
    );
}

pub static REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_create_promise_resolving_functions() {
    CcTest::construct(
        REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS.p(),
        Some(test_create_promise_resolving_functions),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CreatePromiseResolvingFunctions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CREATE_PROMISE_RESOLVING_FUNCTIONS.p());
}

pub unsafe fn test_new_elements_capacity() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
            m,
            CodeStubAssembler::calculate_new_elements_capacity::<IntPtrT>(
                m,
                CodeStubAssembler::smi_untag(
                    m,
                    CodeAssembler::parameter::<Smi>(
                        m as *mut CodeAssembler,
                        1,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_41_VALUE.p() }),
                    ),
                ),
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    let mut result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1025), isolate);
    result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
}

pub static REGISTER_TEST_NEW_ELEMENTS_CAPACITY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_new_elements_capacity() {
    CcTest::construct(
        REGISTER_TEST_NEW_ELEMENTS_CAPACITY.p(),
        Some(test_new_elements_capacity),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewElementsCapacity".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_ELEMENTS_CAPACITY.p());
}

pub unsafe fn test_new_elements_capacity_smi() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::calculate_new_elements_capacity::<Smi>(
            m,
            CodeAssembler::unchecked_parameter::<Smi>(m as *mut CodeAssembler, 1),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut test_value = Handle::<Smi>::with_object_smi(Smi::from_int(0), isolate);
    let mut result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
    test_value = Handle::<Smi>::with_object_smi(Smi::from_int(1025), isolate);
    result_obj = FunctionTester::call_checked_smi::<Smi>(ft, test_value).deref_smi();
    check_eq!(
        result_obj.value(),
        JSObject::new_elements_capacity(test_value.deref_smi().value() as u32) as i32,
        c"result_obj.value() == static_cast<int>(JSObject::NewElementsCapacity((*test_value).value()))"
    );
}

pub static REGISTER_TEST_NEW_ELEMENTS_CAPACITY_SMI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_new_elements_capacity_smi() {
    CcTest::construct(
        REGISTER_TEST_NEW_ELEMENTS_CAPACITY_SMI.p(),
        Some(test_new_elements_capacity_smi),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewElementsCapacitySmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_ELEMENTS_CAPACITY_SMI.p());
}

pub unsafe fn test_allocate_root_function_with_context() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let native_context = CodeStubAssembler::load_native_context(m as *mut CodeStubAssembler, context);
    let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    let promise_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseResolvingFunctionsContext(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        context,
        promise,
        CodeAssembler::boolean_constant(&raw mut (*m).base.base_code_assembler, false),
        native_context,
    );
    let resolve = CodeStubAssembler::allocate_root_function_with_context_root_index(
        m as *mut CodeStubAssembler,
        RootIndex::PromiseCapabilityDefaultResolveSharedFun,
        promise_context,
        optional::<TNode<NativeContext>>::from_v_2(native_context),
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, TNode::<Object>::from_t_node_js_function(resolve));
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result_obj = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    check!(is_js_function(result_obj.deref_object()), c"IsJSFunction(*result_obj)");
    let fun = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(result_obj);
    let _cmp = cmp_eq_impl_read_only_tagged_tagged::<PropertyArray, PropertyArray>(
        ReadOnlyRoots::from_isolate(isolate).empty_property_array(),
        JSReceiver::property_array(fun.arrow().arrow().arrow() as *const JSReceiver),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).empty_property_array() == fun->property_array()");
    let _cmp = cmp_eq_impl_read_only_tagged_tagged::<FixedArray, FixedArrayBase>(
        ReadOnlyRoots::from_isolate(isolate).empty_fixed_array(),
        JSObject::elements(fun.arrow().arrow().arrow() as *const JSObject),
    );
    rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(isolate).empty_fixed_array() == fun->elements()");
    let _cmp = cmp_eq_impl_tagged_tagged::<FeedbackCell, FeedbackCell>(
        FactoryBase::<Factory>::many_closures_cell::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            .deref(),
        JSFunction::raw_feedback_cell(fun.arrow().arrow().arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"*isolate->factory()->many_closures_cell() == fun->raw_feedback_cell()");
    check!(!JSFunction::has_prototype_slot(fun.arrow().arrow().arrow()), c"!fun->has_prototype_slot()");
    let _cmp = cmp_eq_impl_tagged_tagged::<SharedFunctionInfo, SharedFunctionInfo>(
        Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate)).deref(),
        JSFunction::shared(fun.arrow().arrow().arrow()),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == fun->shared()"
    );
    let _cmp = cmp_eq_impl_tagged_tagged::<Code, Code>(
        SharedFunctionInfo::get_code(
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        ),
        JSFunction::code(fun.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
    );
    rt::check!(_cmp, v8_fatal, c"isolate->factory() ->promise_capability_default_resolve_shared_fun() ->GetCode(isolate) == fun->code(isolate)");
}

pub static REGISTER_TEST_ALLOCATE_ROOT_FUNCTION_WITH_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocate_root_function_with_context() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATE_ROOT_FUNCTION_WITH_CONTEXT.p(),
        Some(test_allocate_root_function_with_context),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"AllocateRootFunctionWithContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATE_ROOT_FUNCTION_WITH_CONTEXT.p());
}

pub unsafe fn test_create_promise_get_capabilities_executor_context() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let native_context = CodeStubAssembler::load_native_context(m as *mut CodeStubAssembler, context);
    let capability = TorqueGeneratedExportedMacrosAssembler::CreatePromiseCapability(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        TNodeJSReceiver::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
        TNodeJSFunctionUndefined::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
        TNodeJSFunctionUndefined::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    let executor_context = TorqueGeneratedExportedMacrosAssembler::CreatePromiseCapabilitiesExecutorContext(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        native_context,
        capability,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_context(executor_context),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result_obj = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_undefined(
            ft,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
        .to_handle_checked(),
    );
    check!(is_context(result_obj.deref_object()), c"IsContext(*result_obj)");
    let context_js = cast::<DirectHandle<Object>, DirectHandle<Context>, Context, Object>(result_obj);
    let _cmp = cmp_eq_impl_13::<FunctionContextSlot, i32>(
        PromiseBuiltins::CAPABILITIES_CONTEXT_LENGTH,
        Context::length(context_js.arrow().arrow().arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"PromiseBuiltins::kCapabilitiesContextLength == context_js->length()");
    let _cmp = cmp_eq_impl_object_tagged::<ScopeInfo>(
        Isolate::root(isolate, RootIndex::EmptyScopeInfo),
        Context::scope_info(context_js.arrow().arrow().arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == context_js->scope_info()");
    let _cmp = cmp_eq_impl_tagged_tagged::<NativeContext, NativeContext>(
        Isolate::native_context(isolate).deref(),
        Context::native_context(context_js.arrow().arrow().arrow()),
    );
    rt::check!(_cmp, v8_fatal, c"*isolate->native_context() == context_js->native_context()");
    check!(
        is_promise_capability(Context::get_no_cell(
            context_js.arrow().arrow().arrow(),
            PromiseBuiltins::CAPABILITY_SLOT as i32
        )),
        c"IsPromiseCapability( context_js->GetNoCell(PromiseBuiltins::kCapabilitySlot))"
    );
}

pub static REGISTER_TEST_CREATE_PROMISE_GET_CAPABILITIES_EXECUTOR_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_create_promise_get_capabilities_executor_context() {
    CcTest::construct(
        REGISTER_TEST_CREATE_PROMISE_GET_CAPABILITIES_EXECUTOR_CONTEXT.p(),
        Some(test_create_promise_get_capabilities_executor_context),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CreatePromiseGetCapabilitiesExecutorContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CREATE_PROMISE_GET_CAPABILITIES_EXECUTOR_CONTEXT.p());
}

pub unsafe fn test_new_promise_capability() {
    let isolate = CcTest::init_isolate_once();
    {
        // Builtin Promise
        let num_params: i32 = 0;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
        let native_context = CodeStubAssembler::load_native_context(m as *mut CodeStubAssembler, context);
        let promise_constructor = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::PROMISE_FUNCTION_INDEX as i32,
        );
        let debug_event =
            TNode::<True>::from_t_node_read_only(CodeStubAssembler::true_constant(m as *mut CodeStubAssembler));
        let capability = CodeAssembler::call_builtin::<Object, True, Object>(
            &raw mut (*m).base.base_code_assembler,
            builtin::NewPromiseCapability,
            TNode::<Object>::from_t_node_context(context),
            promise_constructor,
            debug_event,
        );
        CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, capability);
        rt::object!(
            ft = FunctionTester::construct_with_code(
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        let result_obj = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
        check!(is_promise_capability(result_obj.deref_object()), c"IsPromiseCapability(*result_obj)");
        let result =
            cast::<DirectHandle<Object>, DirectHandle<PromiseCapability>, PromiseCapability, Object>(result_obj);
        check!(
            is_js_promise_heap_object(PromiseCapability::promise(result.arrow().arrow().arrow()).base),
            c"IsJSPromise(result->promise())"
        );
        check!(
            is_js_function(PromiseCapability::resolve(result.arrow().arrow().arrow()).base),
            c"IsJSFunction(result->resolve())"
        );
        check!(
            is_js_function(PromiseCapability::reject(result.arrow().arrow().arrow()).base),
            c"IsJSFunction(result->reject())"
        );
        let _cmp = cmp_eq_impl_tagged_tagged::<SharedFunctionInfo, SharedFunctionInfo>(
            Factory::promise_capability_default_reject_shared_fun(Isolate::factory(isolate)).deref(),
            JSFunction::shared(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionHeapNumberBigInt,
                >(PromiseCapability::reject(result.arrow().arrow().arrow()))
                .arrow(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*isolate->factory()->promise_capability_default_reject_shared_fun() == Cast<JSFunction>(result->reject())->shared()");
        let _cmp = cmp_eq_impl_tagged_tagged::<SharedFunctionInfo, SharedFunctionInfo>(
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(isolate)).deref(),
            JSFunction::shared(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionHeapNumberBigInt,
                >(PromiseCapability::resolve(result.arrow().arrow().arrow()))
                .arrow(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*isolate->factory()->promise_capability_default_resolve_shared_fun() == Cast<JSFunction>(result->resolve())->shared()");
        let mut callbacks: [Handle<JSFunction>; 2] = [
            handle::<Tagged<JSFunction>, JSFunction>(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionHeapNumberBigInt,
                >(PromiseCapability::resolve(result.arrow().arrow().arrow())),
                isolate,
            ),
            handle::<Tagged<JSFunction>, JSFunction>(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionHeapNumberBigInt,
                >(PromiseCapability::reject(result.arrow().arrow().arrow())),
                isolate,
            ),
        ];
        for callback in rt::each_in(&raw mut callbacks) {
            let callback_context = DirectHandle::<Context>::with_object(
                cast::<Tagged<Context>, Tagged<Context>, Context, Context>(JSFunction::context(
                    (*callback).arrow().arrow(),
                )),
                isolate,
            );
            let _cmp = cmp_eq_impl_object_tagged::<ScopeInfo>(
                Isolate::root(isolate, RootIndex::EmptyScopeInfo),
                Context::scope_info(callback_context.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"isolate->root(RootIndex::kEmptyScopeInfo) == callback_context->scope_info()");
            let _cmp = cmp_eq_impl_tagged_tagged::<NativeContext, NativeContext>(
                Isolate::native_context(isolate).deref(),
                Context::native_context(callback_context.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"*isolate->native_context() == callback_context->native_context()");
            let _cmp = cmp_eq_impl_13::<PromiseResolvingFunctionContextSlot, i32>(
                PromiseBuiltins::PROMISE_CONTEXT_LENGTH,
                Context::length(callback_context.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"PromiseBuiltins::kPromiseContextLength == callback_context->length()");
            let _cmp = logging::cmp_eq_impl_object(
                Context::get_no_cell(
                    callback_context.arrow().arrow().arrow(),
                    PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32,
                ),
                PromiseCapability::promise(result.arrow().arrow().arrow()),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"callback_context->GetNoCell( PromiseBuiltins::kPromiseIfNotResolvedSlot) == result->promise()"
            );
        }
    }
    {
        // Custom Promise
        let num_params: i32 = 1;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::object!(m = PromiseBuiltinsAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
        let constructor = CodeAssembler::parameter_object(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_98_VALUE.p() }),
        );
        let debug_event =
            TNode::<True>::from_t_node_read_only(CodeStubAssembler::true_constant(m as *mut CodeStubAssembler));
        let capability = CodeAssembler::call_builtin::<Object, True, Object>(
            &raw mut (*m).base.base_code_assembler,
            builtin::NewPromiseCapability,
            TNode::<Object>::from_t_node_context(context),
            constructor,
            debug_event,
        );
        CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, capability);
        rt::object!(
            ft = FunctionTester::construct_with_code(
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        let constructor_fn = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(Utils::open_handle_data(Local::<Value>::deref(&compile_run_str(c"(function FakePromise(executor) {  var self = this;  function resolve(value) { self.resolvedValue = value; }  function reject(reason) { self.rejectedReason = reason; }  executor(resolve, reject);})".as_ptr())) as *const Data));
        let result_obj = DirectHandle::<Object>::from_handle(
            FunctionTester::call_with_arg1_js_function(ft, constructor_fn).to_handle_checked(),
        );
        check!(is_promise_capability(result_obj.deref_object()), c"IsPromiseCapability(*result_obj)");
        let result =
            cast::<DirectHandle<Object>, DirectHandle<PromiseCapability>, PromiseCapability, Object>(result_obj);
        check!(
            is_js_object_heap_object(PromiseCapability::promise(result.arrow().arrow().arrow()).base),
            c"IsJSObject(result->promise())"
        );
        let promise = DirectHandle::<JSObject>::with_object(
            cast::<TaggedJSReceiver, Tagged<JSObject>, JSObject, Union<JSReceiver, Undefined>>(
                PromiseCapability::promise(result.arrow().arrow().arrow()),
            ),
            isolate,
        );
        let _cmp = cmp_eq_impl_js_receiver(
            JSFunction::prototype_or_initial_map(constructor_fn.arrow().arrow(), ACQUIRE_LOAD),
            HeapObject::map(promise.arrow().arrow().arrow() as *const HeapObject),
        );
        rt::check!(_cmp, v8_fatal, c"constructor_fn->prototype_or_initial_map(kAcquireLoad) == promise->map()");
        check!(
            is_js_function(PromiseCapability::resolve(result.arrow().arrow().arrow()).base),
            c"IsJSFunction(result->resolve())"
        );
        check!(
            is_js_function(PromiseCapability::reject(result.arrow().arrow().arrow()).base),
            c"IsJSFunction(result->reject())"
        );
        let resolved_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"resolvedStr".as_ptr(),
            AllocationType::Young,
        ));
        let rejected_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"rejectedStr".as_ptr(),
            AllocationType::Young,
        ));
        let mut argv1: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle(resolved_str)];
        let mut ret_ = DirectHandle::<Object>::from_handle(
            Execution::call(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    PromiseCapability::resolve(result.arrow().arrow().arrow()),
                    isolate,
                )),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut argv1).to_object_direct_handle_vector(),
            )
            .to_handle_checked(),
        );
        let prop1 = DirectHandle::<Object>::from_handle(
            JSReceiver::get_property_str(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(promise),
                c"resolvedValue".as_ptr(),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_tagged_object::<String>(resolved_str.deref(), prop1.deref_object());
        rt::check!(_cmp, v8_fatal, c"*resolved_str == *prop1");
        let mut argv2: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle(rejected_str)];
        ret_ = DirectHandle::<Object>::from_handle(
            Execution::call(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    PromiseCapability::reject(result.arrow().arrow().arrow()),
                    isolate,
                )),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut argv2).to_object_direct_handle_vector(),
            )
            .to_handle_checked(),
        );
        let prop2 = DirectHandle::<Object>::from_handle(
            JSReceiver::get_property_str(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(promise),
                c"rejectedReason".as_ptr(),
            )
            .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_tagged_object::<String>(rejected_str.deref(), prop2.deref_object());
        rt::check!(_cmp, v8_fatal, c"*rejected_str == *prop2");
    }
}

pub static REGISTER_TEST_NEW_PROMISE_CAPABILITY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_new_promise_capability() {
    CcTest::construct(
        REGISTER_TEST_NEW_PROMISE_CAPABILITY.p(),
        Some(test_new_promise_capability),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NewPromiseCapability".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NEW_PROMISE_CAPABILITY.p());
}

pub unsafe fn test_direct_memory_test8_bit_word32_immediate() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let mut buffer: [i8; 8] = [1, 2, 4, 8, 17, 33, 65, 127];
    let element_count: i32 = 8;
    rt::object!(bad = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred));
    let buffer_node = CodeAssembler::pointer_constant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::load_buffer_data_uint8_t(m, buffer_node, i as i32);
            let masked = TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                m as *mut CodeAssembler,
                TNode::<Int32T>::from_t_node_uint8_t(loaded),
                CodeAssembler::int32_constant(m as *mut CodeAssembler, *(&raw mut buffer as *mut i8).add(j) as i32),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::bind(m, bad);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(1, FunctionTester::call_checked_2(ft).deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32_IMMEDIATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_direct_memory_test8_bit_word32_immediate() {
    CcTest::construct(
        REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32_IMMEDIATE.p(),
        Some(test_direct_memory_test8_bit_word32_immediate),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest8BitWord32Immediate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32_IMMEDIATE.p());
}

pub unsafe fn test_direct_memory_test16_bit_word32_immediate() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let mut buffer: [i16; 8] = [156, 2234, 4544, 8444, 1723, 3888, 658, 1278];
    let element_count: i32 = 8;
    rt::object!(bad = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred));
    let buffer_node = CodeAssembler::pointer_constant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::load_buffer_data_uint16_t(m, buffer_node, (i * size_of::<i16>()) as i32);
            let masked = TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                m as *mut CodeAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(loaded),
                CodeAssembler::int32_constant(m as *mut CodeAssembler, *(&raw mut buffer as *mut i16).add(j) as i32),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::bind(m, bad);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(1, FunctionTester::call_checked_2(ft).deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32_IMMEDIATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_direct_memory_test16_bit_word32_immediate() {
    CcTest::construct(
        REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32_IMMEDIATE.p(),
        Some(test_direct_memory_test16_bit_word32_immediate),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest16BitWord32Immediate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32_IMMEDIATE.p());
}

pub unsafe fn test_direct_memory_test8_bit_word32() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let mut buffer: [i8; 10] = [1, 2, 4, 8, 17, 33, 65, 127, 67, 38];
    let element_count: i32 = 10;
    rt::object!(bad = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred));
    rt::local!(constants, [TNode<Uint32T>; 10]);
    rt::construct_array(constants as *mut TNode<Uint32T>, rt::len(constants), |e_1| *e_1 = TNode::<Uint32T>::new());
    let buffer_node = CodeAssembler::pointer_constant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        *(constants as *mut TNode<Uint32T>).add(i) = TNode::<Uint32T>::from_t_node_uint8_t(
            CodeStubAssembler::load_buffer_data_uint8_t(m, buffer_node, i as i32),
        );
    }
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let loaded = CodeStubAssembler::load_buffer_data_uint8_t(m, buffer_node, i as i32);
            let mut masked = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                m as *mut CodeAssembler,
                TNode::<Uint32T>::from_t_node_uint8_t(loaded),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
            masked = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                m as *mut CodeAssembler,
                *(constants as *mut TNode<Uint32T>).add(i),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i8).add(j) & *(&raw mut buffer as *mut i8).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::bind(m, bad);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(1, FunctionTester::call_checked_2(ft).deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_direct_memory_test8_bit_word32() {
    CcTest::construct(
        REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32.p(),
        Some(test_direct_memory_test8_bit_word32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest8BitWord32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST8_BIT_WORD32.p());
}

pub unsafe fn test_direct_memory_test16_bit_word32() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let mut buffer: [i16; 10] = [1, 2, 4, 8, 12345, 33, 65, 255, 67, 3823];
    let element_count: i32 = 10;
    rt::object!(bad = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred));
    rt::local!(constants, [TNode<Uint32T>; 10]);
    rt::construct_array(constants as *mut TNode<Uint32T>, rt::len(constants), |e_1| *e_1 = TNode::<Uint32T>::new());
    let buffer_node1 = CodeAssembler::pointer_constant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        *(constants as *mut TNode<Uint32T>).add(i) = TNode::<Uint32T>::from_t_node_uint16_t(
            CodeStubAssembler::load_buffer_data_uint16_t(m, buffer_node1, (i * size_of::<i16>()) as i32),
        );
    }
    let buffer_node2 = CodeAssembler::pointer_constant(m as *mut CodeAssembler, &raw mut buffer as *mut rt::c_void);
    for i in 0..element_count as usize {
        for j in 0..element_count as usize {
            let mut loaded =
                CodeStubAssembler::load_buffer_data_uint16_t(m, buffer_node1, (i * size_of::<i16>()) as i32);
            let mut masked = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                m as *mut CodeAssembler,
                TNode::<Uint32T>::from_t_node_uint16_t(loaded),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
            // Force a memory access relative to a high-number register.
            loaded = CodeStubAssembler::load_buffer_data_uint16_t(m, buffer_node2, (i * size_of::<i16>()) as i32);
            masked = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                m as *mut CodeAssembler,
                TNode::<Uint32T>::from_t_node_uint16_t(loaded),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
            masked = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                m as *mut CodeAssembler,
                *(constants as *mut TNode<Uint32T>).add(i),
                *(constants as *mut TNode<Uint32T>).add(j),
            ));
            if (*(&raw mut buffer as *mut i16).add(j) & *(&raw mut buffer as *mut i16).add(i)) != 0 {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    m as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                        m as *mut CodeAssembler,
                        masked,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            m as *mut CodeAssembler,
                            0,
                        )),
                    )),
                    bad,
                    GotoHint::None,
                );
            }
        }
    }
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1)),
    );
    CodeStubAssembler::bind(m, bad);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(1, FunctionTester::call_checked_2(ft).deref_smi().value(), c"1 == (*ft.CallChecked<Smi>()).value()");
}

pub static REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_direct_memory_test16_bit_word32() {
    CcTest::construct(
        REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32.p(),
        Some(test_direct_memory_test16_bit_word32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"DirectMemoryTest16BitWord32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DIRECT_MEMORY_TEST16_BIT_WORD32.p());
}

pub unsafe fn test_load_js_array_elements_map() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler);
        let native_context = CodeStubAssembler::load_native_context(m, context);
        let mut kind = CodeStubAssembler::smi_to_int32(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
            ),
        );
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_map(CodeStubAssembler::load_js_array_elements_map(m, kind, native_context)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut kind: i32 = 0;
    while kind <= ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 {
        let csa_result =
            FunctionTester::call_checked_smi::<Map>(ft, handle::<TaggedSmi, Smi>(Smi::from_int(kind), isolate));
        let elements_kind = ElementsKind::elements_kind(kind as u8);
        let result = DirectHandle::<Map>::with_object(
            Context::get_initial_js_array_map(
                Isolate::native_context(isolate).arrow().arrow() as *const Context,
                elements_kind,
            ),
            isolate,
        );
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(csa_result.deref(), result.deref());
        rt::check!(_cmp, v8_fatal, c"*csa_result == *result");
        kind += 1;
    }
}

pub static REGISTER_TEST_LOAD_JS_ARRAY_ELEMENTS_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_load_js_array_elements_map() {
    CcTest::construct(
        REGISTER_TEST_LOAD_JS_ARRAY_ELEMENTS_MAP.p(),
        Some(test_load_js_array_elements_map),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"LoadJSArrayElementsMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOAD_JS_ARRAY_ELEMENTS_MAP.p());
}

pub unsafe fn test_is_white_space_or_line_terminator() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        // Returns true if whitespace, false otherwise.
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            if_true = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsWhiteSpaceOrLineTerminator(
                &raw mut (*m).base_torque_generated_exported_macros_assembler,
                CodeAssembler::unchecked_cast_t_node::<Int32T, Uint16T>(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::smi_to_int32(
                        m,
                        CodeAssembler::parameter::<Smi>(
                            m as *mut CodeAssembler,
                            1,
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_45_VALUE.p() }),
                        ),
                    ),
                ),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, if_true);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(m)),
        );
        CodeStubAssembler::bind(m, if_false);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(m)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut true_value = FunctionTester::true_value(ft);
    let mut false_value = FunctionTester::false_value(ft);
    for c in 0..0xFFFFu16 {
        let expected_value = DirectHandle::<Object>::from_handle(*if is_white_space_or_line_terminator(c as u32) {
            &raw mut true_value
        } else {
            &raw mut false_value
        });
        FunctionTester::check_call_with_a(
            ft,
            expected_value,
            Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(c as i32), isolate)),
        );
    }
}

pub static REGISTER_TEST_IS_WHITE_SPACE_OR_LINE_TERMINATOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_white_space_or_line_terminator() {
    CcTest::construct(
        REGISTER_TEST_IS_WHITE_SPACE_OR_LINE_TERMINATOR.p(),
        Some(test_is_white_space_or_line_terminator),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsWhiteSpaceOrLineTerminator".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_WHITE_SPACE_OR_LINE_TERMINATOR.p());
}

pub unsafe fn test_branch_if_number_relational_comparison() {
    let isolate = CcTest::init_isolate_once();
    let f = Isolate::factory(isolate);
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            return_true = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_number_relational_comparison(
            m,
            Operation::GreaterThanOrEqual,
            CodeAssembler::parameter_number(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_109_VALUE.p() }),
            ),
            CodeAssembler::parameter_number(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
            ),
            return_true,
            return_false,
        );
        CodeStubAssembler::bind(m, return_true);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, true)),
        );
        CodeStubAssembler::bind(m, return_false);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(m as *mut CodeAssembler, false)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_true(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
    );
    FunctionTester::check_true(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
    );
    FunctionTester::check_true(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
    );
    FunctionTester::check_false(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            1.0,
        )),
    );
    FunctionTester::check_false(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            0.0,
        )),
    );
    FunctionTester::check_true(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
    );
    FunctionTester::check_true(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
    );
    FunctionTester::check_false(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.0,
        )),
    );
    FunctionTester::check_true(
        ft,
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            f as *mut FactoryBase<Factory>,
            -1.5,
        )),
    );
}

pub static REGISTER_TEST_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_branch_if_number_relational_comparison() {
    CcTest::construct(
        REGISTER_TEST_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON.p(),
        Some(test_branch_if_number_relational_comparison),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"BranchIfNumberRelationalComparison".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BRANCH_IF_NUMBER_RELATIONAL_COMPARISON.p());
}

pub unsafe fn test_is_number_array_index() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let number = CodeAssembler::parameter_number(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() }),
        );
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                m,
                CodeAssembler::unchecked_cast_t_node::<BoolT, Int32T>(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::is_number_array_index(m, number),
                ),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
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
        let index = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *(&raw mut indices as *mut f64).add(i),
        ));
        let mut array_index: u32 = 0;
        check_eq_4!(
            Object::to_array_index(index.deref_object(), &raw mut array_index),
            FunctionTester::call_checked_object(ft, index).deref_smi().value() == 1,
            c"Object::ToArrayIndex(*index, &array_index) == ((*ft.CallChecked<Smi>(index)).value() == 1)"
        );
        i += 1;
    }
}

pub static REGISTER_TEST_IS_NUMBER_ARRAY_INDEX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_number_array_index() {
    CcTest::construct(
        REGISTER_TEST_IS_NUMBER_ARRAY_INDEX.p(),
        Some(test_is_number_array_index),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsNumberArrayIndex".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_NUMBER_ARRAY_INDEX.p());
}

pub unsafe fn test_number_min_max() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester_min = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester_min)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::number_min(
                m,
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() }),
                ),
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p() }),
                ),
            )),
        );
    }
    rt::object!(
        ft_min = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester_min)),
            num_params
        )
    );
    rt::object!(
        asm_tester_max = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester_max)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::number_max(
                m,
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() }),
                ),
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_142_VALUE.p() }),
                ),
            )),
        );
    }
    rt::object!(
        ft_max = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester_max)),
            num_params
        )
    );
    // Test smi values.
    let smi_1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    let smi_2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    let smi_5 = Handle::<Smi>::with_object_smi(Smi::from_int(5), isolate);
    check_eq!(
        FunctionTester::call_checked::<Smi, Smi, Smi>(ft_min, smi_1, smi_2).deref_smi().value(),
        1,
        c"(*ft_min.CallChecked<Smi>(smi_1, smi_2)).value() == 1"
    );
    check_eq!(
        FunctionTester::call_checked::<Smi, Smi, Smi>(ft_min, smi_2, smi_1).deref_smi().value(),
        1,
        c"(*ft_min.CallChecked<Smi>(smi_2, smi_1)).value() == 1"
    );
    check_eq!(
        FunctionTester::call_checked::<Smi, Smi, Smi>(ft_max, smi_1, smi_2).deref_smi().value(),
        2,
        c"(*ft_max.CallChecked<Smi>(smi_1, smi_2)).value() == 2"
    );
    check_eq!(
        FunctionTester::call_checked::<Smi, Smi, Smi>(ft_max, smi_2, smi_1).deref_smi().value(),
        2,
        c"(*ft_max.CallChecked<Smi>(smi_2, smi_1)).value() == 2"
    );
    // Test double values.
    let double_a = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2.5,
    ));
    let double_b = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        3.5,
    ));
    let nan = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        f64::NAN,
    ));
    let infinity = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        f64::INFINITY,
    ));
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_min, double_a, double_b)
                .arrow()
                .arrow()
                .arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_min.CallChecked<HeapNumber>(double_a, double_b)->value() == 2.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_min, double_b, double_a)
                .arrow()
                .arrow()
                .arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_min.CallChecked<HeapNumber>(double_b, double_a)->value() == 2.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_min, infinity, double_a)
                .arrow()
                .arrow()
                .arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_min.CallChecked<HeapNumber>(infinity, double_a)->value() == 2.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_min, double_a, infinity)
                .arrow()
                .arrow()
                .arrow(),
        ),
        2.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_min.CallChecked<HeapNumber>(double_a, infinity)->value() == 2.5");
    check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_min, nan, double_a).arrow().arrow().arrow()
        )),
        c"std::isnan(ft_min.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_min, double_a, nan).arrow().arrow().arrow()
        )),
        c"std::isnan(ft_min.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_max, double_a, double_b)
                .arrow()
                .arrow()
                .arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_max.CallChecked<HeapNumber>(double_a, double_b)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_max, double_b, double_a)
                .arrow()
                .arrow()
                .arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_max.CallChecked<HeapNumber>(double_b, double_a)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_max, infinity, double_a)
                .arrow()
                .arrow()
                .arrow(),
        ),
        f64::INFINITY,
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"ft_max.CallChecked<HeapNumber>(infinity, double_a)->value() == std::numeric_limits<double>::infinity()"
    );
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_max, double_a, infinity)
                .arrow()
                .arrow()
                .arrow(),
        ),
        f64::INFINITY,
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"ft_max.CallChecked<HeapNumber>(double_a, infinity)->value() == std::numeric_limits<double>::infinity()"
    );
    check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_max, nan, double_a).arrow().arrow().arrow()
        )),
        c"std::isnan(ft_max.CallChecked<HeapNumber>(nan, double_a)->value())"
    );
    check!(
        isnan_f64(HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_max, double_a, nan).arrow().arrow().arrow()
        )),
        c"std::isnan(ft_max.CallChecked<HeapNumber>(double_a, nan)->value())"
    );
    // Mixed smi/double values.
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Smi, Object, HeapNumber>(ft_max, smi_1, double_b).arrow().arrow().arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_max.CallChecked<HeapNumber>(smi_1, double_b)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Smi, HeapNumber>(ft_max, double_b, smi_1).arrow().arrow().arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_max.CallChecked<HeapNumber>(double_b, smi_1)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Smi, Object, HeapNumber>(ft_min, smi_5, double_b).arrow().arrow().arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_min.CallChecked<HeapNumber>(smi_5, double_b)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Smi, HeapNumber>(ft_min, double_b, smi_5).arrow().arrow().arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_min.CallChecked<HeapNumber>(double_b, smi_5)->value() == 3.5");
}

pub static REGISTER_TEST_NUMBER_MIN_MAX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_number_min_max() {
    CcTest::construct(
        REGISTER_TEST_NUMBER_MIN_MAX.p(),
        Some(test_number_min_max),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberMinMax".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_MIN_MAX.p());
}

pub unsafe fn test_number_add_sub() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester_add = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester_add)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::number_add(
                m,
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_85_VALUE.p() }),
                ),
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_122_VALUE.p() }),
                ),
            )),
        );
    }
    rt::object!(
        ft_add = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester_add)),
            num_params
        )
    );
    rt::object!(
        asm_tester_sub = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester_sub)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::number_sub(
                m,
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_35_VALUE.p() }),
                ),
                CodeAssembler::parameter_number(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() }),
                ),
            )),
        );
    }
    rt::object!(
        ft_sub = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester_sub)),
            num_params
        )
    );
    // Test smi values.
    let smi_1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
    let smi_2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
    check_eq!(
        FunctionTester::call_checked::<Smi, Smi, Smi>(ft_add, smi_1, smi_2).deref_smi().value(),
        3,
        c"(*ft_add.CallChecked<Smi>(smi_1, smi_2)).value() == 3"
    );
    check_eq!(
        FunctionTester::call_checked::<Smi, Smi, Smi>(ft_sub, smi_2, smi_1).deref_smi().value(),
        1,
        c"(*ft_sub.CallChecked<Smi>(smi_2, smi_1)).value() == 1"
    );
    // Test double values.
    let double_a = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        2.5,
    ));
    let double_b = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        3.0,
    ));
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_add, double_a, double_b)
                .arrow()
                .arrow()
                .arrow(),
        ),
        5.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_add.CallChecked<HeapNumber>(double_a, double_b)->value() == 5.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Object, HeapNumber>(ft_sub, double_a, double_b)
                .arrow()
                .arrow()
                .arrow(),
        ),
        -0.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_sub.CallChecked<HeapNumber>(double_a, double_b)->value() == -.5");
    // Test overflow.
    let smi_max = Handle::<Smi>::with_object_smi(Smi::from_int(Smi::MAX_VALUE), isolate);
    let smi_min = Handle::<Smi>::with_object_smi(Smi::from_int(Smi::MIN_VALUE), isolate);
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Smi, Smi, HeapNumber>(ft_add, smi_max, smi_1).arrow().arrow().arrow(),
        ),
        Smi::MAX_VALUE as f64 + 1.0,
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"ft_add.CallChecked<HeapNumber>(smi_max, smi_1)->value() == static_cast<double>(Smi::kMaxValue) + 1"
    );
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Smi, Smi, HeapNumber>(ft_sub, smi_min, smi_1).arrow().arrow().arrow(),
        ),
        Smi::MIN_VALUE as f64 - 1.0,
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"ft_sub.CallChecked<HeapNumber>(smi_min, smi_1)->value() == static_cast<double>(Smi::kMinValue) - 1"
    );
    // Test mixed smi/double values.
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Smi, Object, HeapNumber>(ft_add, smi_1, double_a).arrow().arrow().arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_add.CallChecked<HeapNumber>(smi_1, double_a)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Smi, HeapNumber>(ft_add, double_a, smi_1).arrow().arrow().arrow(),
        ),
        3.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_add.CallChecked<HeapNumber>(double_a, smi_1)->value() == 3.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Smi, Object, HeapNumber>(ft_sub, smi_1, double_a).arrow().arrow().arrow(),
        ),
        -1.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_sub.CallChecked<HeapNumber>(smi_1, double_a)->value() == -1.5");
    let _cmp = cmp_eq_impl_f64(
        HeapNumber::value(
            FunctionTester::call_checked::<Object, Smi, HeapNumber>(ft_sub, double_a, smi_1).arrow().arrow().arrow(),
        ),
        1.5,
    );
    rt::check!(_cmp, v8_fatal, c"ft_sub.CallChecked<HeapNumber>(double_a, smi_1)->value() == 1.5");
}

pub static REGISTER_TEST_NUMBER_ADD_SUB: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_number_add_sub() {
    CcTest::construct(
        REGISTER_TEST_NUMBER_ADD_SUB.p(),
        Some(test_number_add_sub),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"NumberAddSub".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NUMBER_ADD_SUB.p());
}

pub unsafe fn test_clone_empty_fixed_array() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::clone_fixed_array(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() }),
                ),
                FlagsPropertyHandlerFlags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        0,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"0u == result->length().value()"
    );
    let _cmp = cmp_eq_impl_tagged_tagged::<FixedArray, FixedArray>(
        FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
        result,
    );
    rt::check!(_cmp, v8_fatal, c"*(isolate->factory()->empty_fixed_array()) == result");
}

pub static REGISTER_TEST_CLONE_EMPTY_FIXED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_clone_empty_fixed_array() {
    CcTest::construct(
        REGISTER_TEST_CLONE_EMPTY_FIXED_ARRAY.p(),
        Some(test_clone_empty_fixed_array),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CloneEmptyFixedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLONE_EMPTY_FIXED_ARRAY.p());
}

pub unsafe fn test_clone_fixed_array() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::clone_fixed_array(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
                ),
                FlagsPropertyHandlerFlags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        5,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"5u == result->length().value()"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        )),
        c"IsTheHole(result->get(0))"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(1)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2
        )),
        c"IsTheHole(result->get(2))"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3
        )),
        c"IsTheHole(result->get(3))"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            4
        )),
        c"IsTheHole(result->get(4))"
    );
}

pub static REGISTER_TEST_CLONE_FIXED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_clone_fixed_array() {
    CcTest::construct(
        REGISTER_TEST_CLONE_FIXED_ARRAY.p(),
        Some(test_clone_fixed_array),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CloneFixedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLONE_FIXED_ARRAY.p());
}

pub unsafe fn test_clone_fixed_array_cow() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::clone_fixed_array(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_40_VALUE.p() }),
                ),
                FlagsPropertyHandlerFlags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    HeapObject::set_map(
        source.arrow().arrow() as *mut HeapObject,
        isolate,
        <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    let _cmp = cmp_eq_impl_tagged_tagged::<FixedArray, FixedArray>(source.deref(), result);
    rt::check!(_cmp, v8_fatal, c"*source == result");
}

pub static REGISTER_TEST_CLONE_FIXED_ARRAY_COW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_clone_fixed_array_cow() {
    CcTest::construct(
        REGISTER_TEST_CLONE_FIXED_ARRAY_COW.p(),
        Some(test_clone_fixed_array_cow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CloneFixedArrayCOW".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLONE_FIXED_ARRAY_COW.p());
}

pub unsafe fn test_extract_fixed_array_cow_force_copy() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let mut flags = FlagsPropertyHandlerFlags::new_2();
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        let constant = optional::<TNode<Smi>>::from_v(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::extract_fixed_array::<Smi>(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_88_VALUE.p() }),
                ),
                constant,
                optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
                optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    HeapObject::set_map(
        source.arrow().arrow() as *mut HeapObject,
        isolate,
        <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    let _cmp = cmp_ne_impl_fixed_array(source.deref(), result);
    rt::check!(_cmp, v8_fatal, c"*source != result");
    check_eq_2!(
        5,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"5u == result->length().value()"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        )),
        c"IsTheHole(result->get(0))"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(1)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2
        )),
        c"IsTheHole(result->get(2))"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3
        )),
        c"IsTheHole(result->get(3))"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            4
        )),
        c"IsTheHole(result->get(4))"
    );
}

pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_COW_FORCE_COPY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extract_fixed_array_cow_force_copy() {
    CcTest::construct(
        REGISTER_TEST_EXTRACT_FIXED_ARRAY_COW_FORCE_COPY.p(),
        Some(test_extract_fixed_array_cow_force_copy),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArrayCOWForceCopy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_COW_FORCE_COPY.p());
}

pub unsafe fn test_extract_fixed_array_simple() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let mut flags = FlagsPropertyHandlerFlags::new_2();
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::DONT_COPY_COW);
        let p1_untagged = optional::<TNode<IntPtrT>>::from_v(CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_119_VALUE.p() }),
            ),
        ));
        let p2_untagged = optional::<TNode<IntPtrT>>::from_v(CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                3,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_83_VALUE.p() }),
            ),
        ));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::extract_fixed_array::<IntPtrT>(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_71_VALUE.p() }),
                ),
                p1_untagged,
                p2_untagged,
                optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_smi(
            ft,
            source,
            Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        )
        .to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"2u == result->length().value()"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        c"IsTheHole(result->get(1))"
    );
}

pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extract_fixed_array_simple() {
    CcTest::construct(
        REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE.p(),
        Some(test_extract_fixed_array_simple),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimple".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE.p());
}

pub unsafe fn test_extract_fixed_array_simple_smi_constant() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let mut flags = FlagsPropertyHandlerFlags::new_2();
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::DONT_COPY_COW);
        let constant_1 = optional::<TNode<Smi>>::from_v(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 1));
        let constant_2 = optional::<TNode<Smi>>::from_v(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 2));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::extract_fixed_array::<Smi>(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_42_VALUE.p() }),
                ),
                constant_1,
                constant_2,
                optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"2u == result->length().value()"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        c"IsTheHole(result->get(1))"
    );
}

pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_SMI_CONSTANT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extract_fixed_array_simple_smi_constant() {
    CcTest::construct(
        REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_SMI_CONSTANT.p(),
        Some(test_extract_fixed_array_simple_smi_constant),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleSmiConstant".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_SMI_CONSTANT.p());
}

pub unsafe fn test_extract_fixed_array_simple_int_ptr_constant() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let mut flags = FlagsPropertyHandlerFlags::new_2();
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::ALL_FIXED_ARRAYS);
        FlagsPropertyHandlerFlags::bitor_assign(&raw mut flags, extract_fixed_array_flag::DONT_COPY_COW);
        let constant_1 =
            optional::<TNode<IntPtrT>>::from_v(CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 1));
        let constant_2 =
            optional::<TNode<IntPtrT>>::from_v(CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 2));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::extract_fixed_array::<IntPtrT>(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() }),
                ),
                constant_1,
                constant_2,
                optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                flags,
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"2u == result->length().value()"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        c"IsTheHole(result->get(1))"
    );
}

pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extract_fixed_array_simple_int_ptr_constant() {
    CcTest::construct(
        REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT.p(),
        Some(test_extract_fixed_array_simple_int_ptr_constant),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleIntPtrConstant".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT.p());
}

pub unsafe fn test_extract_fixed_array_simple_int_ptr_constant_no_doubles() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let constant_1 =
            optional::<TNode<IntPtrT>>::from_v(CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 1));
        let constant_2 =
            optional::<TNode<IntPtrT>>::from_v(CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 2));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::extract_fixed_array::<IntPtrT>(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_160_VALUE.p() }),
                ),
                constant_1,
                constant_2,
                optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                FlagsPropertyHandlerFlags::from_flag(extract_fixed_array_flag::FIXED_ARRAYS),
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_fixed_array(ft, source).to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"2u == result->length().value()"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        c"IsTheHole(result->get(1))"
    );
}

pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT_NO_DOUBLES: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_extract_fixed_array_simple_int_ptr_constant_no_doubles() {
    CcTest::construct(
        REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT_NO_DOUBLES.p(),
        Some(test_extract_fixed_array_simple_int_ptr_constant_no_doubles),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleIntPtrConstantNoDoubles".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_CONSTANT_NO_DOUBLES.p());
}

pub unsafe fn test_extract_fixed_array_simple_int_ptr_parameters() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let p1_untagged = optional::<TNode<IntPtrT>>::from_v(CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_19_VALUE.p() }),
            ),
        ));
        let p2_untagged = optional::<TNode<IntPtrT>>::from_v(CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                3,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_148_VALUE.p() }),
            ),
        ));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::extract_fixed_array::<IntPtrT>(
                m,
                CodeAssembler::parameter_fixed_array_base(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_62_VALUE.p() }),
                ),
                p1_untagged,
                p2_untagged,
                optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                FlagsPropertyHandlerFlags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS),
                std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let source = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        5,
        AllocationType::Young,
    );
    <TaggedArrayBase<FixedArray, Object>>::set(
        source.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        Smi::from_int(1234),
    );
    let result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_array_smi(
            ft,
            source,
            Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        )
        .to_handle_checked(),
    );
    let result = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(result_raw.deref_object());
    check_eq_2!(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            result.arrow() as *const FixedArrayBase
        )),
        c"2u == result->length().value()"
    );
    check_eq!(
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0
        ))
        .value(),
        1234,
        c"Cast<Smi>(result->get(0)).value() == 1234"
    );
    check!(
        is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1
        )),
        c"IsTheHole(result->get(1))"
    );
    let source_double = cast::<Handle<FixedArrayBase>, Handle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
        FactoryBase::<Factory>::new_fixed_double_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            5,
            AllocationType::Young,
        ),
    );
    FixedDoubleArray::set(source_double.arrow().arrow(), 0, 1e01);
    FixedDoubleArray::set(source_double.arrow().arrow(), 1, 11.0);
    FixedDoubleArray::set(source_double.arrow().arrow(), 2, 12.0);
    FixedDoubleArray::set(source_double.arrow().arrow(), 3, 13.0);
    FixedDoubleArray::set(source_double.arrow().arrow(), 4, 14.0);
    let double_result_raw = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_fixed_double_array(
            ft,
            source_double,
            Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate),
            Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate),
        )
        .to_handle_checked(),
    );
    let double_result =
        cast::<TaggedObject, Tagged<FixedDoubleArray>, FixedDoubleArray, Object>(double_result_raw.deref_object());
    check_eq_2!(
        2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            double_result.arrow() as *const FixedArrayBase
        )),
        c"2u == double_result->length().value()"
    );
    let _cmp = cmp_eq_impl_f64_i32(FixedDoubleArray::get_scalar(double_result.arrow(), 0), 11);
    rt::check!(_cmp, v8_fatal, c"double_result->get_scalar(0) == 11");
    let _cmp = cmp_eq_impl_f64_i32(FixedDoubleArray::get_scalar(double_result.arrow(), 1), 12);
    rt::check!(_cmp, v8_fatal, c"double_result->get_scalar(1) == 12");
}

pub static REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_PARAMETERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extract_fixed_array_simple_int_ptr_parameters() {
    CcTest::construct(
        REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_PARAMETERS.p(),
        Some(test_extract_fixed_array_simple_int_ptr_parameters),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"ExtractFixedArraySimpleIntPtrParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTRACT_FIXED_ARRAY_SIMPLE_INT_PTR_PARAMETERS.p());
}

pub unsafe fn test_single_input_phi_elimination() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            temp1 = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                m as *mut CodeAssembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            temp2 = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                m as *mut CodeAssembler
            )
        );
        rt::object!(
            temp_label = CodeAssemblerLabel::construct_with_vars(
                m as *mut CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[temp1 as *mut CodeAssemblerVariable, temp2 as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end_label = CodeAssemblerLabel::construct_with_vars(
                m as *mut CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[temp1 as *mut CodeAssemblerVariable, temp2 as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            temp1,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_59_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            temp2,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_136_VALUE.p() }),
            ),
        );
        CodeAssembler::branch_integral_t(
            m as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m,
                TNode::<UnionObject>::from_t_node_object(CodeAssembler::parameter_object(
                    m as *mut CodeAssembler,
                    0,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() }),
                )),
                TNode::<UnionObject>::from_t_node_object(CodeAssembler::parameter_object(
                    m as *mut CodeAssembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_161_VALUE.p() }),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_48_VALUE.p() }),
            )),
            end_label,
            temp_label,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m, temp_label);
        TypedCodeAssemblerVariable::<Smi>::assign(
            temp1,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_39_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            temp2,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_106_VALUE.p() }),
            ),
        );
        CodeAssembler::goto(m as *mut CodeAssembler, end_label);
        CodeStubAssembler::bind(m, end_label);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            CodeAssembler::unchecked_cast_t_node::<Smi, Object>(
                m as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(temp1),
            ),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    // Generating code without an assert is enough to make sure that the
    // single-input phi is properly eliminated.
}

pub static REGISTER_TEST_SINGLE_INPUT_PHI_ELIMINATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_single_input_phi_elimination() {
    CcTest::construct(
        REGISTER_TEST_SINGLE_INPUT_PHI_ELIMINATION.p(),
        Some(test_single_input_phi_elimination),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"SingleInputPhiElimination".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SINGLE_INPUT_PHI_ELIMINATION.p());
}

pub unsafe fn test_is_double_elements_kind() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        ft_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(ft_tester)));
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                m,
                CodeAssembler::unchecked_cast_t_node::<BoolT, Int32T>(
                    m as *mut CodeAssembler,
                    CodeStubAssembler::is_double_elements_kind_int32_t(
                        m,
                        CodeStubAssembler::smi_to_int32(
                            m,
                            CodeAssembler::parameter::<Smi>(
                                m as *mut CodeAssembler,
                                1,
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() }),
                            ),
                        ),
                    ),
                ),
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(ft_tester)),
            num_params
        )
    );
    check_eq!(cast::<Handle<Object>, Handle<Smi>, Smi, Object>(FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32), isolate)).to_handle_checked()).deref_smi().value(), 1, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    check_eq!(cast::<Handle<Object>, Handle<Smi>, Smi, Object>(FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32), isolate)).to_handle_checked()).deref_smi().value(), 1, c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_DOUBLE_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 1");
    check_eq!(
        cast::<Handle<Object>, Handle<Smi>, Smi, Object>(
            FunctionTester::call_with_arg1_smi(
                ft,
                Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::HOLEY_ELEMENTS as i32), isolate)
            )
            .to_handle_checked()
        )
        .deref_smi()
        .value(),
        0,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    check_eq!(
        cast::<Handle<Object>, Handle<Smi>, Smi, Object>(
            FunctionTester::call_with_arg1_smi(
                ft,
                Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::PACKED_ELEMENTS as i32), isolate)
            )
            .to_handle_checked()
        )
        .deref_smi()
        .value(),
        0,
        c"(*Cast<Smi>(ft.Call(Handle<Smi>(Smi::FromInt(PACKED_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0"
    );
    check_eq!(cast::<Handle<Object>, Handle<Smi>, Smi, Object>(FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::PACKED_SMI_ELEMENTS as i32), isolate)).to_handle_checked()).deref_smi().value(), 0, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(PACKED_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    check_eq!(cast::<Handle<Object>, Handle<Smi>, Smi, Object>(FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::HOLEY_SMI_ELEMENTS as i32), isolate)).to_handle_checked()).deref_smi().value(), 0, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(HOLEY_SMI_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
    check_eq!(cast::<Handle<Object>, Handle<Smi>, Smi, Object>(FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(ElementsKind::DICTIONARY_ELEMENTS as i32), isolate)).to_handle_checked()).deref_smi().value(), 0, c"(*Cast<Smi>( ft.Call(Handle<Smi>(Smi::FromInt(DICTIONARY_ELEMENTS), isolate)) .ToHandleChecked())) .value() == 0");
}

pub static REGISTER_TEST_IS_DOUBLE_ELEMENTS_KIND: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_double_elements_kind() {
    CcTest::construct(
        REGISTER_TEST_IS_DOUBLE_ELEMENTS_KIND.p(),
        Some(test_is_double_elements_kind),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IsDoubleElementsKind".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_DOUBLE_ELEMENTS_KIND.p());
}

pub unsafe fn test_call_jump_builtin(mode: CallJumpMode, builtin_call_jump_mode: BuiltinCallJumpMode) {
    let isolate = CcTest::init_isolate_once();
    if matches!(builtin_call_jump_mode, BuiltinCallJumpMode::PCRelative)
        && !Isolate::is_short_builtin_calls_enabled(isolate)
    {
        // PC-relative mode requires short builtin calls to be enabled.
        return;
    }
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let str_ = CodeAssembler::parameter_string(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_53_VALUE.p() }),
    );
    let context = CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler);
    let index = CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 2);
    if matches!(mode, CallJumpMode::Call) {
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            CodeAssembler::call_builtin::<String, Smi, Object>(
                m as *mut CodeAssembler,
                builtin::StringRepeat,
                TNode::<Object>::from_t_node_context(context),
                str_,
                index,
            ),
        );
    } else {
        CodeAssembler::tail_call_builtin_builtin::<String, Smi>(
            m as *mut CodeAssembler,
            builtin::StringRepeat,
            TNode::<Object>::from_t_node_context(context),
            str_,
            index,
        );
    }
    let mut options = AssemblerOptions::default(isolate);
    options.builtin_call_jump_mode = builtin_call_jump_mode;
    options.isolate_independent_code = false;
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_with_options(
                asm_tester,
                &raw const options
            )),
            num_params
        )
    );
    let result = FunctionTester::call_with_arg1_string(ft, CcTest::make_string(c"abcdef".as_ptr()));
    check!(
        String::equals_isolate(
            isolate,
            DirectHandle::<String>::from_handle(CcTest::make_string(c"abcdefabcdef".as_ptr())),
            DirectHandle::<String>::from_handle(cast::<Handle<Object>, Handle<String>, String, Object>(
                result.to_handle_checked()
            ))
        ),
        c"String::Equals(isolate, CcTest::MakeString(\"abcdefabcdef\"), Cast<String>(result.ToHandleChecked()))"
    );
}

pub unsafe fn test_test_call_builtin_absolute() {
    test_call_jump_builtin(CallJumpMode::Call, BuiltinCallJumpMode::Absolute);
}

pub static REGISTER_TEST_TEST_CALL_BUILTIN_ABSOLUTE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_call_builtin_absolute() {
    CcTest::construct(
        REGISTER_TEST_TEST_CALL_BUILTIN_ABSOLUTE.p(),
        Some(test_test_call_builtin_absolute),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestCallBuiltinAbsolute".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_BUILTIN_ABSOLUTE.p());
}

pub unsafe fn test_test_call_builtin_pc_relative() {
    test_call_jump_builtin(CallJumpMode::Call, BuiltinCallJumpMode::PCRelative);
}

pub static REGISTER_TEST_TEST_CALL_BUILTIN_PC_RELATIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_call_builtin_pc_relative() {
    CcTest::construct(
        REGISTER_TEST_TEST_CALL_BUILTIN_PC_RELATIVE.p(),
        Some(test_test_call_builtin_pc_relative),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestCallBuiltinPCRelative".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_BUILTIN_PC_RELATIVE.p());
}

pub unsafe fn test_test_call_builtin_indirect() {
    test_call_jump_builtin(CallJumpMode::Call, BuiltinCallJumpMode::Indirect);
}

pub static REGISTER_TEST_TEST_CALL_BUILTIN_INDIRECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_call_builtin_indirect() {
    CcTest::construct(
        REGISTER_TEST_TEST_CALL_BUILTIN_INDIRECT.p(),
        Some(test_test_call_builtin_indirect),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestCallBuiltinIndirect".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_BUILTIN_INDIRECT.p());
}

pub unsafe fn test_test_tail_call_builtin_absolute() {
    test_call_jump_builtin(CallJumpMode::TailCall, BuiltinCallJumpMode::Absolute);
}

pub static REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_ABSOLUTE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_tail_call_builtin_absolute() {
    CcTest::construct(
        REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_ABSOLUTE.p(),
        Some(test_test_tail_call_builtin_absolute),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestTailCallBuiltinAbsolute".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_ABSOLUTE.p());
}

pub unsafe fn test_test_tail_call_builtin_pc_relative() {
    test_call_jump_builtin(CallJumpMode::TailCall, BuiltinCallJumpMode::PCRelative);
}

pub static REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_PC_RELATIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_tail_call_builtin_pc_relative() {
    CcTest::construct(
        REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_PC_RELATIVE.p(),
        Some(test_test_tail_call_builtin_pc_relative),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestTailCallBuiltinPCRelative".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_PC_RELATIVE.p());
}

pub unsafe fn test_test_tail_call_builtin_indirect() {
    test_call_jump_builtin(CallJumpMode::TailCall, BuiltinCallJumpMode::Indirect);
}

pub static REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_INDIRECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_tail_call_builtin_indirect() {
    CcTest::construct(
        REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_INDIRECT.p(),
        Some(test_test_tail_call_builtin_indirect),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"TestTailCallBuiltinIndirect".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TAIL_CALL_BUILTIN_INDIRECT.p());
}

pub unsafe fn test_instruction_scheduling_caller_saved_registers() {
    // This is a regression test for v8:9775, where TF's instruction scheduler
    // incorrectly moved pure operations in between an ArchSaveCallerRegisters and
    // an ArchRestoreCallerRegisters instruction.
    let old_turbo_instruction_scheduling = (*V8_FLAGS.p()).turbo_instruction_scheduling.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_instruction_scheduling, true);
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let x = CodeStubAssembler::smi_untag(
        m,
        CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_100_VALUE.p() }),
        ),
    );
    let y = TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::word_or(
        m as *mut CodeAssembler,
        CodeAssembler::word_shr_int_ptr_t(m as *mut CodeAssembler, x, 1),
        CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 1),
    ));
    let isolate_ptr = CodeAssembler::external_constant(m as *mut CodeAssembler, ExternalReference::isolate_address());
    CodeAssembler::call_c_function_with_caller_saved_registers_machine_type::<ExternalReference, Smi, Smi>(
        m as *mut CodeAssembler,
        CodeAssembler::external_constant(
            m as *mut CodeAssembler,
            ExternalReference::smi_lexicographic_compare_function(),
        )
        .to_node_ptr(),
        MachineType::Int32(),
        SaveFPRegsMode::Save,
        make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
        make_pair::<MachineType, TNode<Smi>>(
            MachineType::TaggedSigned(),
            CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0),
        ),
        make_pair::<MachineType, TNode<Smi>>(
            MachineType::TaggedSigned(),
            CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 0),
        ),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
            m,
            CodeAssembler::signed_word_t(
                m as *mut CodeAssembler,
                CodeAssembler::word_or_word_t(m as *mut CodeAssembler, TNode::<WordT>::from_t_node_int_ptr_t(x), y),
            ),
        )),
    );
    let options = AssemblerOptions::default(isolate);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_with_options(
                asm_tester,
                &raw const options
            )),
            num_params
        )
    );
    let input = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        8.0,
    ));
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call_with_arg1_object(ft, input));
    check!(is_smi_object(result.to_handle_checked().deref_object()), c"IsSmi(*result.ToHandleChecked())");
    let _cmp = cmp_eq_impl_f64_i32(Object::number_value_object(result.to_handle_checked().deref_object()), 13);
    rt::check!(_cmp, v8_fatal, c"Object::NumberValue(*result.ToHandleChecked()) == 13");
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_instruction_scheduling, old_turbo_instruction_scheduling);
}

pub static REGISTER_TEST_INSTRUCTION_SCHEDULING_CALLER_SAVED_REGISTERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_instruction_scheduling_caller_saved_registers() {
    CcTest::construct(
        REGISTER_TEST_INSTRUCTION_SCHEDULING_CALLER_SAVED_REGISTERS.p(),
        Some(test_instruction_scheduling_caller_saved_registers),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"InstructionSchedulingCallerSavedRegisters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INSTRUCTION_SCHEDULING_CALLER_SAVED_REGISTERS.p());
}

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
            let test_value = *(&raw mut test_values as *mut i32).add(i);
            rt::object!(
                asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                    isolate,
                    js_parameter_count(num_params),
                    c"test".as_ptr()
                )
            );
            rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
            let arg = CodeAssembler::int32_constant(m as *mut CodeAssembler, test_value);
            let call_result = CodeAssembler::call_builtin_object::<Int32T>(
                m as *mut CodeAssembler,
                builtin::WasmInt32ToHeapNumber,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(m)),
                arg,
            );
            CodeAssembler::return_(m as *mut CodeAssembler, call_result);
            rt::object!(
                ft = FunctionTester::construct_with_code(
                    DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                    num_params
                )
            );
            let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
            check!(is_number(result.deref_object()), c"IsNumber(*result)");
            let expected = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                test_value as f64,
            ));
            check!(
                Object::strict_equals(result.deref_object(), expected.deref_object()),
                c"Object::StrictEquals(*result, *expected)"
            );
        }
        i += 1;
    }
}

pub static REGISTER_TEST_WASM_INT32_TO_HEAP_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_wasm_int32_to_heap_number() {
    CcTest::construct(
        REGISTER_TEST_WASM_INT32_TO_HEAP_NUMBER.p(),
        Some(test_wasm_int32_to_heap_number),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmInt32ToHeapNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_INT32_TO_HEAP_NUMBER.p());
}

pub unsafe fn number_to_int32(number: DirectHandle<Object>) -> i32 {
    if is_smi_object(number.deref_object()) {
        return Smi::to_int(number.deref_object());
    }
    if is_heap_number(number.deref_object()) {
        let num = HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(number.deref_object()).arrow(),
        );
        return double_to_int32(num);
    }
    unreachable!()
}

pub unsafe fn test_wasm_tagged_non_smi_to_int32() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // No Smis here; the builtin can't handle them correctly.
    let mut test_values: [Handle<Object>; 8] = [
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -0.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            1.5,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -1.5,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            2.0 * SMI_MAX_VALUE as f64,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            2.0 * SMI_MIN_VALUE as f64,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            f64::INFINITY,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -f64::INFINITY,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -f64::NAN,
        )),
    ];
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler);
    let arg = CodeAssembler::parameter_object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
    );
    let mut result: i32 = 0;
    let base =
        CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, &raw mut result as usize as isize).to_node_ptr();
    let value = CodeAssembler::call_builtin_object::<Object>(
        m as *mut CodeAssembler,
        builtin::WasmTaggedNonSmiToInt32,
        TNode::<Object>::from_t_node_context(context),
        arg,
    )
    .to_node_ptr();
    CodeAssembler::store_no_write_barrier(m as *mut CodeAssembler, MachineRepresentation::Word32, base, value);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        let test_value = *(&raw mut test_values as *mut Handle<Object>).add(i);
        FunctionTester::call_with_arg1_object(ft, test_value);
        let expected = number_to_int32(DirectHandle::<Object>::from_handle(test_value));
        check_eq!(result, expected, c"result == expected");
        i += 1;
    }
}

pub static REGISTER_TEST_WASM_TAGGED_NON_SMI_TO_INT32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_wasm_tagged_non_smi_to_int32() {
    CcTest::construct(
        REGISTER_TEST_WASM_TAGGED_NON_SMI_TO_INT32.p(),
        Some(test_wasm_tagged_non_smi_to_int32),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmTaggedNonSmiToInt32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_TAGGED_NON_SMI_TO_INT32.p());
}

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
            let test_value = *(&raw mut test_values as *mut f32).add(i) as f64;
            rt::object!(
                asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                    isolate,
                    js_parameter_count(num_params),
                    c"test".as_ptr()
                )
            );
            rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
            let arg = CodeAssembler::float32_constant(m as *mut CodeAssembler, test_value);
            let call_result = CodeAssembler::call_builtin_object::<Float32T>(
                m as *mut CodeAssembler,
                builtin::WasmFloat32ToNumber,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(m)),
                arg,
            );
            CodeAssembler::return_(m as *mut CodeAssembler, call_result);
            rt::object!(
                ft = FunctionTester::construct_with_code(
                    DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                    num_params
                )
            );
            let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
            check!(is_number(result.deref_object()), c"IsNumber(*result)");
            let expected = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                test_value,
            ));
            check!(Object::strict_equals(result.deref_object(), expected.deref_object()) || (isnan_f64(test_value) && isnan_f64(Object::number_value_object(result.deref_object()))), c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            check_eq_4!(
                is_smi_object(result.deref_object()),
                is_smi_object(expected.deref_object()),
                c"IsSmi(*result) == IsSmi(*expected)"
            );
        }
        i += 1;
    }
}

pub static REGISTER_TEST_WASM_FLOAT32_TO_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_wasm_float32_to_number() {
    CcTest::construct(
        REGISTER_TEST_WASM_FLOAT32_TO_NUMBER.p(),
        Some(test_wasm_float32_to_number),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmFloat32ToNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_FLOAT32_TO_NUMBER.p());
}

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
            let test_value = *(&raw mut test_values as *mut f64).add(i);
            rt::object!(
                asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                    isolate,
                    js_parameter_count(num_params),
                    c"test".as_ptr()
                )
            );
            rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
            let arg = CodeAssembler::float64_constant(m as *mut CodeAssembler, test_value);
            let call_result = CodeAssembler::call_builtin_object::<Float64T>(
                m as *mut CodeAssembler,
                builtin::WasmFloat64ToNumber,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(m)),
                arg,
            );
            CodeAssembler::return_(m as *mut CodeAssembler, call_result);
            rt::object!(
                ft = FunctionTester::construct_with_code(
                    DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                    num_params
                )
            );
            let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
            check!(is_number(result.deref_object()), c"IsNumber(*result)");
            let expected = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                test_value,
            ));
            check!(Object::strict_equals(result.deref_object(), expected.deref_object()) || (isnan_f64(test_value) && isnan_f64(Object::number_value_object(result.deref_object()))), c"Object::StrictEquals(*result, *expected) || (std::isnan(test_value) && std::isnan(Object::NumberValue(*result)))");
            check_eq_4!(
                is_smi_object(result.deref_object()),
                is_smi_object(expected.deref_object()),
                c"IsSmi(*result) == IsSmi(*expected)"
            );
        }
        i += 1;
    }
}

pub static REGISTER_TEST_WASM_FLOAT64_TO_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_wasm_float64_to_number() {
    CcTest::construct(
        REGISTER_TEST_WASM_FLOAT64_TO_NUMBER.p(),
        Some(test_wasm_float64_to_number),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmFloat64ToNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_FLOAT64_TO_NUMBER.p());
}

pub unsafe fn number_to_float64(number: DirectHandle<Object>) -> f64 {
    if is_smi_object(number.deref_object()) {
        return Smi::to_int(number.deref_object()) as f64;
    }
    if is_heap_number(number.deref_object()) {
        return HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(number.deref_object()).arrow(),
        );
    }
    unreachable!()
}

pub unsafe fn test_wasm_tagged_to_float64() {
    let isolate = CcTest::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Smi values.
    // Test some non-Smis.
    // Integer Overflows on platforms with 32 bit Smis.
    let mut test_values: [Handle<Object>; 13] = [
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(1), isolate)),
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(0), isolate)),
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(-1), isolate)),
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(SMI_MAX_VALUE), isolate)),
        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(SMI_MIN_VALUE), isolate)),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -0.0,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            1.5,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -1.5,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            (2 * SMI_MAX_VALUE) as f64,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            (2 * SMI_MIN_VALUE) as f64,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            f64::INFINITY,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -f64::INFINITY,
        )),
        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            -f64::NAN,
        )),
    ];
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(m as *mut CodeAssembler);
    let arg = CodeAssembler::parameter_object(
        m as *mut CodeAssembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p() }),
    );
    let mut result: f64 = 0.0;
    let base =
        CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, &raw mut result as usize as isize).to_node_ptr();
    let value = CodeAssembler::call_builtin_object::<Object>(
        m as *mut CodeAssembler,
        builtin::WasmTaggedToFloat64,
        TNode::<Object>::from_t_node_context(context),
        arg,
    )
    .to_node_ptr();
    CodeAssembler::store_no_write_barrier(m as *mut CodeAssembler, MachineRepresentation::Float64, base, value);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let mut i: usize = 0;
    while i < arraysize!(test_values) {
        let test_value = *(&raw mut test_values as *mut Handle<Object>).add(i);
        FunctionTester::call_with_arg1_object(ft, test_value);
        let expected = number_to_float64(DirectHandle::<Object>::from_handle(test_value));
        if isnan_f64(expected) {
            check!(isnan_f64(result), c"std::isnan(result)");
        } else {
            let _cmp = cmp_eq_impl_f64(result, expected);
            rt::check!(_cmp, v8_fatal, c"result == expected");
        }
        i += 1;
    }
}

pub static REGISTER_TEST_WASM_TAGGED_TO_FLOAT64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_wasm_tagged_to_float64() {
    CcTest::construct(
        REGISTER_TEST_WASM_TAGGED_TO_FLOAT64.p(),
        Some(test_wasm_tagged_to_float64),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"WasmTaggedToFloat64".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WASM_TAGGED_TO_FLOAT64.p());
}

pub unsafe fn test_smi_untag_left_shift_optimization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let param = CodeAssembler::unchecked_parameter::<TaggedIndex>(m as *mut CodeAssembler, 0);
    let unoptimized = TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_mul(
        m as *mut CodeAssembler,
        CodeStubAssembler::tagged_index_to_int_ptr(m, param),
        CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 8),
    ));
    let optimized = CodeAssembler::word_shl_word_t_i32(
        m as *mut CodeAssembler,
        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
            m as *mut CodeAssembler,
            TNode::<UnionObject>::from_t_node_tagged_index(param),
        )),
        3 - SMI_TAG_SIZE,
    );
    CodeAssembler::static_assert(
        m as *mut CodeAssembler,
        CodeAssembler::word_equal(m as *mut CodeAssembler, unoptimized, optimized),
        c"unknown position".as_ptr(),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    let options = AssemblerOptions::default(isolate);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_with_options(
                asm_tester,
                &raw const options
            )),
            num_params
        )
    );
}

pub static REGISTER_TEST_SMI_UNTAG_LEFT_SHIFT_OPTIMIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_smi_untag_left_shift_optimization() {
    CcTest::construct(
        REGISTER_TEST_SMI_UNTAG_LEFT_SHIFT_OPTIMIZATION.p(),
        Some(test_smi_untag_left_shift_optimization),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"SmiUntagLeftShiftOptimization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SMI_UNTAG_LEFT_SHIFT_OPTIMIZATION.p());
}

pub unsafe fn test_unsigned_smi_shift_left() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let shift_bits = BIT_FIELD_SHIFT_8;
    let base: i32 = 1 << (SMI_VALUE_SIZE - shift_bits - 1);
    let target =
        if smi_values_are32_bits() { (base << shift_bits) as u32 } else { ((base << shift_bits) | i32::MIN) as u32 }
            as i32;
    let a = CodeAssembler::smi_constant_smi(m as *mut CodeAssembler, Smi::from_int(base));
    let enum_index = CodeStubAssembler::unsigned_smi_shl(m, a, shift_bits);
    let raw = CodeStubAssembler::truncate_int_ptr_to_int32(m, CodeStubAssembler::smi_untag(m, enum_index));
    let expected = CodeAssembler::int32_constant(m as *mut CodeAssembler, target);
    CodeStubAssembler::fast_check(
        m,
        CodeAssembler::word32_equal_word32_t(
            m as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node_int32_t(raw),
            TNode::<Word32T>::from_t_node_int32_t(expected),
        ),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_UNSIGNED_SMI_SHIFT_LEFT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_unsigned_smi_shift_left() {
    CcTest::construct(
        REGISTER_TEST_UNSIGNED_SMI_SHIFT_LEFT.p(),
        Some(test_unsigned_smi_shift_left),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"UnsignedSmiShiftLeft".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UNSIGNED_SMI_SHIFT_LEFT.p());
}

pub unsafe fn test_smi_untag_comparison_optimization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let a = CodeAssembler::unchecked_parameter::<Smi>(m as *mut CodeAssembler, 0);
    let b = CodeAssembler::unchecked_parameter::<Smi>(m as *mut CodeAssembler, 1);
    let unoptimized = CodeAssembler::uint_ptr_less_than(
        m as *mut CodeAssembler,
        TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(m, a)),
        TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(m, b)),
    );
    let optimized = CodeAssembler::uint32_less_than(
        m as *mut CodeAssembler,
        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
            m,
            CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                m as *mut CodeAssembler,
                TNode::<UnionObject>::from_t_node_smi(a),
            ),
        )),
        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
            m,
            CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                m as *mut CodeAssembler,
                TNode::<UnionObject>::from_t_node_smi(b),
            ),
        )),
    );
    CodeAssembler::static_assert(
        m as *mut CodeAssembler,
        CodeAssembler::word32_equal_word32_t(
            m as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node(unoptimized),
            TNode::<Word32T>::from_t_node(optimized),
        ),
        c"unknown position".as_ptr(),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    let options = AssemblerOptions::default(isolate);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_with_options(
                asm_tester,
                &raw const options
            )),
            num_params
        )
    );
}

pub static REGISTER_TEST_SMI_UNTAG_COMPARISON_OPTIMIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_smi_untag_comparison_optimization() {
    CcTest::construct(
        REGISTER_TEST_SMI_UNTAG_COMPARISON_OPTIMIZATION.p(),
        Some(test_smi_untag_comparison_optimization),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"SmiUntagComparisonOptimization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SMI_UNTAG_COMPARISON_OPTIMIZATION.p());
}

pub unsafe fn test_pop_count() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    rt::object!(
        test_cases =
            VectorU32PairAllocatorI32::construct_from_initializer_list_initializer_list_3(InitializerListU32I32 {
                __begin: &[
                    pair::<u32, i32>::with_u1_i32_i32(0, 0),
                    pair::<u32, i32>::with_u1_i32_i32(1, 1),
                    pair::<u32, i32>::with_u1_i32_i32(1 << 31, 1),
                    pair::<u32, i32>::with_u1_i32_i32(0b01010101010101010101010101010101, 16),
                    pair::<u32, i32>::with_u1(0b10101010101010101010101010101010, 16),
                    /* arbitrarily chosen */ pair::<u32, i32>::with_u1(0b11100011100000011100011111000111, 17)
                ] as *const [pair<u32, i32>; 6] as *const pair<u32, i32>,
                __size: 6
            })
    );
    for test_case in rt::values(
        VectorU32PairAllocatorI32::begin_const(test_cases).__i,
        VectorU32PairAllocatorI32::end_const(test_cases).__i,
    ) {
        let value32 = test_case.first;
        let value64 = ((value32 as usize) << 32) | value32 as usize;
        let expected_pop32 = test_case.second;
        let expected_pop64: i32 = 2i32.wrapping_mul(expected_pop32);
        let pop32 = CodeStubAssembler::population_count32(
            m,
            TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(m as *mut CodeAssembler, value32)),
        );
        CodeStubAssembler::fast_check(
            m,
            CodeAssembler::word32_equal_word32_t(
                m as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(pop32),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    m as *mut CodeAssembler,
                    expected_pop32,
                )),
            ),
        );
        if CodeAssembler::is64(m as *const CodeAssembler) {
            // TODO(emrich): enable once 64-bit operations are supported on 32-bit
            // architectures.

            let pop64 = CodeStubAssembler::population_count64(
                m,
                TNode::<Word64T>::from_t_node_uint64_t(CodeAssembler::uint64_constant(
                    m as *mut CodeAssembler,
                    value64,
                )),
            );
            CodeStubAssembler::fast_check(
                m,
                CodeAssembler::word64_equal(
                    m as *mut CodeAssembler,
                    TNode::<Word64T>::from_t_node_int64_t(pop64),
                    TNode::<Word64T>::from_t_node_int64_t(CodeAssembler::int64_constant(
                        m as *mut CodeAssembler,
                        expected_pop64 as isize,
                    )),
                ),
            );
        }
    }
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_POP_COUNT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_pop_count() {
    CcTest::construct(
        REGISTER_TEST_POP_COUNT.p(),
        Some(test_pop_count),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"PopCount".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_POP_COUNT.p());
}

pub unsafe fn test_count_trailing_zeros() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    rt::object!(
        test_cases =
            VectorU32PairAllocatorI32::construct_from_initializer_list_initializer_list_3(InitializerListU32I32 {
                __begin: &[
                    pair::<u32, i32>::with_u1_i32_i32(1, 0),
                    pair::<u32, i32>::with_u1_i32_i32(2, 1),
                    pair::<u32, i32>::with_u1_i32_i32(0b0101010_0000_0000, 9),
                    pair::<u32, i32>::with_u1_i32_i32(1 << 31, 31),
                    pair::<u32, i32>::with_u1(u32::MAX, 0)
                ] as *const [pair<u32, i32>; 5] as *const pair<u32, i32>,
                __size: 5
            })
    );
    for test_case in rt::values(
        VectorU32PairAllocatorI32::begin_const(test_cases).__i,
        VectorU32PairAllocatorI32::end_const(test_cases).__i,
    ) {
        let value32 = test_case.first;
        let value64 = (value32 as usize) << 32;
        let expected_ctz32 = test_case.second;
        let expected_ctz64 = expected_ctz32.wrapping_add(32);
        let pop32 = CodeStubAssembler::count_trailing_zeros32(
            m,
            TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(m as *mut CodeAssembler, value32)),
        );
        CodeStubAssembler::fast_check(
            m,
            CodeAssembler::word32_equal_word32_t(
                m as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(pop32),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    m as *mut CodeAssembler,
                    expected_ctz32,
                )),
            ),
        );
        if CodeAssembler::is64(m as *const CodeAssembler) {
            // TODO(emrich): enable once 64-bit operations are supported on 32-bit
            // architectures.

            let pop64_ext = CodeStubAssembler::count_trailing_zeros64(
                m,
                TNode::<Word64T>::from_t_node_uint64_t(CodeAssembler::uint64_constant(
                    m as *mut CodeAssembler,
                    value32 as usize,
                )),
            );
            let pop64 = CodeStubAssembler::count_trailing_zeros64(
                m,
                TNode::<Word64T>::from_t_node_uint64_t(CodeAssembler::uint64_constant(
                    m as *mut CodeAssembler,
                    value64,
                )),
            );
            CodeStubAssembler::fast_check(
                m,
                CodeAssembler::word64_equal(
                    m as *mut CodeAssembler,
                    TNode::<Word64T>::from_t_node_int64_t(pop64_ext),
                    TNode::<Word64T>::from_t_node_int64_t(CodeAssembler::int64_constant(
                        m as *mut CodeAssembler,
                        expected_ctz32 as isize,
                    )),
                ),
            );
            CodeStubAssembler::fast_check(
                m,
                CodeAssembler::word64_equal(
                    m as *mut CodeAssembler,
                    TNode::<Word64T>::from_t_node_int64_t(pop64),
                    TNode::<Word64T>::from_t_node_int64_t(CodeAssembler::int64_constant(
                        m as *mut CodeAssembler,
                        expected_ctz64 as isize,
                    )),
                ),
            );
        }
    }
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_COUNT_TRAILING_ZEROS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_count_trailing_zeros() {
    CcTest::construct(
        REGISTER_TEST_COUNT_TRAILING_ZEROS.p(),
        Some(test_count_trailing_zeros),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"CountTrailingZeros".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COUNT_TRAILING_ZEROS.p());
}

pub unsafe fn test_int_ptr_mul_high() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeStubAssembler::smi_untag(
        m,
        CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_86_VALUE.p() }),
        ),
    );
    let res = CodeAssembler::int_ptr_mul_high(m as *mut CodeAssembler, a, b);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, res)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(
        -147694,
        FunctionTester::call_checked_smi::<Smi>(ft, handle::<TaggedSmi, Smi>(Smi::from_int(295387), isolate))
            .deref_smi()
            .value(),
        c"-147694 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()"
    );
    check_eq!(
        -147694,
        signed_mul_high32(i32::MIN, 295387),
        c"-147694 == base::bits::SignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    let _cmp = cmp_eq_impl_isize_i32(-147694, signed_mul_high64(isize::MIN, 295387));
    rt::check!(_cmp, v8_fatal, c"-147694 == base::bits::SignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)");
}

pub static REGISTER_TEST_INT_PTR_MUL_HIGH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_int_ptr_mul_high() {
    CcTest::construct(
        REGISTER_TEST_INT_PTR_MUL_HIGH.p(),
        Some(test_int_ptr_mul_high),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IntPtrMulHigh".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT_PTR_MUL_HIGH.p());
}

pub unsafe fn test_int_ptr_mul_high_constant_foldable() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 295387);
    let res = CodeAssembler::int_ptr_mul_high(m as *mut CodeAssembler, a, b);
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, res)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    check_eq!(
        -147694,
        FunctionTester::call_checked_2(ft).deref_smi().value(),
        c"-147694 == (*ft.CallChecked<Smi>()).value()"
    );
    check_eq!(
        -147694,
        signed_mul_high32(i32::MIN, 295387),
        c"-147694 == base::bits::SignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    let _cmp = cmp_eq_impl_isize_i32(-147694, signed_mul_high64(isize::MIN, 295387));
    rt::check!(_cmp, v8_fatal, c"-147694 == base::bits::SignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)");
}

pub static REGISTER_TEST_INT_PTR_MUL_HIGH_CONSTANT_FOLDABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_int_ptr_mul_high_constant_foldable() {
    CcTest::construct(
        REGISTER_TEST_INT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p(),
        Some(test_int_ptr_mul_high_constant_foldable),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IntPtrMulHighConstantFoldable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p());
}

pub unsafe fn test_uint_ptr_mul_high() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeStubAssembler::smi_untag(
        m,
        CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_130_VALUE.p() }),
        ),
    );
    let res = CodeAssembler::signed_word_t(
        m as *mut CodeAssembler,
        TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::uint_ptr_mul_high(
            m as *mut CodeAssembler,
            CodeAssembler::unsigned_word_t(m as *mut CodeAssembler, TNode::<WordT>::from_t_node_int_ptr_t(a)),
            CodeAssembler::unsigned_word_t(m as *mut CodeAssembler, TNode::<WordT>::from_t_node_int_ptr_t(b)),
        )),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, res)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(
        147693,
        FunctionTester::call_checked_smi::<Smi>(ft, handle::<TaggedSmi, Smi>(Smi::from_int(295387), isolate))
            .deref_smi()
            .value(),
        c"147693 == (*ft.CallChecked<Smi>(handle(Smi::FromInt(295387), isolate))).value()"
    );
    let _cmp = crate::src::base::logging::cmp_eq_impl_i32_2(147693, unsigned_mul_high32(i32::MIN as u32, 295387));
    rt::check!(
        _cmp,
        v8_fatal,
        c"147693 == base::bits::UnsignedMulHigh32( std::numeric_limits<int32_t>::min(), 295387)"
    );
    let _cmp = cmp_eq_impl_i32_usize(147693, unsigned_mul_high64(isize::MIN as usize, 295387));
    rt::check!(
        _cmp,
        v8_fatal,
        c"147693 == base::bits::UnsignedMulHigh64( std::numeric_limits<int64_t>::min(), 295387)"
    );
}

pub static REGISTER_TEST_UINT_PTR_MUL_HIGH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_uint_ptr_mul_high() {
    CcTest::construct(
        REGISTER_TEST_UINT_PTR_MUL_HIGH.p(),
        Some(test_uint_ptr_mul_high),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"UintPtrMulHigh".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT_PTR_MUL_HIGH.p());
}

pub unsafe fn test_uint_ptr_mul_high_constant_foldable() {
    let isolate = CcTest::init_isolate_once();
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, isize::MIN);
    let b = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 295387);
    let res = CodeAssembler::signed_word_t(
        m as *mut CodeAssembler,
        TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::uint_ptr_mul_high(
            m as *mut CodeAssembler,
            CodeAssembler::unsigned_word_t(m as *mut CodeAssembler, TNode::<WordT>::from_t_node_int_ptr_t(a)),
            CodeAssembler::unsigned_word_t(m as *mut CodeAssembler, TNode::<WordT>::from_t_node_int_ptr_t(b)),
        )),
    );
    CodeAssembler::return_(
        m as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m, res)),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    check_eq!(
        147693,
        FunctionTester::call_checked_2(ft).deref_smi().value(),
        c"147693 == (*ft.CallChecked<Smi>()).value()"
    );
    let _cmp = crate::src::base::logging::cmp_eq_impl_i32_2(147693, unsigned_mul_high32(i32::MIN as u32, 295387));
    rt::check!(
        _cmp,
        v8_fatal,
        c"147693 == base::bits::UnsignedMulHigh32( static_cast<uint32_t>(std::numeric_limits<int32_t>::min()), 295387)"
    );
    let _cmp = cmp_eq_impl_i32_usize(147693, unsigned_mul_high64(isize::MIN as usize, 295387));
    rt::check!(
        _cmp,
        v8_fatal,
        c"147693 == base::bits::UnsignedMulHigh64( static_cast<uint64_t>(std::numeric_limits<int64_t>::min()), 295387)"
    );
}

pub static REGISTER_TEST_UINT_PTR_MUL_HIGH_CONSTANT_FOLDABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_uint_ptr_mul_high_constant_foldable() {
    CcTest::construct(
        REGISTER_TEST_UINT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p(),
        Some(test_uint_ptr_mul_high_constant_foldable),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"UintPtrMulHighConstantFoldable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT_PTR_MUL_HIGH_CONSTANT_FOLDABLE.p());
}

pub unsafe fn test_int_ptr_mul_with_overflow() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    {
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, isize::MIN);
        let b = CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_78_VALUE.p() }),
            ),
        );
        let pair = CodeAssembler::int_ptr_mul_with_overflow(m as *mut CodeAssembler, a, b);
        let overflow = CodeAssembler::projection::<IntPtrT, BoolT, BoolT, 1>(m as *mut CodeAssembler, pair);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(m, overflow)),
        );
        rt::object!(
            ft = FunctionTester::construct_with_code(
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        check!(
            is_true_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(-1), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsTrue(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        check!(
            is_false_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(1), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        check!(
            is_true_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(2), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
        );
        check!(
            is_false_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(0), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsFalse(*ft.Call(handle(Smi::FromInt(0), isolate)).ToHandleChecked())"
        );
    }
    {
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let a = CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, isize::MAX);
        let b = CodeStubAssembler::smi_untag(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() }),
            ),
        );
        let pair = CodeAssembler::int_ptr_mul_with_overflow(m as *mut CodeAssembler, a, b);
        let overflow = CodeAssembler::projection::<IntPtrT, BoolT, BoolT, 1>(m as *mut CodeAssembler, pair);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(m, overflow)),
        );
        rt::object!(
            ft = FunctionTester::construct_with_code(
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        check!(
            is_false_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(-1), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsFalse(*ft.Call(handle(Smi::FromInt(-1), isolate)).ToHandleChecked())"
        );
        check!(
            is_false_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(1), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsFalse(*ft.Call(handle(Smi::FromInt(1), isolate)).ToHandleChecked())"
        );
        check!(
            is_true_object(
                FunctionTester::call_with_arg1_smi(ft, handle::<TaggedSmi, Smi>(Smi::from_int(2), isolate))
                    .to_handle_checked()
                    .deref_object()
            ),
            c"IsTrue(*ft.Call(handle(Smi::FromInt(2), isolate)).ToHandleChecked())"
        );
    }
}

pub static REGISTER_TEST_INT_PTR_MUL_WITH_OVERFLOW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_int_ptr_mul_with_overflow() {
    CcTest::construct(
        REGISTER_TEST_INT_PTR_MUL_WITH_OVERFLOW.p(),
        Some(test_int_ptr_mul_with_overflow),
        c"../../test/cctest/test-code-stub-assembler.cc".as_ptr(),
        c"IntPtrMulWithOverflow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT_PTR_MUL_WITH_OVERFLOW.p());
}
