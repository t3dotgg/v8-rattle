// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/object-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_local_handle;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{just, nothing};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrObjectInstanceTypeListOrderTest, UniquePtrObjectInstanceTypeListTest, UniquePtrObjectStructListOrderTest,
    UniquePtrObjectTestAddDataPropertyNameCollisionDeprecatedMapTest,
    UniquePtrObjectTestAddDataPropertyNameCollisionTest, UniquePtrObjectTestConstructorInstanceTypesTest,
    UniquePtrObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest, UniquePtrObjectTestEnumCacheTest,
    UniquePtrObjectTestIsAccessorFunctionTest, UniquePtrObjectTestIsArrowFunctionTest,
    UniquePtrObjectTestIsAsyncFunctionTest, UniquePtrObjectTestIsAsyncGeneratorFunctionTest,
    UniquePtrObjectTestIsBaseConstructorTest, UniquePtrObjectTestIsClassConstructorTest,
    UniquePtrObjectTestIsConciseMethodTest, UniquePtrObjectTestIsConstructableTest,
    UniquePtrObjectTestIsDefaultConstructorTest, UniquePtrObjectTestIsDerivedConstructorTest,
    UniquePtrObjectTestIsFunctionWithoutPrototypeTest, UniquePtrObjectTestIsGeneratorFunctionTest,
    UniquePtrObjectTestJSObjectCopyTest, UniquePtrObjectTestLookupIteratorWithStringLookupStartObjectTest,
    UniquePtrObjectTestNoSideEffectsToMaybeStringWithProxyTest, UniquePtrObjectTestNoSideEffectsToStringTest,
    UniquePtrObjectTestObjectMethodsThatTruncateMinusZeroTest, UniquePtrObjectTestToUint32Test,
    UniquePtrObjectWithIsolateDictionaryGrowthTest,
    UniquePtrTestWithNativeContextCanOnlyAccessFixedFormalParametersTest,
    UniquePtrTestWithNativeContextContextMapsTest, UniquePtrTestWithNativeContextEmptyFunctionScopeInfoTest,
    UniquePtrTestWithNativeContextInitialObjectsTest, UniquePtrTestWithNativeContextUnusedParametersTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_4, check_ne_2, cmp_eq_impl_tagged_tagged, cmp_eq_impl_tagged_tagged_2,
    v8_fatal,
};
use crate::src::common::globals::{AllocationType, MinimumCapacity, NewJSObjectType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, indirect_handle_with_isolate,
};
use crate::src::objects::instance_type;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::descriptor_array::EnumCache;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, Dictionary, HAS_DETAILS, NumberDictionary, NumberDictionaryBaseShape, NumberDictionaryShape,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::{
    FunctionKind, is_accessor_function, is_arrow_function, is_async_function, is_async_generator_function,
    is_base_constructor, is_class_constructor, is_concise_method, is_constructable, is_default_constructor,
    is_derived_constructor, is_function_without_prototype, is_generator_function,
};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::is_js_function;
use crate::src::objects::instance_type::{IS_NOT_STRING_MASK, InstanceType, STRING_TAG};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{is_number, is_smi_object, is_zero};
use crate::src::objects::objects::{EnforceDefineSemantics, Object, is_minus_zero};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::property_details::{INVALID_ENUM_CACHE_SENTINEL, NONE, PropertyCellType, PropertyDetails};
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfoFlags};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSPrototype;
use crate::test_::shared::copies::src::base::logging::cmp_ne_impl;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_i32_i32, cmp_helper_le_instance_type, cmp_helper_lt_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_isolate_with_internal_isolate_mixin,
    get_type_id_test_with_native_context,
};
use crate::test_::unittests::test_utils::{
    InternalTestWithIsolate, TestWithContext, TestWithIsolate, TestWithNativeContext,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_lt, expect_eq, expect_eq_2,
    expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_in_string_instance_type_list(instance_type: InstanceType) -> bool {
    match instance_type {
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
        | instance_types::SEQ_TWO_BYTE_STRING_TYPE
        | instance_types::SEQ_ONE_BYTE_STRING_TYPE
        | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE
        | instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE
        | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
        | instance_types::CONS_TWO_BYTE_STRING_TYPE
        | instance_types::CONS_ONE_BYTE_STRING_TYPE
        | instance_types::SLICED_TWO_BYTE_STRING_TYPE
        | instance_types::SLICED_ONE_BYTE_STRING_TYPE
        | instance_types::THIN_TWO_BYTE_STRING_TYPE
        | instance_types::THIN_ONE_BYTE_STRING_TYPE => true,
        _ => {
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_instance_type(c"InstanceType::FIRST_NONSTRING_TYPE".p(), c"instance_type".p(), Ptr::to(&mut instance_types::FIRST_NONSTRING_TYPE), instance_type.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            35,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            false
        }
    }
}

pub unsafe fn check_one_instance_type(instance_type: InstanceType) {
    if is_in_string_instance_type_list(instance_type) {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool((instance_type as u32 & IS_NOT_STRING_MASK) == STRING_TAG),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a =
                t.shl_i8_array::<33>(Ptr::new(rt::literal(b"Failing IsString mask check for \0"))).shl_2(instance_type);
            let a_2 = string_view::of(c"../../test/unittests/objects/object-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"(instance_type & kIsNotStringMask) == kStringTag".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a_2,
                    42,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(a);
        }
    } else {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool((instance_type as u32 & IS_NOT_STRING_MASK) == STRING_TAG),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = t
                .shl_i8_array::<34>(Ptr::new(rt::literal(b"Failing !IsString mask check for \0")))
                .shl_2(instance_type);
            let a_2 = string_view::of(c"../../test/unittests/objects/object-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"(instance_type & kIsNotStringMask) == kStringTag".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a_2,
                    45,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(a);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectInstanceTypeListTest {
    pub base: Test,
}

rt::derives!(ObjectInstanceTypeListTest, base: Test);

impl ObjectInstanceTypeListTest {
    pub unsafe fn test_body(&self) {
        check_one_instance_type(instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SEQ_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::CONS_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SLICED_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::THIN_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SEQ_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::CONS_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SLICED_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::THIN_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE);
        check_one_instance_type(instance_types::SYMBOL_TYPE);
        check_one_instance_type(instance_types::BIG_INT_BASE_TYPE);
        check_one_instance_type(instance_types::HEAP_NUMBER_TYPE);
        check_one_instance_type(instance_types::ODDBALL_TYPE);
        check_one_instance_type(instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE);
        check_one_instance_type(instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE);
        check_one_instance_type(instance_types::ASYNC_RESUME_TASK_TYPE);
        check_one_instance_type(instance_types::CALLABLE_TASK_TYPE);
        check_one_instance_type(instance_types::CALLBACK_TASK_TYPE);
        check_one_instance_type(instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE);
        check_one_instance_type(instance_types::LOAD_HANDLER_TYPE);
        check_one_instance_type(instance_types::STORE_HANDLER_TYPE);
        check_one_instance_type(instance_types::ACCESS_CHECK_INFO_TYPE);
        check_one_instance_type(instance_types::ACCESSOR_PAIR_TYPE);
        check_one_instance_type(instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE);
        check_one_instance_type(instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE);
        check_one_instance_type(instance_types::ASYNC_GENERATOR_REQUEST_TYPE);
        check_one_instance_type(instance_types::BREAK_POINT_TYPE);
        check_one_instance_type(instance_types::BREAK_POINT_INFO_TYPE);
        check_one_instance_type(instance_types::BYTECODE_WRAPPER_TYPE);
        check_one_instance_type(instance_types::CALL_SITE_INFO_TYPE);
        check_one_instance_type(instance_types::CLASS_BOILERPLATE_TYPE);
        check_one_instance_type(instance_types::CLASS_POSITIONS_TYPE);
        check_one_instance_type(instance_types::CODE_WRAPPER_TYPE);
        check_one_instance_type(instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE);
        check_one_instance_type(instance_types::ENUM_CACHE_TYPE);
        check_one_instance_type(instance_types::ERROR_STACK_DATA_TYPE);
        check_one_instance_type(instance_types::FEEDBACK_CELL_TYPE);
        check_one_instance_type(instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE);
        check_one_instance_type(instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE);
        check_one_instance_type(instance_types::MODULE_REQUEST_TYPE);
        check_one_instance_type(instance_types::PROMISE_CAPABILITY_TYPE);
        check_one_instance_type(instance_types::PROMISE_REACTION_TYPE);
        check_one_instance_type(instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE);
        check_one_instance_type(instance_types::PROTOTYPE_INFO_TYPE);
        check_one_instance_type(instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE);
        check_one_instance_type(instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE);
        check_one_instance_type(instance_types::REG_EXP_DATA_WRAPPER_TYPE);
        check_one_instance_type(instance_types::SCRIPT_TYPE);
        check_one_instance_type(instance_types::SCRIPT_OR_MODULE_TYPE);
        check_one_instance_type(instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE);
        check_one_instance_type(instance_types::STACK_FRAME_INFO_TYPE);
        check_one_instance_type(instance_types::STACK_TRACE_INFO_TYPE);
        check_one_instance_type(instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE);
        check_one_instance_type(instance_types::TUPLE2_TYPE);
        check_one_instance_type(instance_types::WASM_EXCEPTION_TAG_TYPE);
        check_one_instance_type(instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE);
        check_one_instance_type(instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE);
        check_one_instance_type(instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE);
        check_one_instance_type(instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE);
        check_one_instance_type(instance_types::REG_EXP_DATA_TYPE);
        check_one_instance_type(instance_types::ATOM_REG_EXP_DATA_TYPE);
        check_one_instance_type(instance_types::IR_REG_EXP_DATA_TYPE);
        check_one_instance_type(instance_types::WASM_FUNCTION_DATA_TYPE);
        check_one_instance_type(instance_types::WASM_CAPI_FUNCTION_DATA_TYPE);
        check_one_instance_type(instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE);
        check_one_instance_type(instance_types::BYTECODE_ARRAY_TYPE);
        check_one_instance_type(instance_types::CODE_TYPE);
        check_one_instance_type(instance_types::DEBUG_INFO_TYPE);
        check_one_instance_type(instance_types::INTERPRETER_DATA_TYPE);
        check_one_instance_type(instance_types::WASM_DISPATCH_TABLE_TYPE);
        check_one_instance_type(instance_types::WASM_INTERNAL_FUNCTION_TYPE);
        check_one_instance_type(instance_types::WASM_SUSPENDER_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE);
        check_one_instance_type(instance_types::PROTECTED_FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::TRUSTED_BYTE_ARRAY_TYPE);
        check_one_instance_type(instance_types::TRUSTED_FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::INSTRUCTION_STREAM_TYPE);
        check_one_instance_type(instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE);
        check_one_instance_type(instance_types::TRUSTED_FOREIGN_TYPE);
        check_one_instance_type(instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE);
        check_one_instance_type(instance_types::WASM_IMPORT_DATA_TYPE);
        check_one_instance_type(instance_types::MAP_TYPE);
        check_one_instance_type(instance_types::WASM_CUSTOM_MAP_TYPE);
        check_one_instance_type(instance_types::FOREIGN_TYPE);
        check_one_instance_type(instance_types::FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::HASH_TABLE_TYPE);
        check_one_instance_type(instance_types::EPHEMERON_HASH_TABLE_TYPE);
        check_one_instance_type(instance_types::GLOBAL_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::NAME_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE);
        check_one_instance_type(instance_types::NUMBER_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::REGISTERED_SYMBOL_TABLE_TYPE);
        check_one_instance_type(instance_types::SIMPLE_NAME_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::ORDERED_HASH_MAP_TYPE);
        check_one_instance_type(instance_types::ORDERED_HASH_SET_TYPE);
        check_one_instance_type(instance_types::ORDERED_NAME_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::WEAK_FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::TRANSITION_ARRAY_TYPE);
        check_one_instance_type(instance_types::BYTE_ARRAY_TYPE);
        check_one_instance_type(instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE);
        check_one_instance_type(instance_types::FIXED_DOUBLE_ARRAY_TYPE);
        check_one_instance_type(instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE);
        check_one_instance_type(instance_types::REG_EXP_MATCH_INFO_TYPE);
        check_one_instance_type(instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE);
        check_one_instance_type(instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE);
        check_one_instance_type(instance_types::AWAIT_CONTEXT_TYPE);
        check_one_instance_type(instance_types::BLOCK_CONTEXT_TYPE);
        check_one_instance_type(instance_types::CATCH_CONTEXT_TYPE);
        check_one_instance_type(instance_types::DEBUG_EVALUATE_CONTEXT_TYPE);
        check_one_instance_type(instance_types::EVAL_CONTEXT_TYPE);
        check_one_instance_type(instance_types::FUNCTION_CONTEXT_TYPE);
        check_one_instance_type(instance_types::MODULE_CONTEXT_TYPE);
        check_one_instance_type(instance_types::NATIVE_CONTEXT_TYPE);
        check_one_instance_type(instance_types::SCRIPT_CONTEXT_TYPE);
        check_one_instance_type(instance_types::WITH_CONTEXT_TYPE);
        check_one_instance_type(instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOFAN_BITSET_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOFAN_RANGE_TYPE_TYPE);
        check_one_instance_type(instance_types::TURBOFAN_UNION_TYPE_TYPE);
        check_one_instance_type(instance_types::SMALL_ORDERED_HASH_MAP_TYPE);
        check_one_instance_type(instance_types::SMALL_ORDERED_HASH_SET_TYPE);
        check_one_instance_type(instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::FUNCTION_TEMPLATE_INFO_TYPE);
        check_one_instance_type(instance_types::OBJECT_TEMPLATE_INFO_TYPE);
        check_one_instance_type(instance_types::DICTIONARY_TEMPLATE_INFO_TYPE);
        check_one_instance_type(instance_types::SOURCE_TEXT_MODULE_TYPE);
        check_one_instance_type(instance_types::SYNTHETIC_MODULE_TYPE);
        check_one_instance_type(instance_types::ACCESSOR_INFO_TYPE);
        check_one_instance_type(instance_types::ALLOCATION_SITE_TYPE);
        check_one_instance_type(instance_types::ARRAY_LIST_TYPE);
        check_one_instance_type(instance_types::CELL_TYPE);
        check_one_instance_type(instance_types::CONTEXT_CELL_TYPE);
        check_one_instance_type(instance_types::COVERAGE_INFO_TYPE);
        check_one_instance_type(instance_types::CPP_GCMANAGED_BASE_TYPE);
        check_one_instance_type(instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE);
        check_one_instance_type(instance_types::DESCRIPTOR_ARRAY_TYPE);
        check_one_instance_type(instance_types::DOUBLE_STRING_CACHE_TYPE);
        check_one_instance_type(instance_types::EMBEDDER_DATA_ARRAY_TYPE);
        check_one_instance_type(instance_types::FEEDBACK_METADATA_TYPE);
        check_one_instance_type(instance_types::FEEDBACK_VECTOR_TYPE);
        check_one_instance_type(instance_types::FILLER_TYPE);
        check_one_instance_type(instance_types::FREE_SPACE_TYPE);
        check_one_instance_type(instance_types::HASH_SEED_WRAPPER_TYPE);
        check_one_instance_type(instance_types::HOLE_TYPE);
        check_one_instance_type(instance_types::INTERCEPTOR_INFO_TYPE);
        check_one_instance_type(instance_types::MEGA_DOM_HANDLER_TYPE);
        check_one_instance_type(instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE);
        check_one_instance_type(instance_types::PREPARSE_DATA_TYPE);
        check_one_instance_type(instance_types::PROPERTY_ARRAY_TYPE);
        check_one_instance_type(instance_types::PROPERTY_CELL_TYPE);
        check_one_instance_type(instance_types::SCOPE_INFO_TYPE);
        check_one_instance_type(instance_types::SCRIPT_CONTEXT_TABLE_TYPE);
        check_one_instance_type(instance_types::SHARED_FUNCTION_INFO_TYPE);
        check_one_instance_type(instance_types::SORT_STATE_TYPE);
        check_one_instance_type(instance_types::SWISS_NAME_DICTIONARY_TYPE);
        check_one_instance_type(instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE);
        check_one_instance_type(instance_types::WASM_CONTINUATION_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_FAST_API_CALL_DATA_TYPE);
        check_one_instance_type(instance_types::WASM_FUNC_REF_TYPE);
        check_one_instance_type(instance_types::WASM_NULL_TYPE);
        check_one_instance_type(instance_types::WASM_RESUME_DATA_TYPE);
        check_one_instance_type(instance_types::WASM_STACK_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_STRING_VIEW_ITER_TYPE);
        check_one_instance_type(instance_types::WASM_TYPE_INFO_TYPE);
        check_one_instance_type(instance_types::WEAK_ARRAY_LIST_TYPE);
        check_one_instance_type(instance_types::WEAK_CELL_TYPE);
        check_one_instance_type(instance_types::WASM_ARRAY_TYPE);
        check_one_instance_type(instance_types::WASM_STRUCT_TYPE);
        check_one_instance_type(instance_types::JS_PROXY_TYPE);
        check_one_instance_type(instance_types::JS_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_MODULE_NAMESPACE_TYPE);
        check_one_instance_type(instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE);
        check_one_instance_type(instance_types::JS_GLOBAL_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_GLOBAL_PROXY_TYPE);
        check_one_instance_type(instance_types::JS_SPECIAL_API_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_PRIMITIVE_WRAPPER_TYPE);
        check_one_instance_type(instance_types::JS_API_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_DATA_VIEW_TYPE);
        check_one_instance_type(instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE);
        check_one_instance_type(instance_types::JS_TYPED_ARRAY_TYPE);
        check_one_instance_type(instance_types::JS_DETACHED_TYPED_ARRAY_TYPE);
        check_one_instance_type(instance_types::JS_ARRAY_BUFFER_TYPE);
        check_one_instance_type(instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::JS_CLASS_CONSTRUCTOR_TYPE);
        check_one_instance_type(instance_types::JS_BOUND_FUNCTION_TYPE);
        check_one_instance_type(instance_types::JS_WRAPPED_FUNCTION_TYPE);
        check_one_instance_type(instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_OBJECT_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_PROMISE_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_REG_EXP_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_SET_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_DROP_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_FILTER_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_MAP_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_TAKE_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_ZIP_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE);
        check_one_instance_type(instance_types::JS_MAP_KEY_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_MAP_VALUE_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_SET_VALUE_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_DISPOSABLE_STACK_BASE_TYPE);
        check_one_instance_type(instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE);
        check_one_instance_type(instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE);
        check_one_instance_type(instance_types::JS_GENERATOR_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_MAP_TYPE);
        check_one_instance_type(instance_types::JS_SET_TYPE);
        check_one_instance_type(instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE);
        check_one_instance_type(instance_types::JS_PROMISE_TYPE);
        check_one_instance_type(instance_types::JS_WEAK_MAP_TYPE);
        check_one_instance_type(instance_types::JS_WEAK_SET_TYPE);
        check_one_instance_type(instance_types::JS_ARGUMENTS_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_ARRAY_TYPE);
        check_one_instance_type(instance_types::JS_ARRAY_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_COLLATOR_TYPE);
        check_one_instance_type(instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_DATE_TYPE);
        check_one_instance_type(instance_types::JS_DATE_TIME_FORMAT_TYPE);
        check_one_instance_type(instance_types::JS_DISPLAY_NAMES_TYPE);
        check_one_instance_type(instance_types::JS_DURATION_FORMAT_TYPE);
        check_one_instance_type(instance_types::JS_ERROR_TYPE);
        check_one_instance_type(instance_types::JS_EXTERNAL_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_FINALIZATION_REGISTRY_TYPE);
        check_one_instance_type(instance_types::JS_LIST_FORMAT_TYPE);
        check_one_instance_type(instance_types::JS_LOCALE_TYPE);
        check_one_instance_type(instance_types::JS_MESSAGE_OBJECT_TYPE);
        check_one_instance_type(instance_types::JS_NUMBER_FORMAT_TYPE);
        check_one_instance_type(instance_types::JS_PLURAL_RULES_TYPE);
        check_one_instance_type(instance_types::JS_RAW_JSON_TYPE);
        check_one_instance_type(instance_types::JS_REG_EXP_TYPE);
        check_one_instance_type(instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_RELATIVE_TIME_FORMAT_TYPE);
        check_one_instance_type(instance_types::JS_SEGMENT_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_SEGMENTER_TYPE);
        check_one_instance_type(instance_types::JS_SEGMENTS_TYPE);
        check_one_instance_type(instance_types::JS_SHADOW_REALM_TYPE);
        check_one_instance_type(instance_types::JS_STRING_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_DURATION_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_INSTANT_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE);
        check_one_instance_type(instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE);
        check_one_instance_type(instance_types::JS_V8_BREAK_ITERATOR_TYPE);
        check_one_instance_type(instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE);
        check_one_instance_type(instance_types::JS_WEAK_REF_TYPE);
        check_one_instance_type(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE);
        check_one_instance_type(instance_types::WASM_EXCEPTION_PACKAGE_TYPE);
        check_one_instance_type(instance_types::WASM_GLOBAL_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_INSTANCE_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_MEMORY_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_MODULE_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_SUSPENDING_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_TABLE_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_TAG_OBJECT_TYPE);
        check_one_instance_type(instance_types::WASM_VALUE_OBJECT_TYPE);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>))).0),
            c"InstanceTypeList".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectInstanceTypeListTest>(
                    TestFactoryImpl::<ObjectInstanceTypeListTest>::new_object_instance_type_list_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectInstanceTypeListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_INSTANCE_TYPE_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectInstanceTypeListTestVtable {
    pub destroy: unsafe fn(*mut ObjectInstanceTypeListTest),
    pub delete: unsafe fn(*mut ObjectInstanceTypeListTest),
    pub set_up: unsafe fn(*mut ObjectInstanceTypeListTest),
    pub tear_down: unsafe fn(*mut ObjectInstanceTypeListTest),
    pub test_body: unsafe fn(*mut ObjectInstanceTypeListTest),
    pub setup: unsafe fn(*mut ObjectInstanceTypeListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_INSTANCE_TYPE_LIST_TEST_VTABLE: rt::Const<(rt::VTable<ObjectInstanceTypeListTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectInstanceTypeListTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectInstanceTypeListOrderTest {
    pub base: Test,
}

rt::derives!(ObjectInstanceTypeListOrderTest, base: Test);

impl ObjectInstanceTypeListOrderTest {
    pub unsafe fn test_body(&self) {
        let mut current: i32 = 0;
        let mut prev: i32 = -1;
        let mut current_type = current as InstanceType;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_instance_type(c"current_type".p(), c"InstanceType::FIRST_TYPE".p(), current_type.p(), Ptr::to(&mut instance_types::FIRST_TYPE)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        63,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_instance_type(c"current_type".p(), c"InstanceType::INTERNALIZED_TWO_BYTE_STRING_TYPE".p(), current_type.p(), Ptr::to(&mut instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        64,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        current_type = instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SEQ_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CONS_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SLICED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::THIN_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SEQ_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CONS_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SLICED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::THIN_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"prev".p(), c"current".p(), prev.p(), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<37>(Ptr::new(rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0")))
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
    }
}

pub static OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_instance_type_list_order_test_test_info() {
    *OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>))).0),
            c"InstanceTypeListOrder".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    59,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                59,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectInstanceTypeListOrderTest>(
                    TestFactoryImpl::<ObjectInstanceTypeListOrderTest>::new_object_instance_type_list_order_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectInstanceTypeListOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectInstanceTypeListOrderTestVtable {
    pub destroy: unsafe fn(*mut ObjectInstanceTypeListOrderTest),
    pub delete: unsafe fn(*mut ObjectInstanceTypeListOrderTest),
    pub set_up: unsafe fn(*mut ObjectInstanceTypeListOrderTest),
    pub tear_down: unsafe fn(*mut ObjectInstanceTypeListOrderTest),
    pub test_body: unsafe fn(*mut ObjectInstanceTypeListOrderTest),
    pub setup: unsafe fn(*mut ObjectInstanceTypeListOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_VTABLE: rt::Const<
    (rt::VTable<ObjectInstanceTypeListOrderTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectInstanceTypeListOrderTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStructListOrderTest {
    pub base: Test,
}

rt::derives!(ObjectStructListOrderTest, base: Test);

impl ObjectStructListOrderTest {
    pub unsafe fn test_body(&self) {
        let mut current = instance_types::FIRST_STRUCT_TYPE as i32;
        let mut prev = current.wrapping_sub(1);
        assert_lt!(Ptr::to(&mut 0), prev.p(), c"0", c"prev", c"../../test/unittests/objects/object-unittest.cc", 88);
        let mut current_type = instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ASYNC_RESUME_TASK_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CALLABLE_TASK_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CALLBACK_TASK_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ACCESS_CHECK_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ACCESSOR_PAIR_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ASYNC_GENERATOR_REQUEST_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::BREAK_POINT_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::BREAK_POINT_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::BYTECODE_WRAPPER_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CALL_SITE_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CLASS_BOILERPLATE_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CLASS_POSITIONS_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::CODE_WRAPPER_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ENUM_CACHE_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::ERROR_STACK_DATA_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::MODULE_REQUEST_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_CAPABILITY_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_REACTION_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROTOTYPE_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::REG_EXP_DATA_WRAPPER_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SCRIPT_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SCRIPT_OR_MODULE_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::STACK_FRAME_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::STACK_TRACE_INFO_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::TUPLE2_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
        current_type = instance_types::WASM_EXCEPTION_TAG_TYPE;
        current = current_type as i32;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"prev + 1".p(), c"current".p(), Ptr::to(&mut prev.wrapping_add(1)), current.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b" STRUCT_LIST is not ordered: \0")))
                    .shl_i8_array::<9>(Ptr::new(rt::literal(b" last = \0")))
                    .shl_2(prev as InstanceType)
                    .shl_i8_array::<16>(Ptr::new(rt::literal(b" vs. current = \0")))
                    .shl_2(current_type);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        prev = current;
    }
}

pub static OBJECT_STRUCT_LIST_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_struct_list_order_test_test_info() {
    *OBJECT_STRUCT_LIST_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>))).0),
            c"StructListOrder".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    85,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                85,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                85,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectStructListOrderTest>(
                    TestFactoryImpl::<ObjectStructListOrderTest>::new_object_struct_list_order_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectStructListOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_STRUCT_LIST_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStructListOrderTestVtable {
    pub destroy: unsafe fn(*mut ObjectStructListOrderTest),
    pub delete: unsafe fn(*mut ObjectStructListOrderTest),
    pub set_up: unsafe fn(*mut ObjectStructListOrderTest),
    pub tear_down: unsafe fn(*mut ObjectStructListOrderTest),
    pub test_body: unsafe fn(*mut ObjectStructListOrderTest),
    pub setup: unsafe fn(*mut ObjectStructListOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_STRUCT_LIST_ORDER_TEST_VTABLE: rt::Const<(rt::VTable<ObjectStructListOrderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectStructListOrderTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithIsolateDictionaryGrowthTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ObjectWithIsolateDictionaryGrowthTest, base: InternalTestWithIsolate);

impl ObjectWithIsolateDictionaryGrowthTest {
    pub unsafe fn test_body(&self) {
        let mut dict = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
            self.isolate(),
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_null(self.isolate().factory().null_value());
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        // This test documents the expected growth behavior of a dictionary getting
        // elements added to it one by one.
        const { assert!(HashTableBase::MIN_CAPACITY == 4) };
        let mut i: u32 = 1;
        // 3 elements fit into the initial capacity.
        while i <= 3 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
            >(self.isolate(), dict, i, value, details, Ptr::null());
            check_eq_4!(4, dict.capacity(), c"4 == dict->Capacity()");
            i += 1;
        }
        // 4th element triggers growth.
        rt::dcheck!(4 == i);
        while i <= 5 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
            >(self.isolate(), dict, i, value, details, Ptr::null());
            check_eq_4!(8, dict.capacity(), c"8 == dict->Capacity()");
            i += 1;
        }
        // 6th element triggers growth.
        rt::dcheck!(6 == i);
        while i <= 11 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
            >(self.isolate(), dict, i, value, details, Ptr::null());
            check_eq_4!(16, dict.capacity(), c"16 == dict->Capacity()");
            i += 1;
        }
        // 12th element triggers growth.
        rt::dcheck!(12 == i);
        while i <= 21 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
            >(self.isolate(), dict, i, value, details, Ptr::null());
            check_eq_4!(32, dict.capacity(), c"32 == dict->Capacity()");
            i += 1;
        }
        // 22nd element triggers growth.
        rt::dcheck!(22 == i);
        while i <= 43 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
            >(self.isolate(), dict, i, value, details, Ptr::null());
            check_eq_4!(64, dict.capacity(), c"64 == dict->Capacity()");
            i += 1;
        }
        // 44th element triggers growth.
        rt::dcheck!(44 == i);
        while i <= 50 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
            >(self.isolate(), dict, i, value, details, Ptr::null());
            check_eq_4!(128, dict.capacity(), c"128 == dict->Capacity()");
            i += 1;
        }
        // If we grow by larger chunks, the next (sufficiently big) power of 2 is
        // chosen as the capacity.
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
            self.isolate(),
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::ensure_capacity::<_, 0>(
            self.isolate(),
            dict,
            65,
            AllocationType::Young,
        );
        check_eq_4!(128, dict.capacity(), c"128 == dict->Capacity()");
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
            self.isolate(),
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::ensure_capacity::<_, 0>(
            self.isolate(),
            dict,
            30,
            AllocationType::Young,
        );
        check_eq_4!(64, dict.capacity(), c"64 == dict->Capacity()");
    }
}

pub static OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_with_isolate_dictionary_growth_test_test_info() {
    *OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"DictionaryGrowth".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 105), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectWithIsolateDictionaryGrowthTest>(TestFactoryImpl::<ObjectWithIsolateDictionaryGrowthTest>::new_object_with_isolate_dictionary_growth_test())).0).release().cast())
    };
}

impl ObjectWithIsolateDictionaryGrowthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithIsolateDictionaryGrowthTestVtable {
    pub destroy: unsafe fn(*mut ObjectWithIsolateDictionaryGrowthTest),
    pub delete: unsafe fn(*mut ObjectWithIsolateDictionaryGrowthTest),
    pub set_up: unsafe fn(*mut ObjectWithIsolateDictionaryGrowthTest),
    pub tear_down: unsafe fn(*mut ObjectWithIsolateDictionaryGrowthTest),
    pub test_body: unsafe fn(*mut ObjectWithIsolateDictionaryGrowthTest),
    pub setup: unsafe fn(*mut ObjectWithIsolateDictionaryGrowthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectWithIsolateDictionaryGrowthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectWithIsolateDictionaryGrowthTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextContextMapsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextContextMapsTest, base: TestWithNativeContext);

impl TestWithNativeContextContextMapsTest {
    pub unsafe fn test_body(&self) {
        let verify_function_prototype_map = move |stored_map_context_index: i32, stored_ctor_context_index: i32| {
            let context = <DirectHandle<Context>>::from_direct_handle_native_context(self.native_context());
            let this_map = <DirectHandle<Map>>::with_object(
                cast::<Map, Object, _, Tagged<Map>>(context.get_no_cell(stored_map_context_index)),
                TestWithIsolate::i_isolate(self),
            );
            let fun = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, Object, _, Tagged<JSFunction>>(context.get_no_cell(stored_ctor_context_index)),
                TestWithIsolate::i_isolate(self),
            );
            let proto = <DirectHandle<JSObject>>::with_object(
                cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(fun.initial_map().prototype()),
                TestWithIsolate::i_isolate(self),
            );
            let that_map = <DirectHandle<Map>>::with_object(proto.map(), TestWithIsolate::i_isolate(self));
            expect_true!(
                proto.has_fast_properties(),
                c"../../test/unittests/objects/object-unittest.cc",
                c"proto->HasFastProperties()",
                176
            );
            expect_eq_2!(
                Ptr::to(&mut this_map.deref()),
                Ptr::to(&mut that_map.deref()),
                Tagged<Map>,
                Tagged<Map>,
                c"*this_map",
                c"*that_map",
                c"../../test/unittests/objects/object-unittest.cc",
                177
            );
        };
        verify_function_prototype_map(
            ContextField::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            ContextField::STRING_FUNCTION_INDEX as i32,
        );
        verify_function_prototype_map(
            ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32,
            ContextField::REGEXP_FUNCTION_INDEX as i32,
        );
        verify_function_prototype_map(
            ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            ContextField::OBJECT_FUNCTION_INDEX as i32,
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_context_maps_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"ContextMaps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 161), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextContextMapsTest>(TestFactoryImpl::<TestWithNativeContextContextMapsTest>::new_test_with_native_context_context_maps_test())).0).release().cast())
    };
}

impl TestWithNativeContextContextMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextContextMapsTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextContextMapsTest),
    pub delete: unsafe fn(*mut TestWithNativeContextContextMapsTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextContextMapsTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextContextMapsTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextContextMapsTest),
    pub setup: unsafe fn(*mut TestWithNativeContextContextMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextContextMapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextContextMapsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextInitialObjectsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextInitialObjectsTest, base: TestWithNativeContext);

impl TestWithNativeContextInitialObjectsTest {
    pub unsafe fn test_body(&self) {
        // Initial ArrayIterator prototype.
        expect_eq!(
            Ptr::to(&mut self.native_context().initial_array_iterator_prototype()),
            Ptr::to(&mut self.run_js_js_object(c"[][Symbol.iterator]().__proto__".p()).deref()),
            Tagged<JSObject>,
            Tagged<JSObject>,
            c"native_context()->initial_array_iterator_prototype()",
            c"*RunJS<JSObject>(\"[][Symbol.iterator]().__proto__\")",
            c"../../test/unittests/objects/object-unittest.cc",
            191
        );
        // Initial Array prototype.
        expect_eq!(
            Ptr::to(&mut self.native_context().initial_array_prototype()),
            Ptr::to(&mut self.run_js_js_object(c"Array.prototype".p()).deref()),
            Tagged<JSObject>,
            Tagged<JSObject>,
            c"native_context()->initial_array_prototype()",
            c"*RunJS<JSObject>(\"Array.prototype\")",
            c"../../test/unittests/objects/object-unittest.cc",
            194
        );
        // Initial Generator prototype.
        expect_eq!(
            Ptr::to(&mut self.native_context().initial_generator_prototype()),
            Ptr::to(&mut self.run_js_js_object(c"(function*(){}).__proto__.prototype".p()).deref()),
            Tagged<JSObject>,
            Tagged<JSObject>,
            c"native_context()->initial_generator_prototype()",
            c"*RunJS<JSObject>(\"(function*(){}).__proto__.prototype\")",
            c"../../test/unittests/objects/object-unittest.cc",
            197
        );
        // Initial Iterator prototype.
        expect_eq!(
            Ptr::to(&mut self.native_context().initial_iterator_prototype()),
            Ptr::to(&mut self.run_js_js_object(c"[][Symbol.iterator]().__proto__.__proto__".p()).deref()),
            Tagged<JSObject>,
            Tagged<JSObject>,
            c"native_context()->initial_iterator_prototype()",
            c"*RunJS<JSObject>(\"[][Symbol.iterator]().__proto__.__proto__\")",
            c"../../test/unittests/objects/object-unittest.cc",
            200
        );
        // Initial Object prototype.
        expect_eq_2!(
            Ptr::to(&mut self.native_context().initial_object_prototype()),
            Ptr::to(&mut self.run_js_js_object(c"Object.prototype".p()).deref()),
            Tagged<JSObject>,
            Tagged<JSObject>,
            c"native_context()->initial_object_prototype()",
            c"*RunJS<JSObject>(\"Object.prototype\")",
            c"../../test/unittests/objects/object-unittest.cc",
            203
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_initial_objects_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"InitialObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 188), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextInitialObjectsTest>(TestFactoryImpl::<TestWithNativeContextInitialObjectsTest>::new_test_with_native_context_initial_objects_test())).0).release().cast())
    };
}

impl TestWithNativeContextInitialObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextInitialObjectsTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextInitialObjectsTest),
    pub delete: unsafe fn(*mut TestWithNativeContextInitialObjectsTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextInitialObjectsTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextInitialObjectsTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextInitialObjectsTest),
    pub setup: unsafe fn(*mut TestWithNativeContextInitialObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextInitialObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextInitialObjectsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextEmptyFunctionScopeInfoTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextEmptyFunctionScopeInfoTest, base: TestWithNativeContext);

impl TestWithNativeContextEmptyFunctionScopeInfoTest {
    pub unsafe fn test_body(&self) {
        // Check that the empty_function has a properly set up ScopeInfo.
        let function = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"(function(){})".p()));
        let scope_info =
            <DirectHandle<ScopeInfo>>::with_object(function.shared().scope_info(), TestWithIsolate::i_isolate(self));
        let empty_function_scope_info = <DirectHandle<ScopeInfo>>::with_object(
            self.isolate().empty_function().shared().scope_info(),
            TestWithIsolate::i_isolate(self),
        );
        expect_eq!(
            Ptr::to(&mut scope_info.flags()),
            Ptr::to(&mut empty_function_scope_info.flags()),
            ScopeInfoFlags,
            ScopeInfoFlags,
            c"scope_info->flags()",
            c"empty_function_scope_info->flags()",
            c"../../test/unittests/objects/object-unittest.cc",
            215
        );
        expect_eq!(
            Ptr::to(&mut scope_info.parameter_count()),
            Ptr::to(&mut empty_function_scope_info.parameter_count()),
            i32,
            i32,
            c"scope_info->ParameterCount()",
            c"empty_function_scope_info->ParameterCount()",
            c"../../test/unittests/objects/object-unittest.cc",
            217
        );
        expect_eq_2!(
            Ptr::to(&mut scope_info.context_local_count()),
            Ptr::to(&mut empty_function_scope_info.context_local_count()),
            i32,
            i32,
            c"scope_info->ContextLocalCount()",
            c"empty_function_scope_info->ContextLocalCount()",
            c"../../test/unittests/objects/object-unittest.cc",
            219
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_empty_function_scope_info_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyFunctionScopeInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 206), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextEmptyFunctionScopeInfoTest>(TestFactoryImpl::<TestWithNativeContextEmptyFunctionScopeInfoTest>::new_test_with_native_context_empty_function_scope_info_test())).0).release().cast())
    };
}

impl TestWithNativeContextEmptyFunctionScopeInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextEmptyFunctionScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextEmptyFunctionScopeInfoTest),
    pub delete: unsafe fn(*mut TestWithNativeContextEmptyFunctionScopeInfoTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextEmptyFunctionScopeInfoTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextEmptyFunctionScopeInfoTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextEmptyFunctionScopeInfoTest),
    pub setup: unsafe fn(*mut TestWithNativeContextEmptyFunctionScopeInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextEmptyFunctionScopeInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextEmptyFunctionScopeInfoTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextCanOnlyAccessFixedFormalParametersTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextCanOnlyAccessFixedFormalParametersTest, base: TestWithNativeContext);

impl TestWithNativeContextCanOnlyAccessFixedFormalParametersTest {
    pub unsafe fn test_body(&self) {
        let run = move |f: Ptr<i8>, allocates: bool, only_fixed: bool| {
            let function = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(f));
            let scope_info = <DirectHandle<ScopeInfo>>::with_object(
                function.shared().scope_info(),
                TestWithIsolate::i_isolate(self),
            );
            let flags = scope_info.flags();
            expect_eq!(
                allocates.p(),
                Ptr::to(&mut <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(
                    flags.to_value()
                )),
                bool,
                bool,
                c"allocates",
                c"ScopeInfo::Flags::AllocatesArgumentsBit::decode(flags)",
                c"../../test/unittests/objects/object-unittest.cc",
                229
            );
            expect_eq_2!(
                only_fixed.p(),
                Ptr::to(&mut scope_info.can_only_access_fixed_formal_parameters()),
                bool,
                bool,
                c"only_fixed",
                c"scope_info->CanOnlyAccessFixedFormalParameters()",
                c"../../test/unittests/objects/object-unittest.cc",
                230
            );
        };
        run(c"(function(){})".p(), false, false);
        run(c"(() => {})".p(), false, true);
        run(c"((...a) => {})".p(), false, false);
        run(c"'use strict'; (function(){})".p(), false, true);
        run(c"'use strict'; (function(...a) {})".p(), false, false);
        run(c"'use strict'; (function() { return arguments; })".p(), true, false);
        run(c"'use strict'; (function() { return eval(''); })".p(), true, false);
        run(c"'use strict'; (function() { () => { return arguments; }})".p(), true, false);
        run(c"'use strict'; (function() { () => { return eval(''); }})".p(), true, false);
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_can_only_access_fixed_formal_parameters_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"CanOnlyAccessFixedFormalParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 222), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextCanOnlyAccessFixedFormalParametersTest>(TestFactoryImpl::<TestWithNativeContextCanOnlyAccessFixedFormalParametersTest>::new_test_with_native_context_can_only_access_fixed_formal_parameters_test())).0).release().cast())
    };
}

impl TestWithNativeContextCanOnlyAccessFixedFormalParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextCanOnlyAccessFixedFormalParametersTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest),
    pub delete: unsafe fn(*mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest),
    pub setup: unsafe fn(
        *mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextCanOnlyAccessFixedFormalParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextCanOnlyAccessFixedFormalParametersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextUnusedParametersTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TestWithNativeContextUnusedParametersTest, base: TestWithNativeContext);

impl TestWithNativeContextUnusedParametersTest {
    pub unsafe fn test_body(&self) {
        let run = move |f: Ptr<i8>, used_bits: initializer_list<bool>| {
            let function = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(f));
            let scope_info = <DirectHandle<ScopeInfo>>::with_object(
                function.shared().scope_info(),
                TestWithIsolate::i_isolate(self),
            );
            check_eq_2!(
                scope_info.parameter_count(),
                used_bits.size(),
                c"scope_info->ParameterCount() == used_bits.size()"
            );
            let bits = scope_info.unused_parameter_bits();
            for i in 0..32u32 {
                let unused = ((bits >> i) & 1) != 0;
                if (i as usize) < used_bits.size() {
                    check_eq!(*used_bits.begin().offset(i as isize), !unused, c"used_bits.begin()[i] == !unused");
                } else {
                    check!(!unused, c"!unused");
                }
            }
        };
        run(c"'use strict'; (function(){})".p(), initializer_list::<bool>::new());
        run(c"'use strict'; (function(a) { a })".p(), initializer_list::of(&[true]));
        run(c"'use strict'; (function(a) { })".p(), initializer_list::of(&[false]));
        run(c"'use strict'; (function(a, b){})".p(), initializer_list::of(&[false, false]));
        run(c"'use strict'; (function(a, b){ a })".p(), initializer_list::of(&[true, false]));
        run(c"'use strict'; (function(a, b){ b })".p(), initializer_list::of(&[false, true]));
        run(c"'use strict'; (function(a, b){ a; b })".p(), initializer_list::of(&[true, true]));
        // initializers are non-simple
        run(c"'use strict'; (function(a, b = a) {})".p(), initializer_list::of(&[true, true]));
        run(c"'use strict'; (function(a = b, b) {})".p(), initializer_list::of(&[true, true]));
        run(c"(() => {})".p(), initializer_list::<bool>::new());
        run(c"((a) => { a })".p(), initializer_list::of(&[true]));
        run(c"((a) => { })".p(), initializer_list::of(&[false]));
        run(c"((a, b) => {})".p(), initializer_list::of(&[false, false]));
        run(c"((a, b) => { a })".p(), initializer_list::of(&[true, false]));
        run(c"((a, b) => { b })".p(), initializer_list::of(&[false, true]));
        run(c"((a, b) => { a; b })".p(), initializer_list::of(&[true, true]));
        // initializers, rest params are non-simple
        run(c"((a, b = a) => {})".p(), initializer_list::of(&[true, true]));
        run(c"((a = b, b) => {})".p(), initializer_list::of(&[true, true]));
        run(c"((...a) => { })".p(), initializer_list::<bool>::new());
        run(c"((...a) => { a })".p(), initializer_list::<bool>::new());
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_unused_parameters_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithNativeContext".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 243), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithNativeContextUnusedParametersTest>(TestFactoryImpl::<TestWithNativeContextUnusedParametersTest>::new_test_with_native_context_unused_parameters_test())).0).release().cast())
    };
}

impl TestWithNativeContextUnusedParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextUnusedParametersTestVtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextUnusedParametersTest),
    pub delete: unsafe fn(*mut TestWithNativeContextUnusedParametersTest),
    pub set_up: unsafe fn(*mut TestWithNativeContextUnusedParametersTest),
    pub tear_down: unsafe fn(*mut TestWithNativeContextUnusedParametersTest),
    pub test_body: unsafe fn(*mut TestWithNativeContextUnusedParametersTest),
    pub setup: unsafe fn(*mut TestWithNativeContextUnusedParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextUnusedParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextUnusedParametersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn check_object(isolate: Ptr<Isolate>, obj: DirectHandle<Object, Handle<Object>>, string: Ptr<i8>) {
    let print_string = <DirectHandle<String>>::from_handle(String::flatten_isolate_string_handle(
        isolate,
        indirect_handle_with_isolate(Object::no_side_effects_to_string(isolate, obj), isolate),
        AllocationType::Young,
    ));
    check!(
        print_string.is_one_byte_equal_to(string_view::from_value(string)),
        c"print_string->IsOneByteEqualTo(string)"
    );
}

pub unsafe fn check_smi(isolate: Ptr<Isolate>, value: i32, string: Ptr<i8>) {
    let handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(value).base),
        isolate,
    );
    check_object(isolate, handle, string);
}

pub unsafe fn check_string(isolate: Ptr<Isolate>, value: Ptr<i8>, string: Ptr<i8>) {
    let handle = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(value, AllocationType::Young),
    );
    check_object(isolate, DirectHandle::from_direct_handle(handle), string);
}

pub unsafe fn check_number(isolate: Ptr<Isolate>, value: f64, string: Ptr<i8>) {
    let number = DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(value));
    check!(is_number(number.deref_object()), c"IsNumber(*number)");
    check_object(isolate, number, string);
}

pub unsafe fn check_boolean(isolate: Ptr<Isolate>, value: bool, string: Ptr<i8>) {
    check_object(
        isolate,
        DirectHandle::<Object, Handle<Object>>::from_handle_boolean(isolate.factory().to_boolean(value)),
        string,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestNoSideEffectsToStringTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestNoSideEffectsToStringTest, base: TestWithContext);

impl ObjectTestNoSideEffectsToStringTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        check_string(TestWithIsolate::i_isolate(self), c"fisk hest".p(), c"fisk hest".p());
        check_number(TestWithIsolate::i_isolate(self), 42.3, c"42.3".p());
        check_smi(TestWithIsolate::i_isolate(self), 42, c"42".p());
        check_boolean(TestWithIsolate::i_isolate(self), true, c"true".p());
        check_boolean(TestWithIsolate::i_isolate(self), false, c"false".p());
        check_boolean(TestWithIsolate::i_isolate(self), false, c"false".p());
        let smi_42 = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_bigint(
                BigInt::from_number(TestWithIsolate::i_isolate(self), smi_42).to_handle_checked(),
            ),
            c"42".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_undefined(factory.undefined_value()),
            c"undefined".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_null(factory.null_value()),
            c"null".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_internalized_string(factory.error_to_string()),
            c"[object Error]".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_symbol(factory.unscopables_symbol()),
            c"Symbol(Symbol.unscopables)".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(factory.new_error_js_function_string(
                DirectHandle::from_handle(TestWithIsolate::i_isolate(self).error_function()),
                DirectHandle::from_handle_internalized_string(factory.empty_string()),
                DirectHandle::new(),
            )),
            c"Error".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(factory.new_error_js_function_string(
                DirectHandle::from_handle(TestWithIsolate::i_isolate(self).error_function()),
                DirectHandle::from_handle(
                    factory.new_string_from_ascii_checked(c"fisk hest".p(), AllocationType::Young),
                ),
                DirectHandle::new(),
            )),
            c"Error: fisk hest".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(factory.new_js_object(
                DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )),
            c"#<Object>".p(),
        );
        check_object(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_proxy(factory.new_js_proxy(
                DirectHandle::from_handle_js_object(factory.new_js_object(
                    DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )),
                DirectHandle::from_handle_js_object(factory.new_js_object(
                    DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )),
                false,
            )),
            c"#<Object>".p(),
        );
    }
}

pub static OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_no_side_effects_to_string_test_test_info() {
    *OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoSideEffectsToString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 315)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 315), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestNoSideEffectsToStringTest>(TestFactoryImpl::<ObjectTestNoSideEffectsToStringTest>::new_object_test_no_side_effects_to_string_test())).0).release().cast())
    };
}

impl ObjectTestNoSideEffectsToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestNoSideEffectsToStringTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestNoSideEffectsToStringTest),
    pub delete: unsafe fn(*mut ObjectTestNoSideEffectsToStringTest),
    pub set_up: unsafe fn(*mut ObjectTestNoSideEffectsToStringTest),
    pub tear_down: unsafe fn(*mut ObjectTestNoSideEffectsToStringTest),
    pub test_body: unsafe fn(*mut ObjectTestNoSideEffectsToStringTest),
    pub setup: unsafe fn(*mut ObjectTestNoSideEffectsToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestNoSideEffectsToStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestNoSideEffectsToStringTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestNoSideEffectsToMaybeStringWithProxyTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestNoSideEffectsToMaybeStringWithProxyTest, base: TestWithContext);

impl ObjectTestNoSideEffectsToMaybeStringWithProxyTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let target = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property(
            TestWithIsolate::i_isolate(self),
            target,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_handle_null(factory.null_value()),
            NONE,
        );
        let proxy = <DirectHandle<JSProxy>>::from_handle(factory.new_js_proxy(
            DirectHandle::from_direct_handle_js_object(target),
            DirectHandle::from_handle_js_object(factory.new_js_object(
                DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )),
            false,
        ));
        expect_true_2!(
            Object::no_side_effects_to_maybe_string(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_proxy(proxy)
            )
            .is_null(),
            c"../../test/unittests/objects/object-unittest.cc",
            c"Object::NoSideEffectsToMaybeString(i_isolate(), proxy).is_null()",
            365
        );
    }
}

pub static OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_no_side_effects_to_maybe_string_with_proxy_test_test_info() {
    *OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoSideEffectsToMaybeStringWithProxy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 353)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 353), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 353), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestNoSideEffectsToMaybeStringWithProxyTest>(TestFactoryImpl::<ObjectTestNoSideEffectsToMaybeStringWithProxyTest>::new_object_test_no_side_effects_to_maybe_string_with_proxy_test())).0).release().cast())
    };
}

impl ObjectTestNoSideEffectsToMaybeStringWithProxyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestNoSideEffectsToMaybeStringWithProxyTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestNoSideEffectsToMaybeStringWithProxyTest),
    pub delete: unsafe fn(*mut ObjectTestNoSideEffectsToMaybeStringWithProxyTest),
    pub set_up: unsafe fn(*mut ObjectTestNoSideEffectsToMaybeStringWithProxyTest),
    pub tear_down: unsafe fn(*mut ObjectTestNoSideEffectsToMaybeStringWithProxyTest),
    pub test_body: unsafe fn(*mut ObjectTestNoSideEffectsToMaybeStringWithProxyTest),
    pub setup: unsafe fn(*mut ObjectTestNoSideEffectsToMaybeStringWithProxyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestNoSideEffectsToMaybeStringWithProxyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestNoSideEffectsToMaybeStringWithProxyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestEnumCacheTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestEnumCacheTest, base: TestWithContext);

impl ObjectTestEnumCacheTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        // Create a nice transition tree:
        // (a) --> (b) --> (c)   shared DescriptorArray 1
        //          |
        //          +---> (cc)   shared DescriptorArray 2
        TestWithIsolate::run_js(self, c"function O(a) { this.a = 1 };a = new O();b = new O();b.b = 2;c = new O();c.b = 2;c.c = 3;cc = new O();cc.b = 2;cc.cc = 4;".p());
        let a = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
            )
            .to_local_checked()
            .deref()
            .cast(),
        ));
        let b = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"b".p()))),
            )
            .to_local_checked()
            .deref()
            .cast(),
        ));
        let c = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"c".p()))),
            )
            .to_local_checked()
            .deref()
            .cast(),
        ));
        let cc = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"cc".p()))),
            )
            .to_local_checked()
            .deref()
            .cast(),
        ));
        // Check the transition tree.
        let _cmp = cmp_eq_impl_tagged_tagged(a.map().instance_descriptors(), b.map().instance_descriptors());
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors() == b->map()->instance_descriptors()");
        let _cmp = cmp_eq_impl_tagged_tagged(b.map().instance_descriptors(), c.map().instance_descriptors());
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors() == c->map()->instance_descriptors()");
        check_ne_2!(
            c.map().instance_descriptors(),
            cc.map().instance_descriptors(),
            c"c->map()->instance_descriptors() != cc->map()->instance_descriptors()"
        );
        check_ne_2!(
            b.map().instance_descriptors(),
            cc.map().instance_descriptors(),
            c"b->map()->instance_descriptors() != cc->map()->instance_descriptors()"
        );
        // Check that the enum_length is unset.
        let _cmp = a.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"a->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = b.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = c.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cc.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"cc->map()->EnumLength() == kInvalidEnumCacheSentinel");
        // Check that the EnumCache is empty.
        let _cmp =
            cmp_eq_impl_tagged_tagged(a.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp =
            cmp_eq_impl_tagged_tagged(b.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp =
            cmp_eq_impl_tagged_tagged(c.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp =
            cmp_eq_impl_tagged_tagged(cc.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        // The EnumCache is shared on the DescriptorArray, creating it on {cc} has no
        // effect on the other maps.
        TestWithIsolate::run_js(self, c"var s = 0; for (let key in cc) { s += cc[key] };".p());
        let _cmp = a.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"a->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = b.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = c.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        check_eq!(cc.map().enum_length(), 3, c"cc->map()->EnumLength() == 3");
        let _cmp =
            cmp_eq_impl_tagged_tagged(a.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp =
            cmp_eq_impl_tagged_tagged(b.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp =
            cmp_eq_impl_tagged_tagged(c.map().instance_descriptors().enum_cache(), factory.empty_enum_cache().deref());
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let enum_cache = cc.map().instance_descriptors().enum_cache();
        check_ne_2!(enum_cache, factory.empty_enum_cache().deref(), c"enum_cache != *factory->empty_enum_cache()");
        check_eq!(
            *Ptr::to(&mut enum_cache.keys().length()).value_move(),
            3,
            c"enum_cache->keys()->length().value() == 3u"
        );
        check_eq!(
            *Ptr::to(&mut enum_cache.indices().length()).value_move(),
            3,
            c"enum_cache->indices()->length().value() == 3u"
        );
        // Initializing the EnumCache for the topmost map {a} will not create the
        // cache for the other maps.
        TestWithIsolate::run_js(self, c"var s = 0; for (let key in a) { s += a[key] };".p());
        check_eq!(a.map().enum_length(), 1, c"a->map()->EnumLength() == 1");
        let _cmp = b.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = c.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        check_eq!(cc.map().enum_length(), 3, c"cc->map()->EnumLength() == 3");
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let enum_cache = a.map().instance_descriptors().enum_cache();
        check_ne_2!(enum_cache, factory.empty_enum_cache().deref(), c"enum_cache != *factory->empty_enum_cache()");
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            factory.empty_enum_cache().deref(),
            c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()"
        );
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            enum_cache,
            c"cc->map()->instance_descriptors()->enum_cache() != enum_cache"
        );
        let _cmp = cmp_eq_impl_tagged_tagged(a.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged(b.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged(c.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
        check_eq!(
            *Ptr::to(&mut enum_cache.keys().length()).value_move(),
            1,
            c"enum_cache->keys()->length().value() == 1u"
        );
        check_eq!(
            *Ptr::to(&mut enum_cache.indices().length()).value_move(),
            1,
            c"enum_cache->indices()->length().value() == 1u"
        );
        // Creating the EnumCache for {c} will create a new EnumCache on the shared
        // DescriptorArray.
        let mut previous_enum_cache = <DirectHandle<EnumCache>>::with_object(
            a.map().instance_descriptors().enum_cache(),
            TestWithIsolate::i_isolate(self),
        );
        let mut previous_keys =
            <DirectHandle<FixedArray>>::with_object(previous_enum_cache.keys(), TestWithIsolate::i_isolate(self));
        let mut previous_indices =
            <DirectHandle<FixedArray>>::with_object(previous_enum_cache.indices(), TestWithIsolate::i_isolate(self));
        TestWithIsolate::run_js(self, c"var s = 0; for (let key in c) { s += c[key] };".p());
        check_eq!(a.map().enum_length(), 1, c"a->map()->EnumLength() == 1");
        let _cmp = b.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL;
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        check_eq!(c.map().enum_length(), 3, c"c->map()->EnumLength() == 3");
        check_eq!(cc.map().enum_length(), 3, c"cc->map()->EnumLength() == 3");
        let enum_cache = c.map().instance_descriptors().enum_cache();
        check_ne_2!(enum_cache, factory.empty_enum_cache().deref(), c"enum_cache != *factory->empty_enum_cache()");
        // The keys and indices caches are updated.
        let _cmp = cmp_eq_impl_tagged_tagged(enum_cache, previous_enum_cache.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache == *previous_enum_cache");
        let _cmp = cmp_ne_impl(enum_cache.keys(), previous_keys.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache->keys() != *previous_keys");
        let _cmp = cmp_ne_impl(enum_cache.indices(), previous_indices.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache->indices() != *previous_indices");
        check_eq!(*Ptr::to(&mut previous_keys.length()).value_move(), 1, c"previous_keys->length().value() == 1u");
        check_eq!(
            *Ptr::to(&mut previous_indices.length()).value_move(),
            1,
            c"previous_indices->length().value() == 1u"
        );
        check_eq!(
            *Ptr::to(&mut enum_cache.keys().length()).value_move(),
            3,
            c"enum_cache->keys()->length().value() == 3u"
        );
        check_eq!(
            *Ptr::to(&mut enum_cache.indices().length()).value_move(),
            3,
            c"enum_cache->indices()->length().value() == 3u"
        );
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            factory.empty_enum_cache().deref(),
            c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()"
        );
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            enum_cache,
            c"cc->map()->instance_descriptors()->enum_cache() != enum_cache"
        );
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            previous_enum_cache.deref(),
            c"cc->map()->instance_descriptors()->enum_cache() != *previous_enum_cache"
        );
        let _cmp = cmp_eq_impl_tagged_tagged(a.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged(b.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged(c.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
        // {b} can reuse the existing EnumCache, hence we only need to set the correct
        // enum_length on the map without modifying the cache itself.
        previous_enum_cache = direct_handle_tagged::<EnumCache, _, Handle_2<EnumCache>>(
            a.map().instance_descriptors().enum_cache(),
            TestWithIsolate::i_isolate(self),
        );
        previous_keys = direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(
            previous_enum_cache.keys(),
            TestWithIsolate::i_isolate(self),
        );
        previous_indices = direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(
            previous_enum_cache.indices(),
            TestWithIsolate::i_isolate(self),
        );
        TestWithIsolate::run_js(self, c"var s = 0; for (let key in b) { s += b[key] };".p());
        check_eq!(a.map().enum_length(), 1, c"a->map()->EnumLength() == 1");
        check_eq!(b.map().enum_length(), 2, c"b->map()->EnumLength() == 2");
        check_eq!(c.map().enum_length(), 3, c"c->map()->EnumLength() == 3");
        check_eq!(cc.map().enum_length(), 3, c"cc->map()->EnumLength() == 3");
        let enum_cache = c.map().instance_descriptors().enum_cache();
        check_ne_2!(enum_cache, factory.empty_enum_cache().deref(), c"enum_cache != *factory->empty_enum_cache()");
        // The keys and indices caches are not updated.
        let _cmp = cmp_eq_impl_tagged_tagged(enum_cache, previous_enum_cache.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache == *previous_enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2(enum_cache.keys(), previous_keys.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache->keys() == *previous_keys");
        let _cmp = cmp_eq_impl_tagged_tagged_2(enum_cache.indices(), previous_indices.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache->indices() == *previous_indices");
        check_eq!(
            *Ptr::to(&mut enum_cache.keys().length()).value_move(),
            3,
            c"enum_cache->keys()->length().value() == 3u"
        );
        check_eq!(
            *Ptr::to(&mut enum_cache.indices().length()).value_move(),
            3,
            c"enum_cache->indices()->length().value() == 3u"
        );
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            factory.empty_enum_cache().deref(),
            c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()"
        );
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            enum_cache,
            c"cc->map()->instance_descriptors()->enum_cache() != enum_cache"
        );
        check_ne_2!(
            cc.map().instance_descriptors().enum_cache(),
            previous_enum_cache.deref(),
            c"cc->map()->instance_descriptors()->enum_cache() != *previous_enum_cache"
        );
        let _cmp = cmp_eq_impl_tagged_tagged(a.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged(b.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged(c.map().instance_descriptors().enum_cache(), enum_cache);
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
    }
}

pub static OBJECT_TEST_ENUM_CACHE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_enum_cache_test_test_info() {
    *OBJECT_TEST_ENUM_CACHE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EnumCache".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    368,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                368,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                368,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestEnumCacheTest>(TestFactoryImpl::<
                    ObjectTestEnumCacheTest,
                >::new_object_test_enum_cache_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestEnumCacheTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_ENUM_CACHE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestEnumCacheTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestEnumCacheTest),
    pub delete: unsafe fn(*mut ObjectTestEnumCacheTest),
    pub set_up: unsafe fn(*mut ObjectTestEnumCacheTest),
    pub tear_down: unsafe fn(*mut ObjectTestEnumCacheTest),
    pub test_body: unsafe fn(*mut ObjectTestEnumCacheTest),
    pub setup: unsafe fn(*mut ObjectTestEnumCacheTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_ENUM_CACHE_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestEnumCacheTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestEnumCacheTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestObjectMethodsThatTruncateMinusZeroTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestObjectMethodsThatTruncateMinusZeroTest, base: TestWithContext);

impl ObjectTestObjectMethodsThatTruncateMinusZeroTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let minus_zero = Handle::<Object>::from_handle_number(factory.new_number_young(-1.0 * 0.0));
        check!(is_minus_zero(minus_zero.deref_object()), c"IsMinusZero(*minus_zero)");
        let mut result = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            Object::to_integer_handle(TestWithIsolate::i_isolate(self), minus_zero).to_handle_checked_2(),
        );
        check!(is_zero(result.deref_object()), c"IsZero(*result)");
        result = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::to_length(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(minus_zero))
                .to_handle_checked_2(),
        );
        check!(is_zero(result.deref_object()), c"IsZero(*result)");
        // Choose an error message template, doesn't matter which.
        result = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::to_index_handle(
                TestWithIsolate::i_isolate(self),
                minus_zero,
                MessageTemplate::InvalidAtomicAccessIndex,
            )
            .to_handle_checked_2(),
        );
        check!(is_zero(result.deref_object()), c"IsZero(*result)");
    }
}

pub static OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_object_methods_that_truncate_minus_zero_test_test_info() {
    *OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectMethodsThatTruncateMinusZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 546)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 546), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 546), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestObjectMethodsThatTruncateMinusZeroTest>(TestFactoryImpl::<ObjectTestObjectMethodsThatTruncateMinusZeroTest>::new_object_test_object_methods_that_truncate_minus_zero_test())).0).release().cast())
    };
}

impl ObjectTestObjectMethodsThatTruncateMinusZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestObjectMethodsThatTruncateMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestObjectMethodsThatTruncateMinusZeroTest),
    pub delete: unsafe fn(*mut ObjectTestObjectMethodsThatTruncateMinusZeroTest),
    pub set_up: unsafe fn(*mut ObjectTestObjectMethodsThatTruncateMinusZeroTest),
    pub tear_down: unsafe fn(*mut ObjectTestObjectMethodsThatTruncateMinusZeroTest),
    pub test_body: unsafe fn(*mut ObjectTestObjectMethodsThatTruncateMinusZeroTest),
    pub setup: unsafe fn(*mut ObjectTestObjectMethodsThatTruncateMinusZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestObjectMethodsThatTruncateMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestObjectMethodsThatTruncateMinusZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestToUint32Test {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestToUint32Test, base: TestWithContext);

impl ObjectTestToUint32Test {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let pos_smi = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let pos_res = Object::to_uint32_isolate(TestWithIsolate::i_isolate(self), pos_smi).to_handle_checked_2();
        expect_true!(
            is_smi_object(pos_res.deref().base),
            c"../../test/unittests/objects/object-unittest.cc",
            c"IsSmi(*pos_res)",
            572
        );
        expect_eq!(
            Ptr::to(&mut 42.0),
            Ptr::to(&mut Object::number_value(pos_res.deref())),
            f64,
            f64,
            c"42.0",
            c"Object::NumberValue(*pos_res)",
            c"../../test/unittests/objects/object-unittest.cc",
            573
        );
        let neg_smi = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(-37).base),
            TestWithIsolate::i_isolate(self),
        );
        let neg_res = Object::to_uint32_isolate(TestWithIsolate::i_isolate(self), neg_smi).to_handle_checked_2();
        expect_eq!(
            Ptr::to(&mut 4294967259.0),
            Ptr::to(&mut Object::number_value(neg_res.deref())),
            f64,
            f64,
            c"4294967259.0",
            c"Object::NumberValue(*neg_res)",
            c"../../test/unittests/objects/object-unittest.cc",
            578
        );
        let neg_str = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"-37".p(), AllocationType::Young),
        );
        let str_res = Object::to_uint32_isolate(TestWithIsolate::i_isolate(self), neg_str).to_handle_checked_2();
        expect_eq_2!(
            Ptr::to(&mut 4294967259.0),
            Ptr::to(&mut Object::number_value(str_res.deref())),
            f64,
            f64,
            c"4294967259.0",
            c"Object::NumberValue(*str_res)",
            c"../../test/unittests/objects/object-unittest.cc",
            583
        );
    }
}

pub static OBJECT_TEST_TO_UINT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_to_uint32_test_test_info() {
    *OBJECT_TEST_TO_UINT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ToUint32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    566,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                566,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                566,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestToUint32Test>(TestFactoryImpl::<
                    ObjectTestToUint32Test,
                >::new_object_test_to_uint32_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestToUint32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_TO_UINT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestToUint32TestVtable {
    pub destroy: unsafe fn(*mut ObjectTestToUint32Test),
    pub delete: unsafe fn(*mut ObjectTestToUint32Test),
    pub set_up: unsafe fn(*mut ObjectTestToUint32Test),
    pub tear_down: unsafe fn(*mut ObjectTestToUint32Test),
    pub test_body: unsafe fn(*mut ObjectTestToUint32Test),
    pub setup: unsafe fn(*mut ObjectTestToUint32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_TO_UINT32_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestToUint32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestToUint32TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn function_kind_is_arrow_function(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::ArrowFunction | FunctionKind::AsyncArrowFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsArrowFunctionTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsArrowFunctionTest, base: TestWithContext);

impl ObjectTestIsArrowFunctionTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_arrow_function(kind) == is_arrow_function(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsArrowFunction(kind) == IsArrowFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ARROW_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_arrow_function_test_test_info() {
    *OBJECT_TEST_IS_ARROW_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsArrowFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    604,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                604,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                604,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsArrowFunctionTest>(
                    TestFactoryImpl::<ObjectTestIsArrowFunctionTest>::new_object_test_is_arrow_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsArrowFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_ARROW_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsArrowFunctionTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsArrowFunctionTest),
    pub delete: unsafe fn(*mut ObjectTestIsArrowFunctionTest),
    pub set_up: unsafe fn(*mut ObjectTestIsArrowFunctionTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsArrowFunctionTest),
    pub test_body: unsafe fn(*mut ObjectTestIsArrowFunctionTest),
    pub setup: unsafe fn(*mut ObjectTestIsArrowFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_ARROW_FUNCTION_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestIsArrowFunctionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestIsArrowFunctionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn function_kind_is_async_generator_function(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::AsyncConciseGeneratorMethod
        | FunctionKind::StaticAsyncConciseGeneratorMethod
        | FunctionKind::AsyncGeneratorFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsAsyncGeneratorFunctionTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsAsyncGeneratorFunctionTest, base: TestWithContext);

impl ObjectTestIsAsyncGeneratorFunctionTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_async_generator_function(kind) == is_async_generator_function(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsAsyncGeneratorFunction(kind) == IsAsyncGeneratorFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_async_generator_function_test_test_info() {
    *OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsAsyncGeneratorFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 616)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 616), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 616), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsAsyncGeneratorFunctionTest>(TestFactoryImpl::<ObjectTestIsAsyncGeneratorFunctionTest>::new_object_test_is_async_generator_function_test())).0).release().cast())
    };
}

impl ObjectTestIsAsyncGeneratorFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsAsyncGeneratorFunctionTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsAsyncGeneratorFunctionTest),
    pub delete: unsafe fn(*mut ObjectTestIsAsyncGeneratorFunctionTest),
    pub set_up: unsafe fn(*mut ObjectTestIsAsyncGeneratorFunctionTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsAsyncGeneratorFunctionTest),
    pub test_body: unsafe fn(*mut ObjectTestIsAsyncGeneratorFunctionTest),
    pub setup: unsafe fn(*mut ObjectTestIsAsyncGeneratorFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsAsyncGeneratorFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsAsyncGeneratorFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_generator_function(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::ConciseGeneratorMethod
        | FunctionKind::StaticConciseGeneratorMethod
        | FunctionKind::AsyncConciseGeneratorMethod
        | FunctionKind::StaticAsyncConciseGeneratorMethod
        | FunctionKind::GeneratorFunction
        | FunctionKind::AsyncGeneratorFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsGeneratorFunctionTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsGeneratorFunctionTest, base: TestWithContext);

impl ObjectTestIsGeneratorFunctionTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_generator_function(kind) == is_generator_function(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsGeneratorFunction(kind) == IsGeneratorFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_generator_function_test_test_info() {
    *OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsGeneratorFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    631,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                631,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                631,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsGeneratorFunctionTest>(
                    TestFactoryImpl::<ObjectTestIsGeneratorFunctionTest>::new_object_test_is_generator_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsGeneratorFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsGeneratorFunctionTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsGeneratorFunctionTest),
    pub delete: unsafe fn(*mut ObjectTestIsGeneratorFunctionTest),
    pub set_up: unsafe fn(*mut ObjectTestIsGeneratorFunctionTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsGeneratorFunctionTest),
    pub test_body: unsafe fn(*mut ObjectTestIsGeneratorFunctionTest),
    pub setup: unsafe fn(*mut ObjectTestIsGeneratorFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsGeneratorFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsGeneratorFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_async_function(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::AsyncFunction
        | FunctionKind::AsyncArrowFunction
        | FunctionKind::AsyncConciseMethod
        | FunctionKind::StaticAsyncConciseMethod
        | FunctionKind::AsyncConciseGeneratorMethod
        | FunctionKind::StaticAsyncConciseGeneratorMethod
        | FunctionKind::AsyncGeneratorFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsAsyncFunctionTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsAsyncFunctionTest, base: TestWithContext);

impl ObjectTestIsAsyncFunctionTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_async_function(kind) == is_async_function(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsAsyncFunction(kind) == IsAsyncFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_async_function_test_test_info() {
    *OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsAsyncFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    647,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                647,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                647,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsAsyncFunctionTest>(
                    TestFactoryImpl::<ObjectTestIsAsyncFunctionTest>::new_object_test_is_async_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsAsyncFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsAsyncFunctionTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsAsyncFunctionTest),
    pub delete: unsafe fn(*mut ObjectTestIsAsyncFunctionTest),
    pub set_up: unsafe fn(*mut ObjectTestIsAsyncFunctionTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsAsyncFunctionTest),
    pub test_body: unsafe fn(*mut ObjectTestIsAsyncFunctionTest),
    pub setup: unsafe fn(*mut ObjectTestIsAsyncFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestIsAsyncFunctionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestIsAsyncFunctionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn function_kind_is_concise_method(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::ConciseMethod
        | FunctionKind::StaticConciseMethod
        | FunctionKind::ConciseGeneratorMethod
        | FunctionKind::StaticConciseGeneratorMethod
        | FunctionKind::AsyncConciseMethod
        | FunctionKind::StaticAsyncConciseMethod
        | FunctionKind::AsyncConciseGeneratorMethod
        | FunctionKind::StaticAsyncConciseGeneratorMethod
        | FunctionKind::ClassMembersInitializerFunction
        | FunctionKind::ClassMembersInitializerFunctionPrecededByStatic
        | FunctionKind::ClassStaticInitializerFunction
        | FunctionKind::ClassStaticInitializerFunctionPrecededByMember => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsConciseMethodTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsConciseMethodTest, base: TestWithContext);

impl ObjectTestIsConciseMethodTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_concise_method(kind) == is_concise_method(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsConciseMethod(kind) == IsConciseMethod(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_CONCISE_METHOD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_concise_method_test_test_info() {
    *OBJECT_TEST_IS_CONCISE_METHOD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsConciseMethod".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    668,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                668,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                668,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsConciseMethodTest>(
                    TestFactoryImpl::<ObjectTestIsConciseMethodTest>::new_object_test_is_concise_method_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsConciseMethodTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_CONCISE_METHOD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsConciseMethodTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsConciseMethodTest),
    pub delete: unsafe fn(*mut ObjectTestIsConciseMethodTest),
    pub set_up: unsafe fn(*mut ObjectTestIsConciseMethodTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsConciseMethodTest),
    pub test_body: unsafe fn(*mut ObjectTestIsConciseMethodTest),
    pub setup: unsafe fn(*mut ObjectTestIsConciseMethodTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_CONCISE_METHOD_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestIsConciseMethodTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestIsConciseMethodTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn function_kind_is_accessor_function(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::GetterFunction
        | FunctionKind::StaticGetterFunction
        | FunctionKind::SetterFunction
        | FunctionKind::StaticSetterFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsAccessorFunctionTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsAccessorFunctionTest, base: TestWithContext);

impl ObjectTestIsAccessorFunctionTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_accessor_function(kind) == is_accessor_function(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsAccessorFunction(kind) == IsAccessorFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_accessor_function_test_test_info() {
    *OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsAccessorFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    681,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                681,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                681,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsAccessorFunctionTest>(
                    TestFactoryImpl::<ObjectTestIsAccessorFunctionTest>::new_object_test_is_accessor_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsAccessorFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsAccessorFunctionTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsAccessorFunctionTest),
    pub delete: unsafe fn(*mut ObjectTestIsAccessorFunctionTest),
    pub set_up: unsafe fn(*mut ObjectTestIsAccessorFunctionTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsAccessorFunctionTest),
    pub test_body: unsafe fn(*mut ObjectTestIsAccessorFunctionTest),
    pub setup: unsafe fn(*mut ObjectTestIsAccessorFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsAccessorFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsAccessorFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_default_constructor(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::DefaultBaseConstructor | FunctionKind::DefaultDerivedConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsDefaultConstructorTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsDefaultConstructorTest, base: TestWithContext);

impl ObjectTestIsDefaultConstructorTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_default_constructor(kind) == is_default_constructor(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsDefaultConstructor(kind) == IsDefaultConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_default_constructor_test_test_info() {
    *OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsDefaultConstructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    692,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                692,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                692,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsDefaultConstructorTest>(
                    TestFactoryImpl::<ObjectTestIsDefaultConstructorTest>::new_object_test_is_default_constructor_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsDefaultConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsDefaultConstructorTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsDefaultConstructorTest),
    pub delete: unsafe fn(*mut ObjectTestIsDefaultConstructorTest),
    pub set_up: unsafe fn(*mut ObjectTestIsDefaultConstructorTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsDefaultConstructorTest),
    pub test_body: unsafe fn(*mut ObjectTestIsDefaultConstructorTest),
    pub setup: unsafe fn(*mut ObjectTestIsDefaultConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsDefaultConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsDefaultConstructorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_base_constructor(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::BaseConstructor | FunctionKind::DefaultBaseConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsBaseConstructorTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsBaseConstructorTest, base: TestWithContext);

impl ObjectTestIsBaseConstructorTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_base_constructor(kind) == is_base_constructor(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsBaseConstructor(kind) == IsBaseConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_base_constructor_test_test_info() {
    *OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsBaseConstructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    703,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                703,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                703,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsBaseConstructorTest>(
                    TestFactoryImpl::<ObjectTestIsBaseConstructorTest>::new_object_test_is_base_constructor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsBaseConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsBaseConstructorTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsBaseConstructorTest),
    pub delete: unsafe fn(*mut ObjectTestIsBaseConstructorTest),
    pub set_up: unsafe fn(*mut ObjectTestIsBaseConstructorTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsBaseConstructorTest),
    pub test_body: unsafe fn(*mut ObjectTestIsBaseConstructorTest),
    pub setup: unsafe fn(*mut ObjectTestIsBaseConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_VTABLE: rt::Const<
    (rt::VTable<ObjectTestIsBaseConstructorTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsBaseConstructorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_derived_constructor(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::DefaultDerivedConstructor | FunctionKind::DerivedConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsDerivedConstructorTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsDerivedConstructorTest, base: TestWithContext);

impl ObjectTestIsDerivedConstructorTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_derived_constructor(kind) == is_derived_constructor(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsDerivedConstructor(kind) == IsDerivedConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_derived_constructor_test_test_info() {
    *OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsDerivedConstructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    714,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                714,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                714,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsDerivedConstructorTest>(
                    TestFactoryImpl::<ObjectTestIsDerivedConstructorTest>::new_object_test_is_derived_constructor_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsDerivedConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsDerivedConstructorTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsDerivedConstructorTest),
    pub delete: unsafe fn(*mut ObjectTestIsDerivedConstructorTest),
    pub set_up: unsafe fn(*mut ObjectTestIsDerivedConstructorTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsDerivedConstructorTest),
    pub test_body: unsafe fn(*mut ObjectTestIsDerivedConstructorTest),
    pub setup: unsafe fn(*mut ObjectTestIsDerivedConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsDerivedConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsDerivedConstructorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_class_constructor(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::BaseConstructor
        | FunctionKind::DefaultBaseConstructor
        | FunctionKind::DefaultDerivedConstructor
        | FunctionKind::DerivedConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsClassConstructorTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsClassConstructorTest, base: TestWithContext);

impl ObjectTestIsClassConstructorTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_class_constructor(kind) == is_class_constructor(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsClassConstructor(kind) == IsClassConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_class_constructor_test_test_info() {
    *OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsClassConstructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    727,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                727,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                727,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsClassConstructorTest>(
                    TestFactoryImpl::<ObjectTestIsClassConstructorTest>::new_object_test_is_class_constructor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsClassConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsClassConstructorTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsClassConstructorTest),
    pub delete: unsafe fn(*mut ObjectTestIsClassConstructorTest),
    pub set_up: unsafe fn(*mut ObjectTestIsClassConstructorTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsClassConstructorTest),
    pub test_body: unsafe fn(*mut ObjectTestIsClassConstructorTest),
    pub setup: unsafe fn(*mut ObjectTestIsClassConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsClassConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsClassConstructorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn function_kind_is_constructable(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::GetterFunction
        | FunctionKind::StaticGetterFunction
        | FunctionKind::SetterFunction
        | FunctionKind::StaticSetterFunction
        | FunctionKind::ArrowFunction
        | FunctionKind::AsyncArrowFunction
        | FunctionKind::AsyncFunction
        | FunctionKind::AsyncConciseMethod
        | FunctionKind::StaticAsyncConciseMethod
        | FunctionKind::AsyncConciseGeneratorMethod
        | FunctionKind::StaticAsyncConciseGeneratorMethod
        | FunctionKind::AsyncGeneratorFunction
        | FunctionKind::GeneratorFunction
        | FunctionKind::ConciseGeneratorMethod
        | FunctionKind::StaticConciseGeneratorMethod
        | FunctionKind::ConciseMethod
        | FunctionKind::StaticConciseMethod
        | FunctionKind::ClassMembersInitializerFunction
        | FunctionKind::ClassMembersInitializerFunctionPrecededByStatic
        | FunctionKind::ClassStaticInitializerFunction
        | FunctionKind::ClassStaticInitializerFunctionPrecededByMember => false,
        _ => true,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsConstructableTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsConstructableTest, base: TestWithContext);

impl ObjectTestIsConstructableTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_constructable(kind) == is_constructable(kind);
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsConstructable(kind) == IsConstructable(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_CONSTRUCTABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_constructable_test_test_info() {
    *OBJECT_TEST_IS_CONSTRUCTABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsConstructable".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    757,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                757,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                757,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsConstructableTest>(
                    TestFactoryImpl::<ObjectTestIsConstructableTest>::new_object_test_is_constructable_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestIsConstructableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_IS_CONSTRUCTABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsConstructableTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsConstructableTest),
    pub delete: unsafe fn(*mut ObjectTestIsConstructableTest),
    pub set_up: unsafe fn(*mut ObjectTestIsConstructableTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsConstructableTest),
    pub test_body: unsafe fn(*mut ObjectTestIsConstructableTest),
    pub setup: unsafe fn(*mut ObjectTestIsConstructableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_CONSTRUCTABLE_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestIsConstructableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestIsConstructableTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn function_kind_is_function_without_prototype(kind: FunctionKind) -> bool {
    is_arrow_function(kind) || is_concise_method(kind) || is_accessor_function(kind)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsFunctionWithoutPrototypeTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestIsFunctionWithoutPrototypeTest, base: TestWithContext);

impl ObjectTestIsFunctionWithoutPrototypeTest {
    pub unsafe fn test_body(&self) {
        for i in 0..FunctionKind::LAST_FUNCTION_KIND as u32 {
            let kind = FunctionKind::from_raw(i as u8);
            let _cmp = function_kind_is_function_without_prototype(kind) == is_function_without_prototype(kind);
            rt::check!(
                _cmp,
                v8_fatal,
                c"FunctionKindIsFunctionWithoutPrototype(kind) == IsFunctionWithoutPrototype(kind)"
            );
        }
    }
}

pub static OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_function_without_prototype_test_test_info() {
    *OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsFunctionWithoutPrototype".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 763)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 763), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 763), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestIsFunctionWithoutPrototypeTest>(TestFactoryImpl::<ObjectTestIsFunctionWithoutPrototypeTest>::new_object_test_is_function_without_prototype_test())).0).release().cast())
    };
}

impl ObjectTestIsFunctionWithoutPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsFunctionWithoutPrototypeTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestIsFunctionWithoutPrototypeTest),
    pub delete: unsafe fn(*mut ObjectTestIsFunctionWithoutPrototypeTest),
    pub set_up: unsafe fn(*mut ObjectTestIsFunctionWithoutPrototypeTest),
    pub tear_down: unsafe fn(*mut ObjectTestIsFunctionWithoutPrototypeTest),
    pub test_body: unsafe fn(*mut ObjectTestIsFunctionWithoutPrototypeTest),
    pub setup: unsafe fn(*mut ObjectTestIsFunctionWithoutPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestIsFunctionWithoutPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestIsFunctionWithoutPrototypeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestConstructorInstanceTypesTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestConstructorInstanceTypesTest, base: TestWithContext);

impl ObjectTestConstructorInstanceTypesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        let context = <DirectHandle<NativeContext>>::from_handle(TestWithIsolate::i_isolate(self).native_context());
        for i in 0..ContextField::NATIVE_CONTEXT_SLOTS as i32 {
            let value = context.get_no_cell(i);
            if !is_js_function(value) {
                continue;
            }
            let instance_type = cast::<JSFunction, Object, _, Tagged<JSFunction>>(value).map().instance_type();
            match ContextField::try_from_raw(i as u32) {
                Some(ContextField::ARRAY_FUNCTION_INDEX) => {
                    check_eq!(
                        _cmp,
                        instance_type,
                        instance_types::JS_ARRAY_CONSTRUCTOR_TYPE,
                        c"instance_type == JS_ARRAY_CONSTRUCTOR_TYPE"
                    );
                }
                Some(ContextField::REGEXP_FUNCTION_INDEX) => {
                    check_eq!(
                        _cmp,
                        instance_type,
                        instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE,
                        c"instance_type == JS_REG_EXP_CONSTRUCTOR_TYPE"
                    );
                }
                Some(ContextField::PROMISE_FUNCTION_INDEX) => {
                    check_eq!(
                        _cmp,
                        instance_type,
                        instance_types::JS_PROMISE_CONSTRUCTOR_TYPE,
                        c"instance_type == JS_PROMISE_CONSTRUCTOR_TYPE"
                    );
                }
                Some(ContextField::UINT8_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::INT8_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::UINT16_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::INT16_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::UINT32_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::INT32_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::BIGUINT64_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::BIGINT64_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::FLOAT32_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::FLOAT64_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Some(ContextField::FLOAT16_ARRAY_FUN_INDEX) => {
                    let _cmp = instance_type == instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE;
                    rt::check!(_cmp, v8_fatal, c"instance_type == FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                _ => {
                    // All the other functions must have the default instance type.
                    check!(
                        instance_type::is_js_function(instance_type),
                        c"InstanceTypeChecker::IsJSFunction(instance_type)"
                    );
                }
            }
        }
    }
}

pub static OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_constructor_instance_types_test_test_info() {
    *OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructorInstanceTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 767)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 767), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 767), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestConstructorInstanceTypesTest>(TestFactoryImpl::<ObjectTestConstructorInstanceTypesTest>::new_object_test_constructor_instance_types_test())).0).release().cast())
    };
}

impl ObjectTestConstructorInstanceTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestConstructorInstanceTypesTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestConstructorInstanceTypesTest),
    pub delete: unsafe fn(*mut ObjectTestConstructorInstanceTypesTest),
    pub set_up: unsafe fn(*mut ObjectTestConstructorInstanceTypesTest),
    pub tear_down: unsafe fn(*mut ObjectTestConstructorInstanceTypesTest),
    pub test_body: unsafe fn(*mut ObjectTestConstructorInstanceTypesTest),
    pub setup: unsafe fn(*mut ObjectTestConstructorInstanceTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestConstructorInstanceTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestConstructorInstanceTypesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestAddDataPropertyNameCollisionTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestAddDataPropertyNameCollisionTest, base: TestWithContext);

impl ObjectTestAddDataPropertyNameCollisionTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let key = <DirectHandle<String>>::from_handle(
            factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"key_string\0")), AllocationType::Young),
        );
        let value1 = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(0).base),
            TestWithIsolate::i_isolate(self),
        );
        let value2 = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"corrupt".p(), AllocationType::Young),
        );
        rt::local!(
            outer_it = LookupIterator::construct_with_lookup_start_object(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(object),
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        {
            rt::local!(
                inner_it = LookupIterator::construct_with_lookup_start_object(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_direct_handle_js_object(object),
                    DirectHandle::from_direct_handle(key),
                    DirectHandle::from_direct_handle_js_object(object),
                    LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                )
            );
            check!(Object::add_data_property(inner_it, value1, NONE, just(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), c"Object::AddDataProperty(&inner_it, value1, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
        expect_death_if_supported!(Object::add_data_property(outer_it, value2, NONE, just(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), Ptr::new(rt::EMPTY.as_ptr()), jump, c"Object::AddDataProperty(&outer_it, value2, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()", c"../../test/unittests/objects/object-unittest.cc", 832);
    }
}

pub static OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_add_data_property_name_collision_test_test_info() {
    *OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddDataPropertyNameCollision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 805)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 805), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 805), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestAddDataPropertyNameCollisionTest>(TestFactoryImpl::<ObjectTestAddDataPropertyNameCollisionTest>::new_object_test_add_data_property_name_collision_test())).0).release().cast())
    };
}

impl ObjectTestAddDataPropertyNameCollisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestAddDataPropertyNameCollisionTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionTest),
    pub delete: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionTest),
    pub set_up: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionTest),
    pub tear_down: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionTest),
    pub test_body: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionTest),
    pub setup: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestAddDataPropertyNameCollisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestAddDataPropertyNameCollisionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest, base: TestWithContext);

impl ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        let factory = TestWithIsolate::i_isolate(self).factory();
        // Create two identical maps
        TestWithIsolate::run_js(self, c"a = {'regular_prop':5};b = {'regular_prop':5};".p());
        let a = <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
            Utils::open_handle_data(
                Ptr::to(
                    &mut self
                        .context()
                        .global()
                        .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
                )
                .to_local_checked()
                .deref()
                .cast(),
            ),
        ));
        let b = <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
            Utils::open_handle_data(
                Ptr::to(
                    &mut self
                        .context()
                        .global()
                        .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"b".p()))),
                )
                .to_local_checked()
                .deref()
                .cast(),
            ),
        ));
        check!(a.map().base.base.eq(b.map().base.base), c"a->map() == b->map()");
        let key = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_static_chars::<15>(Ptr::new(rt::literal(b"corrupted_prop\0")), AllocationType::Young),
        );
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            factory.new_string_from_ascii_checked(c"corrupt".p(), AllocationType::Young),
        );
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(a),
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle_js_object(a),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        // Transition `a`'s map to deprecated
        TestWithIsolate::run_js(self, c"a.corrupted_prop = 1;b.regular_prop = 5.5;".p());
        check!(a.map().is_deprecated(), c"a->map()->is_deprecated()");
        expect_death_if_supported!(Object::add_data_property(it, value, NONE, just(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), Ptr::new(rt::EMPTY.as_ptr()), jump, c"Object::AddDataProperty(&it, value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()", c"../../test/unittests/objects/object-unittest.cc", 869);
    }
}

pub static OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_add_data_property_name_collision_deprecated_map_test_test_info() {
    *OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddDataPropertyNameCollisionDeprecatedMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 835)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 835), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 835), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestAddDataPropertyNameCollisionDeprecatedMapTest>(TestFactoryImpl::<ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest>::new_object_test_add_data_property_name_collision_deprecated_map_test())).0).release().cast())
    };
}

impl ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestAddDataPropertyNameCollisionDeprecatedMapTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest),
    pub delete: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest),
    pub set_up: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest),
    pub tear_down: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest),
    pub test_body: unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest),
    pub setup:
        unsafe fn(*mut ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestAddDataPropertyNameCollisionDeprecatedMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestAddDataPropertyNameCollisionDeprecatedMapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn v8_str(isolate: Ptr<Isolate>, str_: Ptr<i8>) -> DirectHandle<String> {
    DirectHandle::from_handle(isolate.factory().new_string_from_ascii_checked(str_, AllocationType::Young))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestLookupIteratorWithStringLookupStartObjectTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestLookupIteratorWithStringLookupStartObjectTest, base: TestWithContext);

impl ObjectTestLookupIteratorWithStringLookupStartObjectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        // Factory* factory = i_isolate()->factory();
        let ii = TestWithIsolate::i_isolate(self);
        let str_ = v8_str(ii, c"some boom".p());
        let length_str = v8_str(ii, c"length".p());
        // Various "abc".blah like lookups.
        rt::check!(
            !{
                rt::local!(t, LookupIterator);
                t.construct(
                    ii,
                    DirectHandle::from_direct_handle(str_),
                    DirectHandle::from_direct_handle(v8_str(ii, c"abc".p())),
                    LookupIteratorConfiguration::DEFAULT,
                );
                !!t.is_found()
            },
            v8_fatal,
            c"!LookupIterator(ii, str, v8_str(ii, \"abc\")).IsFound()"
        );
        rt::check!(
            !{
                rt::local!(t, LookupIterator);
                t.construct(
                    ii,
                    DirectHandle::from_direct_handle(str_),
                    DirectHandle::from_direct_handle(v8_str(ii, c"-10".p())),
                    LookupIteratorConfiguration::DEFAULT,
                );
                !!t.is_found()
            },
            v8_fatal,
            c"!LookupIterator(ii, str, v8_str(ii, \"-10\")).IsFound()"
        );
        {
            // Various operations with "abc".length.
            rt::local!(
                it = LookupIterator::construct(
                    ii,
                    DirectHandle::from_direct_handle(str_),
                    DirectHandle::from_direct_handle(length_str),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            check!(it.is_found(), c"it.IsFound()");
            check_eq!(
                9,
                Smi::to_int(Object::get_property(it, false).to_handle_checked_2().deref_object()),
                c"9 == Smi::ToInt(*Object::GetProperty(&it).ToHandleChecked())"
            );
            // Try to set property using both throwing and non-throwing modes.
            check_eq!(false, Ptr::to(&mut Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::DontThrow))).from_just_move(), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            check!(Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            ii.clear_exception();
        }
        {
            // Various operations with other named properties.
            rt::local!(
                it = LookupIterator::construct(
                    ii,
                    DirectHandle::from_direct_handle(str_),
                    DirectHandle::from_direct_handle(v8_str(ii, c"blah".p())),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            check!(!it.is_found(), c"!it.IsFound()");
            check!(
                is_undefined_object(Object::get_property(it, false).to_handle_checked_2().deref_object()),
                c"IsUndefined(*Object::GetProperty(&it).ToHandleChecked())"
            );
            // Try to set property using both throwing and non-throwing modes.
            check_eq!(false, Ptr::to(&mut Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::DontThrow))).from_just_move(), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            check!(Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            ii.clear_exception();
        }
        {
            // Various operations with indexed properties.
            rt::local!(
                it = LookupIterator::construct_with_index(
                    ii,
                    DirectHandle::from_direct_handle(str_),
                    1,
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            check!(it.is_found(), c"it.IsFound()");
            check!(
                v8_str(ii, c"o".p()).arrow().arrow().arrow().equals(cast::<String, Object, _, _>(
                    Object::get_property(it, false).to_handle_checked_2().deref_object()
                )),
                c"v8_str(ii, \"o\")->Equals( Cast<String>(*Object::GetProperty(&it).ToHandleChecked()))"
            );
            // Try to set property using both throwing and non-throwing modes.
            check_eq!(false, Ptr::to(&mut Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::DontThrow))).from_just_move(), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            check!(Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            ii.clear_exception();
        }
        let mut i: usize = 0;
        while i < rt::len(NON_EXISTENT_INDICES.p()) {
            {
                // Various operations with indexed properties.
                rt::local!(
                    it = LookupIterator::construct_with_index(
                        ii,
                        DirectHandle::from_direct_handle(str_),
                        *NON_EXISTENT_INDICES.p().cast::<i32>().add(i) as usize,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                check!(!it.is_found(), c"!it.IsFound()");
                check!(
                    is_undefined_object(Object::get_property(it, false).to_handle_checked_2().deref_object()),
                    c"IsUndefined(*Object::GetProperty(&it).ToHandleChecked())"
                );
                // Try to set property using both throwing and non-throwing modes.
                check_eq!(false, Ptr::to(&mut Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::DontThrow))).from_just_move(), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
                check!(Object::set_property(it, DirectHandle::from_direct_handle(v8_str(ii, c"15".p())), StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
                ii.clear_exception();
            }
            i += 1;
        }
    }
}

pub static OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_lookup_iterator_with_string_lookup_start_object_test_test_info() {
    *OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupIteratorWithStringLookupStartObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 880)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 880), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 880), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestLookupIteratorWithStringLookupStartObjectTest>(TestFactoryImpl::<ObjectTestLookupIteratorWithStringLookupStartObjectTest>::new_object_test_lookup_iterator_with_string_lookup_start_object_test())).0).release().cast())
    };
}

pub static NON_EXISTENT_INDICES: rt::Const<[i32; 2]> = rt::Const::new([153, (String::MAX_LENGTH + 1) as i32]);

impl ObjectTestLookupIteratorWithStringLookupStartObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestLookupIteratorWithStringLookupStartObjectTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestLookupIteratorWithStringLookupStartObjectTest),
    pub delete: unsafe fn(*mut ObjectTestLookupIteratorWithStringLookupStartObjectTest),
    pub set_up: unsafe fn(*mut ObjectTestLookupIteratorWithStringLookupStartObjectTest),
    pub tear_down: unsafe fn(*mut ObjectTestLookupIteratorWithStringLookupStartObjectTest),
    pub test_body: unsafe fn(*mut ObjectTestLookupIteratorWithStringLookupStartObjectTest),
    pub setup:
        unsafe fn(*mut ObjectTestLookupIteratorWithStringLookupStartObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestLookupIteratorWithStringLookupStartObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestLookupIteratorWithStringLookupStartObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestJSObjectCopyTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestJSObjectCopyTest, base: TestWithContext);

impl ObjectTestJSObjectCopyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let constructor = <DirectHandle<JSFunction>>::from_handle(TestWithIsolate::i_isolate(self).object_function());
        let obj = factory.new_js_object(
            constructor,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let first = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"first")));
        let second = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"second")));
        let one = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), TestWithIsolate::i_isolate(self));
        let two = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(2), TestWithIsolate::i_isolate(self));
        Object::set_property_isolate(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(obj),
            DirectHandle::from_direct_handle(first),
            DirectHandle::from_direct_handle_smi(one),
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
        Object::set_property_isolate(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(obj),
            DirectHandle::from_direct_handle(second),
            DirectHandle::from_direct_handle_smi(two),
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
        Object::set_element(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(obj),
            0,
            DirectHandle::from_direct_handle(first),
            ShouldThrow::DontThrow,
        )
        .check();
        Object::set_element(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle_js_object(obj),
            1,
            DirectHandle::from_direct_handle(second),
            ShouldThrow::DontThrow,
        )
        .check();
        // Make the clone.
        let clone = <DirectHandle<JSObject>>::from_handle(factory.copy_js_object(DirectHandle::from_handle(obj)));
        expect_false!(
            clone.is_identical_to(obj),
            c"../../test/unittests/objects/object-unittest.cc",
            c"clone.is_identical_to(obj)",
            992
        );
        let mut value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_handle_js_object(obj), 0)
                .to_handle_checked_2(),
        );
        let mut value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_direct_handle_js_object(clone), 0)
                .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            998
        );
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_handle_js_object(obj), 1)
                .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_direct_handle_js_object(clone), 1)
                .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1001
        );
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_object(obj),
                DirectHandle::from_direct_handle(first),
            )
            .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(clone),
                DirectHandle::from_direct_handle(first),
            )
            .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1005
        );
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_object(obj),
                DirectHandle::from_direct_handle(second),
            )
            .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(clone),
                DirectHandle::from_direct_handle(second),
            )
            .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1008
        );
        // Flip the values on the clone.
        Object::set_property_isolate(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(clone),
            DirectHandle::from_direct_handle(first),
            DirectHandle::from_direct_handle_smi(two),
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
        Object::set_property_isolate(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(clone),
            DirectHandle::from_direct_handle(second),
            DirectHandle::from_direct_handle_smi(one),
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
        Object::set_element(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(clone),
            0,
            DirectHandle::from_direct_handle(second),
            ShouldThrow::DontThrow,
        )
        .check();
        Object::set_element(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(clone),
            1,
            DirectHandle::from_direct_handle(first),
            ShouldThrow::DontThrow,
        )
        .check();
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_handle_js_object(obj), 1)
                .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_direct_handle_js_object(clone), 0)
                .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1021
        );
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_handle_js_object(obj), 0)
                .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_direct_handle_js_object(clone), 1)
                .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1024
        );
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_object(obj),
                DirectHandle::from_direct_handle(second),
            )
            .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(clone),
                DirectHandle::from_direct_handle(first),
            )
            .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1028
        );
        value1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_object(obj),
                DirectHandle::from_direct_handle(first),
            )
            .to_handle_checked_2(),
        );
        value2 = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(clone),
                DirectHandle::from_direct_handle(second),
            )
            .to_handle_checked_2(),
        );
        expect_eq_2!(
            Ptr::to(&mut value1.deref_object()),
            Ptr::to(&mut value2.deref_object()),
            TaggedObject,
            TaggedObject,
            c"*value1",
            c"*value2",
            c"../../test/unittests/objects/object-unittest.cc",
            1031
        );
    }
}

pub static OBJECT_TEST_JS_OBJECT_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_test_js_object_copy_test_test_info() {
    *OBJECT_TEST_JS_OBJECT_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"JSObjectCopy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/object-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    971,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                971,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".p(),
                971,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrObjectTestJSObjectCopyTest>(
                    TestFactoryImpl::<ObjectTestJSObjectCopyTest>::new_object_test_js_object_copy_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ObjectTestJSObjectCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_TEST_JS_OBJECT_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestJSObjectCopyTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestJSObjectCopyTest),
    pub delete: unsafe fn(*mut ObjectTestJSObjectCopyTest),
    pub set_up: unsafe fn(*mut ObjectTestJSObjectCopyTest),
    pub tear_down: unsafe fn(*mut ObjectTestJSObjectCopyTest),
    pub test_body: unsafe fn(*mut ObjectTestJSObjectCopyTest),
    pub setup: unsafe fn(*mut ObjectTestJSObjectCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_JS_OBJECT_COPY_TEST_VTABLE: rt::Const<(rt::VTable<ObjectTestJSObjectCopyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectTestJSObjectCopyTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest, base: TestWithContext);

impl ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.correctness_fuzzer_suppressions.set(true);
        expect_death_if_supported!(
            TestWithIsolate::run_js(self, c"1n << (1n << 30n)".p()),
            c"Fatal error with no security impact:\n# Aborting on invalid BigInt length".p(),
            jump,
            c"RunJS(\"1n << (1n << 30n)\")",
            c"../../test/unittests/objects/object-unittest.cc",
            1041
        );
    }
}

pub static OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_object_test_correctness_fuzzer_suppressions_fatal_no_security_impact_test_test_info() {
    *OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"CorrectnessFuzzerSuppressionsFatalNoSecurityImpact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1034)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 1034), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/object-unittest.cc".p(), 1034), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest>(TestFactoryImpl::<ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest>::new_object_test_correctness_fuzzer_suppressions_fatal_no_security_impact_test())).0).release().cast())
    };
}

impl ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest),
    pub delete: unsafe fn(*mut ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest),
    pub set_up: unsafe fn(*mut ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest),
    pub tear_down: unsafe fn(*mut ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest),
    pub test_body: unsafe fn(*mut ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest),
    pub setup: unsafe fn(
        *mut ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
