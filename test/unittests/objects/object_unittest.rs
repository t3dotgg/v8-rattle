// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/object-unittest.cc

use crate::instance_types;
use crate::include::{v8_context, v8_local_handle, v8_object};
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, just_move, nothing_should_throw};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrObjectInstanceTypeListOrderTest, UniquePtrObjectInstanceTypeListTest,
    UniquePtrObjectStructListOrderTest, UniquePtrObjectTestAddDataPropertyNameCollisionDeprecatedMapTest,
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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitFieldBool11U32;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_4, cmp_eq_impl, cmp_eq_impl_bool, cmp_eq_impl_i32, cmp_eq_impl_i32_2,
    cmp_eq_impl_i32_usize, cmp_eq_impl_tagged_tagged, cmp_eq_impl_tagged_tagged_2, cmp_ne_impl_tagged, v8_fatal,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, MinimumCapacity, NewJSObjectType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, indirect_handle_with_isolate};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::instance_type;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, Dictionary, HAS_DETAILS, NumberDictionary, NumberDictionaryBaseShape, NumberDictionaryShape,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    FunctionKind, is_accessor_function, is_arrow_function, is_async_function, is_async_generator_function,
    is_base_constructor, is_class_constructor, is_concise_method, is_constructable, is_default_constructor,
    is_derived_constructor, is_function_without_prototype, is_generator_function,
};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_js_function};
use crate::src::objects::instance_type::{IS_NOT_STRING_MASK, InstanceType, STRING_TAG};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_number, is_smi_object, is_zero};
use crate::src::objects::objects::{EnforceDefineSemantics, Object, is_minus_zero};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::property_details::{INVALID_ENUM_CACHE_SENTINEL, NONE, PropertyCellType, PropertyDetails};
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfoFlags};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedJSPrototype, TaggedObject};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::test_::shared::copies::src::base::logging::cmp_ne_impl_fixed_array;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_i32_i32, cmp_helper_le_instance_type, cmp_helper_lt_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_isolate_with_internal_isolate_mixin,
    get_type_id_test_with_native_context,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithContext, SuiteApiResolverTestWithIsolate, TestFactoryBase,
    TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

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
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_instance_type(
                    &raw mut gtest_ar,
                    c"InstanceType::FIRST_NONSTRING_TYPE".as_ptr(),
                    c"instance_type".as_ptr(),
                    &instance_types::FIRST_NONSTRING_TYPE,
                    &raw const instance_type,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            35,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            false
        }
    }
}

pub unsafe fn check_one_instance_type(instance_type: InstanceType) {
    if is_in_string_instance_type_list(instance_type) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (instance_type as u32 & IS_NOT_STRING_MASK) == STRING_TAG
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<33>(t.live(), rt::literal(b"Failing IsString mask check for \0")),
                        instance_type,
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(instance_type & kIsNotStringMask) == kStringTag".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    } else {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (instance_type as u32 & IS_NOT_STRING_MASK) == STRING_TAG
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<34>(t.live(), rt::literal(b"Failing !IsString mask check for \0")),
                        instance_type,
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(instance_type & kIsNotStringMask) == kStringTag".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectInstanceTypeListTest {
    pub base: Test,
}

impl ObjectInstanceTypeListTest {
    pub unsafe fn test_body(this: *mut Self) {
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectInstanceTypeListTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstanceTypeList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrObjectInstanceTypeListTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectInstanceTypeListTest>>(
                    TestFactoryImplVtable::<ObjectInstanceTypeListTest>::new_object_instance_type_list_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectInstanceTypeListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OBJECT_INSTANCE_TYPE_LIST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: ObjectInstanceTypeListTestVtable {
            destroy: ObjectInstanceTypeListTest::destroy,
            delete: |p0| unsafe {
                ObjectInstanceTypeListTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectInstanceTypeListTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectInstanceTypeListOrderTest {
    pub base: Test,
}

impl ObjectInstanceTypeListOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut current: i32 = 0;
        let mut prev: i32 = -1;
        let mut current_type = current as InstanceType;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_instance_type(
                &raw mut gtest_ar,
                c"current_type".as_ptr(),
                c"InstanceType::FIRST_TYPE".as_ptr(),
                &raw const current_type,
                &instance_types::FIRST_TYPE,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_instance_type(
                &raw mut gtest_ar,
                c"current_type".as_ptr(),
                c"InstanceType::INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                &raw const current_type,
                &instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        current_type = instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SEQ_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CONS_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SLICED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::THIN_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SEQ_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CONS_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SLICED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::THIN_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<8>(
                                    Message::shl_i8_array::<37>(
                                        t.live(),
                                        rt::literal(b" INSTANCE_TYPE_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b"last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
    }
}

pub static OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_instance_type_list_order_test_test_info() {
    *OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectInstanceTypeListOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstanceTypeListOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                59,
            ),
            UniquePtrObjectInstanceTypeListOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectInstanceTypeListOrderTest>>(
                    TestFactoryImplVtable::<ObjectInstanceTypeListOrderTest>::new_object_instance_type_list_order_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectInstanceTypeListOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OBJECT_INSTANCE_TYPE_LIST_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: ObjectInstanceTypeListOrderTestVtable {
        destroy: ObjectInstanceTypeListOrderTest::destroy,
        delete: |p0| unsafe {
            ObjectInstanceTypeListOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectInstanceTypeListOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStructListOrderTest {
    pub base: Test,
}

impl ObjectStructListOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut current = instance_types::FIRST_STRUCT_TYPE as i32;
        let mut prev = current.wrapping_sub(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(&raw mut gtest_ar, c"0".as_ptr(), c"prev".as_ptr(), &0, &raw const prev);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut current_type = instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ASYNC_RESUME_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CALLABLE_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CALLBACK_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ACCESS_CHECK_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ACCESSOR_PAIR_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ASYNC_GENERATOR_REQUEST_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::BREAK_POINT_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::BREAK_POINT_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::BYTECODE_WRAPPER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CALL_SITE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CLASS_BOILERPLATE_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CLASS_POSITIONS_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::CODE_WRAPPER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ENUM_CACHE_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::ERROR_STACK_DATA_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::MODULE_REQUEST_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_CAPABILITY_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_REACTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROTOTYPE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::REG_EXP_DATA_WRAPPER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SCRIPT_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SCRIPT_OR_MODULE_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::STACK_FRAME_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::STACK_TRACE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::TUPLE2_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
        current_type = instance_types::WASM_EXCEPTION_TAG_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<InstanceType>(
                        Message::shl_i8_array::<16>(
                            Message::shl_3::<InstanceType>(
                                Message::shl_i8_array::<9>(
                                    Message::shl_i8_array::<30>(
                                        t.live(),
                                        rt::literal(b" STRUCT_LIST is not ordered: \0"),
                                    ),
                                    rt::literal(b" last = \0"),
                                ),
                                prev as InstanceType,
                            ),
                            rt::literal(b" vs. current = \0"),
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        prev = current;
    }
}

pub static OBJECT_STRUCT_LIST_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_struct_list_order_test_test_info() {
    *OBJECT_STRUCT_LIST_ORDER_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrObjectStructListOrderTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"StructListOrder".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        85,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    85,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    85,
                ),
                UniquePtrObjectStructListOrderTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStructListOrderTest>>(
                        TestFactoryImplVtable::<ObjectStructListOrderTest>::new_object_struct_list_order_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectStructListOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OBJECT_STRUCT_LIST_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: ObjectStructListOrderTestVtable {
            destroy: ObjectStructListOrderTest::destroy,
            delete: |p0| unsafe {
                ObjectStructListOrderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectStructListOrderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithIsolateDictionaryGrowthTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectWithIsolateDictionaryGrowthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut dict = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        let value = DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        )
            as *mut FactoryBase<Factory>));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        // This test documents the expected growth behavior of a dictionary getting
        // elements added to it one by one.
        const { assert!(HashTableBase::MIN_CAPACITY == 4) };
        let mut i: u32 = 1;
        // 3 elements fit into the initial capacity.
        while i <= 3 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = cmp_eq_impl_i32_2(4, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
            rt::check!(_cmp, v8_fatal, c"4 == dict->Capacity()");
            i += 1;
        }
        // 4th element triggers growth.
        while i <= 5 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = cmp_eq_impl_i32_2(8, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
            rt::check!(_cmp, v8_fatal, c"8 == dict->Capacity()");
            i += 1;
        }
        // 6th element triggers growth.
        while i <= 11 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = cmp_eq_impl_i32_2(16, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
            rt::check!(_cmp, v8_fatal, c"16 == dict->Capacity()");
            i += 1;
        }
        // 12th element triggers growth.
        while i <= 21 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = cmp_eq_impl_i32_2(32, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
            rt::check!(_cmp, v8_fatal, c"32 == dict->Capacity()");
            i += 1;
        }
        // 22nd element triggers growth.
        while i <= 43 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = cmp_eq_impl_i32_2(64, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
            rt::check!(_cmp, v8_fatal, c"64 == dict->Capacity()");
            i += 1;
        }
        // 44th element triggers growth.
        while i <= 50 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = cmp_eq_impl_i32_2(128, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
            rt::check!(_cmp, v8_fatal, c"128 == dict->Capacity()");
            i += 1;
        }
        // If we grow by larger chunks, the next (sufficiently big) power of 2 is
        // chosen as the capacity.
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::ensure_capacity::<Isolate>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            dict,
            65,
            AllocationType::Young,
        );
        let _cmp = cmp_eq_impl_i32_2(128, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"128 == dict->Capacity()");
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::ensure_capacity::<Isolate>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            dict,
            30,
            AllocationType::Young,
        );
        let _cmp = cmp_eq_impl_i32_2(64, HashTableBase::capacity(dict.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"64 == dict->Capacity()");
    }
}

pub static OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_with_isolate_dictionary_growth_test_test_info() {
    *OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectWithIsolateDictionaryGrowthTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DictionaryGrowth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrObjectWithIsolateDictionaryGrowthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectWithIsolateDictionaryGrowthTest>>(TestFactoryImplVtable::<ObjectWithIsolateDictionaryGrowthTest>::new_object_with_isolate_dictionary_growth_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectWithIsolateDictionaryGrowthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_WITH_ISOLATE_DICTIONARY_GROWTH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectWithIsolateDictionaryGrowthTestVtable {
        destroy: ObjectWithIsolateDictionaryGrowthTest::destroy,
        delete: |p0| unsafe {
            ObjectWithIsolateDictionaryGrowthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectWithIsolateDictionaryGrowthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextContextMapsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextContextMapsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let verify_function_prototype_map = TestWithNativeContextContextMapsTestTestBodyClosure { this_: this };
        TestWithNativeContextContextMapsTestTestBodyClosure::call(
            &raw const verify_function_prototype_map,
            ContextField::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            ContextField::STRING_FUNCTION_INDEX as i32,
        );
        TestWithNativeContextContextMapsTestTestBodyClosure::call(
            &raw const verify_function_prototype_map,
            ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32,
            ContextField::REGEXP_FUNCTION_INDEX as i32,
        );
        TestWithNativeContextContextMapsTestTestBodyClosure::call(
            &raw const verify_function_prototype_map,
            ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            ContextField::OBJECT_FUNCTION_INDEX as i32,
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_context_maps_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextContextMapsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextMaps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrTestWithNativeContextContextMapsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextContextMapsTest>>(TestFactoryImplVtable::<TestWithNativeContextContextMapsTest>::new_test_with_native_context_context_maps_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextContextMapsTestTestBodyClosure {
    pub this_: *mut TestWithNativeContextContextMapsTest,
}

impl TestWithNativeContextContextMapsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, stored_map_context_index: i32, stored_ctor_context_index: i32) {
        let context = DirectHandle::<Context>::from_direct_handle_native_context(
            WithInternalIsolateMixinTestWithContext::native_context(
                (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
            ),
        );
        let this_map = DirectHandle::<Map>::with_object(cast::<TaggedObject, Tagged<Map>, Map, Object>(Context::get_no_cell(context.arrow().arrow().arrow(), stored_map_context_index)), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let fun = DirectHandle::<JSFunction>::with_object(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(Context::get_no_cell(context.arrow().arrow().arrow(), stored_ctor_context_index)), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let proto = DirectHandle::<JSObject>::with_object(cast::<TaggedJSPrototype, Tagged<JSObject>, JSObject, Union<JSReceiver, Null>>(Map::prototype(JSFunction::initial_map(fun.arrow().arrow().arrow()).arrow())), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let that_map = DirectHandle::<Map>::with_object(HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSReceiver::has_fast_properties(
                        proto.arrow().arrow().arrow() as *const JSReceiver
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        176,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proto->HasFastProperties()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<Map>, Tagged<Map>>(
                &raw mut gtest_ar,
                c"*this_map".as_ptr(),
                c"*that_map".as_ptr(),
                &this_map.deref(),
                &that_map.deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl TestWithNativeContextContextMapsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_CONTEXT_MAPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextContextMapsTestVtable {
        destroy: TestWithNativeContextContextMapsTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextContextMapsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextContextMapsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextInitialObjectsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextInitialObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Initial ArrayIterator prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<JSObject>, Tagged<JSObject>>(
                &raw mut gtest_ar,
                c"native_context()->initial_array_iterator_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"[][Symbol.iterator]().__proto__\")".as_ptr(),
                &Context::initial_array_iterator_prototype(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
                &WithInternalIsolateMixinTestWithContext::run_js_js_object(
                    this as *mut WithInternalIsolateMixinTestWithContext,
                    c"[][Symbol.iterator]().__proto__".as_ptr(),
                )
                .deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Initial Array prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<JSObject>, Tagged<JSObject>>(
                &raw mut gtest_ar,
                c"native_context()->initial_array_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"Array.prototype\")".as_ptr(),
                &Context::initial_array_prototype(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
                &WithInternalIsolateMixinTestWithContext::run_js_js_object(
                    this as *mut WithInternalIsolateMixinTestWithContext,
                    c"Array.prototype".as_ptr(),
                )
                .deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Initial Generator prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<JSObject>, Tagged<JSObject>>(
                &raw mut gtest_ar,
                c"native_context()->initial_generator_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"(function*(){}).__proto__.prototype\")".as_ptr(),
                &Context::initial_generator_prototype(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
                &WithInternalIsolateMixinTestWithContext::run_js_js_object(
                    this as *mut WithInternalIsolateMixinTestWithContext,
                    c"(function*(){}).__proto__.prototype".as_ptr(),
                )
                .deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Initial Iterator prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<JSObject>, Tagged<JSObject>>(
                &raw mut gtest_ar,
                c"native_context()->initial_iterator_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"[][Symbol.iterator]().__proto__.__proto__\")".as_ptr(),
                &Context::initial_iterator_prototype(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
                &WithInternalIsolateMixinTestWithContext::run_js_js_object(
                    this as *mut WithInternalIsolateMixinTestWithContext,
                    c"[][Symbol.iterator]().__proto__.__proto__".as_ptr(),
                )
                .deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Initial Object prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<JSObject>, Tagged<JSObject>>(
                &raw mut gtest_ar,
                c"native_context()->initial_object_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"Object.prototype\")".as_ptr(),
                &Context::initial_object_prototype(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
                &WithInternalIsolateMixinTestWithContext::run_js_js_object(
                    this as *mut WithInternalIsolateMixinTestWithContext,
                    c"Object.prototype".as_ptr(),
                )
                .deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_initial_objects_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextInitialObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitialObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrTestWithNativeContextInitialObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextInitialObjectsTest>>(TestFactoryImplVtable::<TestWithNativeContextInitialObjectsTest>::new_test_with_native_context_initial_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContextInitialObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_INITIAL_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextInitialObjectsTestVtable {
        destroy: TestWithNativeContextInitialObjectsTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextInitialObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextInitialObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextEmptyFunctionScopeInfoTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextEmptyFunctionScopeInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Check that the empty_function has a properly set up ScopeInfo.
        let function =
            DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
                this as *mut WithInternalIsolateMixinTestWithContext,
                c"(function(){})".as_ptr(),
            ));
        let scope_info = DirectHandle::<ScopeInfo>::with_object(SharedFunctionInfo::scope_info(JSFunction::shared(function.arrow().arrow().arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let empty_function_scope_info = DirectHandle::<ScopeInfo>::with_object(SharedFunctionInfo::scope_info(JSFunction::shared(Isolate::empty_function(WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext)).arrow().arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ScopeInfoFlags, ScopeInfoFlags>(
                &raw mut gtest_ar,
                c"scope_info->flags()".as_ptr(),
                c"empty_function_scope_info->flags()".as_ptr(),
                &ScopeInfo::flags(scope_info.arrow().arrow().arrow()),
                &ScopeInfo::flags(empty_function_scope_info.arrow().arrow().arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"scope_info->ParameterCount()".as_ptr(),
                c"empty_function_scope_info->ParameterCount()".as_ptr(),
                &ScopeInfo::parameter_count(scope_info.arrow().arrow().arrow()),
                &ScopeInfo::parameter_count(empty_function_scope_info.arrow().arrow().arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"scope_info->ContextLocalCount()".as_ptr(),
                c"empty_function_scope_info->ContextLocalCount()".as_ptr(),
                &ScopeInfo::context_local_count(scope_info.arrow().arrow().arrow()),
                &ScopeInfo::context_local_count(empty_function_scope_info.arrow().arrow().arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_empty_function_scope_info_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextEmptyFunctionScopeInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyFunctionScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrTestWithNativeContextEmptyFunctionScopeInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextEmptyFunctionScopeInfoTest>>(TestFactoryImplVtable::<TestWithNativeContextEmptyFunctionScopeInfoTest>::new_test_with_native_context_empty_function_scope_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContextEmptyFunctionScopeInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_EMPTY_FUNCTION_SCOPE_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextEmptyFunctionScopeInfoTestVtable {
        destroy: TestWithNativeContextEmptyFunctionScopeInfoTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextEmptyFunctionScopeInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextEmptyFunctionScopeInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextCanOnlyAccessFixedFormalParametersTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextCanOnlyAccessFixedFormalParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let run = TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure { this_: this };
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"(function(){})".as_ptr(),
            false,
            false,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"(() => {})".as_ptr(),
            false,
            true,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"((...a) => {})".as_ptr(),
            false,
            false,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(){})".as_ptr(),
            false,
            true,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(...a) {})".as_ptr(),
            false,
            false,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function() { return arguments; })".as_ptr(),
            true,
            false,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function() { return eval(''); })".as_ptr(),
            true,
            false,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function() { () => { return arguments; }})".as_ptr(),
            true,
            false,
        );
        TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function() { () => { return eval(''); }})".as_ptr(),
            true,
            false,
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_can_only_access_fixed_formal_parameters_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextCanOnlyAccessFixedFormalParametersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanOnlyAccessFixedFormalParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrTestWithNativeContextCanOnlyAccessFixedFormalParametersTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TestWithNativeContextCanOnlyAccessFixedFormalParametersTest>,
                >(TestFactoryImplVtable::<
                    TestWithNativeContextCanOnlyAccessFixedFormalParametersTest,
                >::new_test_with_native_context_can_only_access_fixed_formal_parameters_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure {
    pub this_: *mut TestWithNativeContextCanOnlyAccessFixedFormalParametersTest,
}

impl TestWithNativeContextCanOnlyAccessFixedFormalParametersTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const i8, allocates: bool, only_fixed: bool) {
        let function =
            DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
                (*this).this_ as *mut WithInternalIsolateMixinTestWithContext,
                f,
            ));
        let scope_info = DirectHandle::<ScopeInfo>::with_object(SharedFunctionInfo::scope_info(JSFunction::shared(function.arrow().arrow().arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let flags = ScopeInfo::flags(scope_info.arrow().arrow().arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"allocates".as_ptr(),
                c"ScopeInfo::Flags::AllocatesArgumentsBit::decode(flags)".as_ptr(),
                &raw const allocates,
                &BitFieldBool11U32::decode::<{ BitFieldBool11U32::MASK_BOOL }>(flags.base.to_u32()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"only_fixed".as_ptr(),
                c"scope_info->CanOnlyAccessFixedFormalParameters()".as_ptr(),
                &raw const only_fixed,
                &ScopeInfo::can_only_access_fixed_formal_parameters(scope_info.arrow().arrow().arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl TestWithNativeContextCanOnlyAccessFixedFormalParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_CAN_ONLY_ACCESS_FIXED_FORMAL_PARAMETERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextCanOnlyAccessFixedFormalParametersTestVtable {
        destroy: TestWithNativeContextCanOnlyAccessFixedFormalParametersTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextCanOnlyAccessFixedFormalParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextCanOnlyAccessFixedFormalParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextUnusedParametersTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TestWithNativeContextUnusedParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let run = TestWithNativeContextUnusedParametersTestTestBodyClosure { this_: this };
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(){})".as_ptr(),
            initializer_list::<bool>::new(),
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a) { a })".as_ptr(),
            initializer_list::<bool> { __begin: &[true] as *const [bool; 1] as *const bool, __size: 1 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a) { })".as_ptr(),
            initializer_list::<bool> { __begin: &[false] as *const [bool; 1] as *const bool, __size: 1 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a, b){})".as_ptr(),
            initializer_list::<bool> { __begin: &[false, false] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a, b){ a })".as_ptr(),
            initializer_list::<bool> { __begin: &[true, false] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a, b){ b })".as_ptr(),
            initializer_list::<bool> { __begin: &[false, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a, b){ a; b })".as_ptr(),
            initializer_list::<bool> { __begin: &[true, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        // initializers are non-simple
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a, b = a) {})".as_ptr(),
            initializer_list::<bool> { __begin: &[true, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"'use strict'; (function(a = b, b) {})".as_ptr(),
            initializer_list::<bool> { __begin: &[true, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"(() => {})".as_ptr(),
            initializer_list::<bool>::new(),
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a) => { a })".as_ptr(),
            initializer_list::<bool> { __begin: &[true] as *const [bool; 1] as *const bool, __size: 1 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a) => { })".as_ptr(),
            initializer_list::<bool> { __begin: &[false] as *const [bool; 1] as *const bool, __size: 1 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a, b) => {})".as_ptr(),
            initializer_list::<bool> { __begin: &[false, false] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a, b) => { a })".as_ptr(),
            initializer_list::<bool> { __begin: &[true, false] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a, b) => { b })".as_ptr(),
            initializer_list::<bool> { __begin: &[false, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a, b) => { a; b })".as_ptr(),
            initializer_list::<bool> { __begin: &[true, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        // initializers, rest params are non-simple
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a, b = a) => {})".as_ptr(),
            initializer_list::<bool> { __begin: &[true, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((a = b, b) => {})".as_ptr(),
            initializer_list::<bool> { __begin: &[true, true] as *const [bool; 2] as *const bool, __size: 2 },
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((...a) => { })".as_ptr(),
            initializer_list::<bool>::new(),
        );
        TestWithNativeContextUnusedParametersTestTestBodyClosure::call(
            &raw const run,
            c"((...a) => { a })".as_ptr(),
            initializer_list::<bool>::new(),
        );
    }
}

pub static TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_with_native_context_unused_parameters_test_test_info() {
    *TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithNativeContextUnusedParametersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnusedParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrTestWithNativeContextUnusedParametersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithNativeContextUnusedParametersTest>>(TestFactoryImplVtable::<TestWithNativeContextUnusedParametersTest>::new_test_with_native_context_unused_parameters_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextUnusedParametersTestTestBodyClosure {
    pub this_: *mut TestWithNativeContextUnusedParametersTest,
}

impl TestWithNativeContextUnusedParametersTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const i8, used_bits: initializer_list<bool>) {
        let function =
            DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
                (*this).this_ as *mut WithInternalIsolateMixinTestWithContext,
                f,
            ));
        let scope_info = DirectHandle::<ScopeInfo>::with_object(SharedFunctionInfo::scope_info(JSFunction::shared(function.arrow().arrow().arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let _cmp =
            cmp_eq_impl_i32_usize(ScopeInfo::parameter_count(scope_info.arrow().arrow().arrow()), used_bits.size());
        rt::check!(_cmp, v8_fatal, c"scope_info->ParameterCount() == used_bits.size()");
        let bits = ScopeInfo::unused_parameter_bits(scope_info.arrow().arrow().arrow());
        for i in 0..32u32 {
            let unused = ((bits >> i) & 1) != 0;
            if (i as usize) < used_bits.size() {
                check_eq_4!(*used_bits.begin().offset(i as isize), !unused, c"used_bits.begin()[i] == !unused");
            } else {
                check!(!unused, c"!unused");
            }
        }
    }
}

impl TestWithNativeContextUnusedParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_NATIVE_CONTEXT_UNUSED_PARAMETERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TestWithNativeContextUnusedParametersTestVtable {
        destroy: TestWithNativeContextUnusedParametersTest::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextUnusedParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithNativeContextUnusedParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_object(isolate: *mut Isolate, obj: DirectHandle<Object>, string: *const i8) {
    let print_string = DirectHandle::<String>::from_handle(String::flatten_isolate_string_handle(
        isolate,
        indirect_handle_with_isolate::<String>(Object::no_side_effects_to_string(isolate, obj), isolate),
        AllocationType::Young,
    ));
    check!(
        String::is_one_byte_equal_to(
            print_string.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8>::from_s(string)
        ),
        c"print_string->IsOneByteEqualTo(string)"
    );
}

pub unsafe fn check_smi(isolate: *mut Isolate, value: i32, string: *const i8) {
    let handle =
        DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(value).base), isolate);
    check_object(isolate, handle, string);
}

pub unsafe fn check_string(isolate: *mut Isolate, value: *const i8, string: *const i8) {
    let handle = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
        AllocationType::Young,
    ));
    check_object(isolate, DirectHandle::<Object>::from_direct_handle(handle), string);
}

pub unsafe fn check_number(isolate: *mut Isolate, value: f64, string: *const i8) {
    let number = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    ));
    check!(is_number(number.deref_object()), c"IsNumber(*number)");
    check_object(isolate, number, string);
}

pub unsafe fn check_boolean(isolate: *mut Isolate, value: bool, string: *const i8) {
    check_object(
        isolate,
        DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )),
        string,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestNoSideEffectsToStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestNoSideEffectsToStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        check_string(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"fisk hest".as_ptr(), c"fisk hest".as_ptr());
        check_number(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 42.3, c"42.3".as_ptr());
        check_smi(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 42, c"42".as_ptr());
        check_boolean(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), true, c"true".as_ptr());
        check_boolean(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), false, c"false".as_ptr());
        check_boolean(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), false, c"false".as_ptr());
        let smi_42 = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(42).base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_bigint(BigInt::from_number(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), smi_42).to_handle_checked()), c"42".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>)), c"undefined".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>)), c"null".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::error_to_string::<Isolate>(factory as *mut FactoryBase<Factory>)), c"[object Error]".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::unscopables_symbol::<Isolate>(factory as *mut FactoryBase<Factory>)), c"Symbol(Symbol.unscopables)".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_js_object(Factory::new_error_js_function_string_2(factory, DirectHandle::<JSFunction>::from_handle(Isolate::error_function(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new())), c"Error".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_js_object(Factory::new_error_js_function_string_2(factory, DirectHandle::<JSFunction>::from_handle(Isolate::error_function(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(factory as *mut FactoryBase<Factory>, c"fisk hest".as_ptr(), AllocationType::Young)), DirectHandle::<Object>::new())), c"Error: fisk hest".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_js_object(Factory::new_js_object(factory, DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper)), c"#<Object>".as_ptr());
        check_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle_js_proxy(Factory::new_js_proxy(factory, DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object(factory, DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper)), DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object(factory, DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper)), false)), c"#<Object>".as_ptr());
    }
}

pub static OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_no_side_effects_to_string_test_test_info() {
    *OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestNoSideEffectsToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoSideEffectsToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                315,
            ),
            UniquePtrObjectTestNoSideEffectsToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestNoSideEffectsToStringTest>>(TestFactoryImplVtable::<ObjectTestNoSideEffectsToStringTest>::new_object_test_no_side_effects_to_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestNoSideEffectsToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_NO_SIDE_EFFECTS_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestNoSideEffectsToStringTestVtable {
        destroy: ObjectTestNoSideEffectsToStringTest::destroy,
        delete: |p0| unsafe {
            ObjectTestNoSideEffectsToStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestNoSideEffectsToStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestNoSideEffectsToMaybeStringWithProxyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestNoSideEffectsToMaybeStringWithProxyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let target = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), target, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>)), NONE);
        let proxy = DirectHandle::<JSProxy>::from_handle(Factory::new_js_proxy(
            factory,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(target),
            DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object(
                factory,
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )),
            false,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::no_side_effects_to_maybe_string(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            DirectHandle::<Object>::from_direct_handle_js_proxy(proxy)
                        )
                        .is_null()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        365,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Object::NoSideEffectsToMaybeString(i_isolate(), proxy).is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_no_side_effects_to_maybe_string_with_proxy_test_test_info() {
    *OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestNoSideEffectsToMaybeStringWithProxyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoSideEffectsToMaybeStringWithProxy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrObjectTestNoSideEffectsToMaybeStringWithProxyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestNoSideEffectsToMaybeStringWithProxyTest>>(TestFactoryImplVtable::<ObjectTestNoSideEffectsToMaybeStringWithProxyTest>::new_object_test_no_side_effects_to_maybe_string_with_proxy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestNoSideEffectsToMaybeStringWithProxyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_NO_SIDE_EFFECTS_TO_MAYBE_STRING_WITH_PROXY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestNoSideEffectsToMaybeStringWithProxyTestVtable {
        destroy: ObjectTestNoSideEffectsToMaybeStringWithProxyTest::destroy,
        delete: |p0| unsafe {
            ObjectTestNoSideEffectsToMaybeStringWithProxyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestNoSideEffectsToMaybeStringWithProxyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestEnumCacheTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestEnumCacheTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Create a nice transition tree:
        // (a) --> (b) --> (c)   shared DescriptorArray 1
        //          |
        //          +---> (cc)   shared DescriptorArray 2
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function O(a) { this.a = 1 };a = new O();b = new O();b.b = 2;c = new O();c.b = 2;c.c = 3;cc = new O();cc.b = 2;cc.cc = 4;".as_ptr());
        let a = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(Utils::open_direct_handle_data(
            Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"a".as_ptr(),
                )),
            ))) as *const Data,
        ));
        let b = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(Utils::open_direct_handle_data(
            Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"b".as_ptr(),
                )),
            ))) as *const Data,
        ));
        let c = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(Utils::open_direct_handle_data(
            Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"c".as_ptr(),
                )),
            ))) as *const Data,
        ));
        let cc =
            cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(Utils::open_direct_handle_data(
                Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                        Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        )),
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"cc".as_ptr(),
                    )),
                ))) as *const Data,
            ));
        // Check the transition tree.
        let _cmp = cmp_eq_impl_tagged_tagged_2::<DescriptorArray, DescriptorArray>(
            Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors() == b->map()->instance_descriptors()");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<DescriptorArray, DescriptorArray>(
            Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors() == c->map()->instance_descriptors()");
        let _cmp = cmp_ne_impl_tagged::<DescriptorArray>(
            Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
            Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors() != cc->map()->instance_descriptors()");
        let _cmp = cmp_ne_impl_tagged::<DescriptorArray>(
            Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors() != cc->map()->instance_descriptors()");
        // Check that the enum_length is unset.
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->EnumLength() == kInvalidEnumCacheSentinel");
        // Check that the EnumCache is empty.
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        // The EnumCache is shared on the DescriptorArray, creating it on {cc} has no
        // effect on the other maps.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var s = 0; for (let key in cc) { s += cc[key] };".as_ptr(),
        );
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        check_eq!(
            Map::enum_length(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
            3,
            c"cc->map()->EnumLength() == 3"
        );
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        );
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"enum_cache != *factory->empty_enum_cache()");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            3,
            c"enum_cache->keys()->length().value() == 3u"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            3,
            c"enum_cache->indices()->length().value() == 3u"
        );
        // Initializing the EnumCache for the topmost map {a} will not create the
        // cache for the other maps.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var s = 0; for (let key in a) { s += a[key] };".as_ptr(),
        );
        check_eq!(
            Map::enum_length(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            1,
            c"a->map()->EnumLength() == 1"
        );
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        check_eq!(
            Map::enum_length(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
            3,
            c"cc->map()->EnumLength() == 3"
        );
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        );
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"enum_cache != *factory->empty_enum_cache()");
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()");
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            1,
            c"enum_cache->keys()->length().value() == 1u"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            1,
            c"enum_cache->indices()->length().value() == 1u"
        );
        // Creating the EnumCache for {c} will create a new EnumCache on the shared
        // DescriptorArray.
        let mut previous_enum_cache = DirectHandle::<EnumCache>::with_object(DescriptorArray::enum_cache(Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let mut previous_keys = DirectHandle::<FixedArray>::with_object(EnumCache::keys(previous_enum_cache.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let mut previous_indices = DirectHandle::<FixedArray>::with_object(EnumCache::indices(previous_enum_cache.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var s = 0; for (let key in c) { s += c[key] };".as_ptr(),
        );
        check_eq!(
            Map::enum_length(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            1,
            c"a->map()->EnumLength() == 1"
        );
        let _cmp = cmp_eq_impl_i32(
            Map::enum_length(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            INVALID_ENUM_CACHE_SENTINEL,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        check_eq!(
            Map::enum_length(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
            3,
            c"c->map()->EnumLength() == 3"
        );
        check_eq!(
            Map::enum_length(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
            3,
            c"cc->map()->EnumLength() == 3"
        );
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        );
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"enum_cache != *factory->empty_enum_cache()");
        // The keys and indices caches are updated.
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(enum_cache, previous_enum_cache.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache == *previous_enum_cache");
        let _cmp = cmp_ne_impl_fixed_array(EnumCache::keys(enum_cache.arrow()), previous_keys.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache->keys() != *previous_keys");
        let _cmp = cmp_ne_impl_fixed_array(EnumCache::indices(enum_cache.arrow()), previous_indices.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache->indices() != *previous_indices");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                previous_keys.arrow().arrow().arrow() as *const FixedArrayBase
            )),
            1,
            c"previous_keys->length().value() == 1u"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                previous_indices.arrow().arrow().arrow() as *const FixedArrayBase
            )),
            1,
            c"previous_indices->length().value() == 1u"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            3,
            c"enum_cache->keys()->length().value() == 3u"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            3,
            c"enum_cache->indices()->length().value() == 3u"
        );
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()");
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != enum_cache");
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            previous_enum_cache.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != *previous_enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
        // {b} can reuse the existing EnumCache, hence we only need to set the correct
        // enum_length on the map without modifying the cache itself.
        previous_enum_cache = direct_handle_tagged::<Tagged<EnumCache>, EnumCache>(DescriptorArray::enum_cache(Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        previous_keys = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(EnumCache::keys(previous_enum_cache.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        previous_indices = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(EnumCache::indices(previous_enum_cache.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var s = 0; for (let key in b) { s += b[key] };".as_ptr(),
        );
        check_eq!(
            Map::enum_length(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            1,
            c"a->map()->EnumLength() == 1"
        );
        check_eq!(
            Map::enum_length(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow()),
            2,
            c"b->map()->EnumLength() == 2"
        );
        check_eq!(
            Map::enum_length(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()),
            3,
            c"c->map()->EnumLength() == 3"
        );
        check_eq!(
            Map::enum_length(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow()),
            3,
            c"cc->map()->EnumLength() == 3"
        );
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        );
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"enum_cache != *factory->empty_enum_cache()");
        // The keys and indices caches are not updated.
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(enum_cache, previous_enum_cache.deref());
        rt::check!(_cmp, v8_fatal, c"enum_cache == *previous_enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged::<FixedArray, FixedArray>(
            EnumCache::keys(enum_cache.arrow()),
            previous_keys.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"enum_cache->keys() == *previous_keys");
        let _cmp = cmp_eq_impl_tagged_tagged::<FixedArray, FixedArray>(
            EnumCache::indices(enum_cache.arrow()),
            previous_indices.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"enum_cache->indices() == *previous_indices");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            3,
            c"enum_cache->keys()->length().value() == 3u"
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.arrow()).arrow() as *const FixedArrayBase
            )),
            3,
            c"enum_cache->indices()->length().value() == 3u"
        );
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            FactoryBase::<Factory>::empty_enum_cache(factory as *mut FactoryBase<Factory>).deref(),
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()");
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != enum_cache");
        let _cmp = cmp_ne_impl_tagged::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(cc.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            previous_enum_cache.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"cc->map()->instance_descriptors()->enum_cache() != *previous_enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(b.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(HeapObject::map(c.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, v8_fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
    }
}

pub static OBJECT_TEST_ENUM_CACHE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_enum_cache_test_test_info() {
    *OBJECT_TEST_ENUM_CACHE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestEnumCacheTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnumCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    368,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                368,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                368,
            ),
            UniquePtrObjectTestEnumCacheTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ObjectTestEnumCacheTest>>(TestFactoryImplVtable::<
                        ObjectTestEnumCacheTest,
                    >::new_object_test_enum_cache_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestEnumCacheTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const OBJECT_TEST_ENUM_CACHE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestEnumCacheTestVtable {
            destroy: ObjectTestEnumCacheTest::destroy,
            delete: |p0| unsafe {
                ObjectTestEnumCacheTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestEnumCacheTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestObjectMethodsThatTruncateMinusZeroTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestObjectMethodsThatTruncateMinusZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let minus_zero = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, -1.0 * 0.0),
        );
        check!(is_minus_zero(minus_zero.deref_object()), c"IsMinusZero(*minus_zero)");
        let mut result = DirectHandle::<Object>::from_handle_number(Object::to_integer_handle(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), minus_zero).to_handle_checked());
        check!(is_zero(result.deref_object()), c"IsZero(*result)");
        result = DirectHandle::<Object>::from_handle(Object::to_length(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_handle(minus_zero)).to_handle_checked());
        check!(is_zero(result.deref_object()), c"IsZero(*result)");
        // Choose an error message template, doesn't matter which.
        result = DirectHandle::<Object>::from_handle(Object::to_index_handle(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), minus_zero, MessageTemplate::InvalidAtomicAccessIndex).to_handle_checked());
        check!(is_zero(result.deref_object()), c"IsZero(*result)");
    }
}

pub static OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_object_methods_that_truncate_minus_zero_test_test_info() {
    *OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestObjectMethodsThatTruncateMinusZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectMethodsThatTruncateMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrObjectTestObjectMethodsThatTruncateMinusZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestObjectMethodsThatTruncateMinusZeroTest>>(TestFactoryImplVtable::<ObjectTestObjectMethodsThatTruncateMinusZeroTest>::new_object_test_object_methods_that_truncate_minus_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestObjectMethodsThatTruncateMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_OBJECT_METHODS_THAT_TRUNCATE_MINUS_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestObjectMethodsThatTruncateMinusZeroTestVtable {
        destroy: ObjectTestObjectMethodsThatTruncateMinusZeroTest::destroy,
        delete: |p0| unsafe {
            ObjectTestObjectMethodsThatTruncateMinusZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestObjectMethodsThatTruncateMinusZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestToUint32Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestToUint32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let pos_smi = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(42).base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let pos_res = Object::to_uint32_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), pos_smi).to_handle_checked();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_smi_object(pos_res.deref_3().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        572,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSmi(*pos_res)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"42.0".as_ptr(),
                c"Object::NumberValue(*pos_res)".as_ptr(),
                &42.0,
                &Object::number_value(pos_res.deref_3()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let neg_smi = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(-37).base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let neg_res = Object::to_uint32_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), neg_smi).to_handle_checked();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"4294967259.0".as_ptr(),
                c"Object::NumberValue(*neg_res)".as_ptr(),
                &4294967259.0,
                &Object::number_value(neg_res.deref_3()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        578,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let neg_str =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"-37".as_ptr(),
                AllocationType::Young,
            ));
        let str_res = Object::to_uint32_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), neg_str).to_handle_checked();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"4294967259.0".as_ptr(),
                c"Object::NumberValue(*str_res)".as_ptr(),
                &4294967259.0,
                &Object::number_value(str_res.deref_3()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        583,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_TEST_TO_UINT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_to_uint32_test_test_info() {
    *OBJECT_TEST_TO_UINT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestToUint32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                566,
            ),
            UniquePtrObjectTestToUint32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestToUint32Test>>(TestFactoryImplVtable::<
                    ObjectTestToUint32Test,
                >::new_object_test_to_uint32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestToUint32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const OBJECT_TEST_TO_UINT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestToUint32TestVtable {
            destroy: ObjectTestToUint32Test::destroy,
            delete: |p0| unsafe {
                ObjectTestToUint32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestToUint32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsArrowFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_arrow_function(kind), is_arrow_function(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsArrowFunction(kind) == IsArrowFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ARROW_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_arrow_function_test_test_info() {
    *OBJECT_TEST_IS_ARROW_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsArrowFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsArrowFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    604,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                604,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                604,
            ),
            UniquePtrObjectTestIsArrowFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsArrowFunctionTest>>(
                    TestFactoryImplVtable::<ObjectTestIsArrowFunctionTest>::new_object_test_is_arrow_function_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsArrowFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_ARROW_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestIsArrowFunctionTestVtable {
            destroy: ObjectTestIsArrowFunctionTest::destroy,
            delete: |p0| unsafe {
                ObjectTestIsArrowFunctionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestIsArrowFunctionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsAsyncGeneratorFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp =
                cmp_eq_impl_bool(function_kind_is_async_generator_function(kind), is_async_generator_function(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsAsyncGeneratorFunction(kind) == IsAsyncGeneratorFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_async_generator_function_test_test_info() {
    *OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsAsyncGeneratorFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsAsyncGeneratorFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    616,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                616,
            ),
            UniquePtrObjectTestIsAsyncGeneratorFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsAsyncGeneratorFunctionTest>>(TestFactoryImplVtable::<ObjectTestIsAsyncGeneratorFunctionTest>::new_object_test_is_async_generator_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsAsyncGeneratorFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_ASYNC_GENERATOR_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsAsyncGeneratorFunctionTestVtable {
        destroy: ObjectTestIsAsyncGeneratorFunctionTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsAsyncGeneratorFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsAsyncGeneratorFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsGeneratorFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_generator_function(kind), is_generator_function(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsGeneratorFunction(kind) == IsGeneratorFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_generator_function_test_test_info() {
    *OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsGeneratorFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsGeneratorFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    631,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                631,
            ),
            UniquePtrObjectTestIsGeneratorFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsGeneratorFunctionTest>>(TestFactoryImplVtable::<ObjectTestIsGeneratorFunctionTest>::new_object_test_is_generator_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsGeneratorFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_GENERATOR_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsGeneratorFunctionTestVtable {
        destroy: ObjectTestIsGeneratorFunctionTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsGeneratorFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsGeneratorFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsAsyncFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_async_function(kind), is_async_function(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsAsyncFunction(kind) == IsAsyncFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_async_function_test_test_info() {
    *OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsAsyncFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsAsyncFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    647,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                647,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                647,
            ),
            UniquePtrObjectTestIsAsyncFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsAsyncFunctionTest>>(
                    TestFactoryImplVtable::<ObjectTestIsAsyncFunctionTest>::new_object_test_is_async_function_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsAsyncFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_ASYNC_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestIsAsyncFunctionTestVtable {
            destroy: ObjectTestIsAsyncFunctionTest::destroy,
            delete: |p0| unsafe {
                ObjectTestIsAsyncFunctionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestIsAsyncFunctionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsConciseMethodTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_concise_method(kind), is_concise_method(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsConciseMethod(kind) == IsConciseMethod(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_CONCISE_METHOD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_concise_method_test_test_info() {
    *OBJECT_TEST_IS_CONCISE_METHOD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsConciseMethodTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsConciseMethod".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    668,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                668,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                668,
            ),
            UniquePtrObjectTestIsConciseMethodTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsConciseMethodTest>>(
                    TestFactoryImplVtable::<ObjectTestIsConciseMethodTest>::new_object_test_is_concise_method_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsConciseMethodTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_CONCISE_METHOD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestIsConciseMethodTestVtable {
            destroy: ObjectTestIsConciseMethodTest::destroy,
            delete: |p0| unsafe {
                ObjectTestIsConciseMethodTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestIsConciseMethodTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsAccessorFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_accessor_function(kind), is_accessor_function(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsAccessorFunction(kind) == IsAccessorFunction(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_accessor_function_test_test_info() {
    *OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsAccessorFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsAccessorFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    681,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                681,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                681,
            ),
            UniquePtrObjectTestIsAccessorFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsAccessorFunctionTest>>(TestFactoryImplVtable::<ObjectTestIsAccessorFunctionTest>::new_object_test_is_accessor_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsAccessorFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_ACCESSOR_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsAccessorFunctionTestVtable {
        destroy: ObjectTestIsAccessorFunctionTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsAccessorFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsAccessorFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsDefaultConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_default_constructor(kind), is_default_constructor(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsDefaultConstructor(kind) == IsDefaultConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_default_constructor_test_test_info() {
    *OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsDefaultConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsDefaultConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    692,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                692,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                692,
            ),
            UniquePtrObjectTestIsDefaultConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsDefaultConstructorTest>>(TestFactoryImplVtable::<ObjectTestIsDefaultConstructorTest>::new_object_test_is_default_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsDefaultConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_DEFAULT_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsDefaultConstructorTestVtable {
        destroy: ObjectTestIsDefaultConstructorTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsDefaultConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsDefaultConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsBaseConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_base_constructor(kind), is_base_constructor(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsBaseConstructor(kind) == IsBaseConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_base_constructor_test_test_info() {
    *OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsBaseConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsBaseConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    703,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                703,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                703,
            ),
            UniquePtrObjectTestIsBaseConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsBaseConstructorTest>>(
                    TestFactoryImplVtable::<ObjectTestIsBaseConstructorTest>::new_object_test_is_base_constructor_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsBaseConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_BASE_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsBaseConstructorTestVtable {
        destroy: ObjectTestIsBaseConstructorTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsBaseConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsBaseConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsDerivedConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_derived_constructor(kind), is_derived_constructor(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsDerivedConstructor(kind) == IsDerivedConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_derived_constructor_test_test_info() {
    *OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsDerivedConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsDerivedConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    714,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                714,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                714,
            ),
            UniquePtrObjectTestIsDerivedConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsDerivedConstructorTest>>(TestFactoryImplVtable::<ObjectTestIsDerivedConstructorTest>::new_object_test_is_derived_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsDerivedConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_DERIVED_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsDerivedConstructorTestVtable {
        destroy: ObjectTestIsDerivedConstructorTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsDerivedConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsDerivedConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsClassConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_class_constructor(kind), is_class_constructor(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsClassConstructor(kind) == IsClassConstructor(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_class_constructor_test_test_info() {
    *OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsClassConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsClassConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    727,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                727,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                727,
            ),
            UniquePtrObjectTestIsClassConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsClassConstructorTest>>(TestFactoryImplVtable::<ObjectTestIsClassConstructorTest>::new_object_test_is_class_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsClassConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_CLASS_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsClassConstructorTestVtable {
        destroy: ObjectTestIsClassConstructorTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsClassConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsClassConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsConstructableTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(function_kind_is_constructable(kind), is_constructable(kind));
            rt::check!(_cmp, v8_fatal, c"FunctionKindIsConstructable(kind) == IsConstructable(kind)");
        }
    }
}

pub static OBJECT_TEST_IS_CONSTRUCTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_constructable_test_test_info() {
    *OBJECT_TEST_IS_CONSTRUCTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsConstructableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsConstructable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    757,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                757,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                757,
            ),
            UniquePtrObjectTestIsConstructableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsConstructableTest>>(
                    TestFactoryImplVtable::<ObjectTestIsConstructableTest>::new_object_test_is_constructable_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsConstructableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_CONSTRUCTABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestIsConstructableTestVtable {
            destroy: ObjectTestIsConstructableTest::destroy,
            delete: |p0| unsafe {
                ObjectTestIsConstructableTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestIsConstructableTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn function_kind_is_function_without_prototype(kind: FunctionKind) -> bool {
    is_arrow_function(kind) || is_concise_method(kind) || is_accessor_function(kind)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestIsFunctionWithoutPrototypeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestIsFunctionWithoutPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..FunctionKind::LastFunctionKind as u32 {
            let kind = FunctionKind::function_kind(i as u8);
            let _cmp = cmp_eq_impl_bool(
                function_kind_is_function_without_prototype(kind),
                is_function_without_prototype(kind),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FunctionKindIsFunctionWithoutPrototype(kind) == IsFunctionWithoutPrototype(kind)"
            );
        }
    }
}

pub static OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_is_function_without_prototype_test_test_info() {
    *OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestIsFunctionWithoutPrototypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsFunctionWithoutPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    763,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                763,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                763,
            ),
            UniquePtrObjectTestIsFunctionWithoutPrototypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestIsFunctionWithoutPrototypeTest>>(TestFactoryImplVtable::<ObjectTestIsFunctionWithoutPrototypeTest>::new_object_test_is_function_without_prototype_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestIsFunctionWithoutPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_IS_FUNCTION_WITHOUT_PROTOTYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestIsFunctionWithoutPrototypeTestVtable {
        destroy: ObjectTestIsFunctionWithoutPrototypeTest::destroy,
        delete: |p0| unsafe {
            ObjectTestIsFunctionWithoutPrototypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestIsFunctionWithoutPrototypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestConstructorInstanceTypesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestConstructorInstanceTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context =
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
        for i in 0..ContextField::NATIVE_CONTEXT_SLOTS as i32 {
            let value = Context::get_no_cell(context.arrow().arrow().arrow() as *mut Context, i);
            if !is_js_function(value) {
                continue;
            }
            let instance_type = Map::instance_type(
                HeapObject::map(
                    cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(value).arrow() as *const HeapObject
                )
                .arrow(),
            );
            match i {
                45 /* ARRAY_FUNCTION_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == JS_ARRAY_CONSTRUCTOR_TYPE");
                }
                181 /* REGEXP_FUNCTION_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == JS_REG_EXP_CONSTRUCTOR_TYPE");
                }
                271 /* PROMISE_FUNCTION_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == JS_PROMISE_CONSTRUCTOR_TYPE");
                }
                14 /* UINT8_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                15 /* INT8_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                16 /* UINT16_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                17 /* INT16_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                18 /* UINT32_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                19 /* INT32_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                20 /* BIGUINT64_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                21 /* BIGINT64_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                22 /* UINT8_CLAMPED_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                23 /* FLOAT32_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                24 /* FLOAT64_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                25 /* FLOAT16_ARRAY_FUN_INDEX */ => {
                    let _cmp = cmp_eq_impl(instance_type, instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, v8_fatal, c"instance_type == FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                _ => {
                    // All the other functions must have the default instance type.
                    check!(instance_type::is_js_function(instance_type), c"InstanceTypeChecker::IsJSFunction(instance_type)");
                }
            }
        }
    }
}

pub static OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_constructor_instance_types_test_test_info() {
    *OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestConstructorInstanceTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstructorInstanceTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    767,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                767,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                767,
            ),
            UniquePtrObjectTestConstructorInstanceTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestConstructorInstanceTypesTest>>(TestFactoryImplVtable::<ObjectTestConstructorInstanceTypesTest>::new_object_test_constructor_instance_types_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestConstructorInstanceTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_CONSTRUCTOR_INSTANCE_TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestConstructorInstanceTypesTestVtable {
        destroy: ObjectTestConstructorInstanceTypesTest::destroy,
        delete: |p0| unsafe {
            ObjectTestConstructorInstanceTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestConstructorInstanceTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestAddDataPropertyNameCollisionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestAddDataPropertyNameCollisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let key = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<11>(
            factory,
            rt::literal(b"key_string\0"),
            AllocationType::Young,
        ));
        let value1 = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(0).base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let value2 = DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"corrupt".as_ptr(),
            AllocationType::Young,
        ));
        rt::local!(outer_it = LookupIterator::construct_with_lookup_start_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object), DirectHandle::<Name>::from_direct_handle(key), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object), LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR));
        {
            rt::local!(inner_it = LookupIterator::construct_with_lookup_start_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object), DirectHandle::<Name>::from_direct_handle(key), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object), LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR));
            check!(Object::add_data_property(inner_it, value1, NONE, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), c"Object::AddDataProperty(&inner_it, value1, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"Object::AddDataProperty(&outer_it, value2, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/objects/object-unittest.cc".as_ptr(), 832, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::add_data_property(
                                    outer_it,
                                    value2,
                                    NONE,
                                    just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
                                    StoreOrigin::Named,
                                    EnforceDefineSemantics::Set,
                                )
                                .is_just();
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        832,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_add_data_property_name_collision_test_test_info() {
    *OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestAddDataPropertyNameCollisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddDataPropertyNameCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                805,
            ),
            UniquePtrObjectTestAddDataPropertyNameCollisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestAddDataPropertyNameCollisionTest>>(TestFactoryImplVtable::<ObjectTestAddDataPropertyNameCollisionTest>::new_object_test_add_data_property_name_collision_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestAddDataPropertyNameCollisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestAddDataPropertyNameCollisionTestVtable {
        destroy: ObjectTestAddDataPropertyNameCollisionTest::destroy,
        delete: |p0| unsafe {
            ObjectTestAddDataPropertyNameCollisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestAddDataPropertyNameCollisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        // Create two identical maps
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"a = {'regular_prop':5};b = {'regular_prop':5};".as_ptr(),
        );
        let a = DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
            Utils::open_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                &mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                        Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        )),
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"a".as_ptr(),
                    )),
                ),
            )) as *const Data),
        ));
        let b = DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
            Utils::open_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
                &mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                        Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        )),
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"b".as_ptr(),
                    )),
                ),
            )) as *const Data),
        ));
        check!(
            HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).base.base.eq(HeapObject::map(
                b.arrow().arrow().arrow() as *const HeapObject
            )
            .base
            .base),
            c"a->map() == b->map()"
        );
        let key = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<15>(
            factory,
            rt::literal(b"corrupted_prop\0"),
            AllocationType::Young,
        ));
        let value = DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"corrupt".as_ptr(),
            AllocationType::Young,
        ));
        rt::local!(it = LookupIterator::construct_with_lookup_start_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(a), DirectHandle::<Name>::from_direct_handle(key), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(a), LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR));
        // Transition `a`'s map to deprecated
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"a.corrupted_prop = 1;b.regular_prop = 5.5;".as_ptr(),
        );
        check!(
            Map::is_deprecated(HeapObject::map(a.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"a->map()->is_deprecated()"
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"Object::AddDataProperty(&it, value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/objects/object-unittest.cc".as_ptr(), 869, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::add_data_property(
                                    it,
                                    value,
                                    NONE,
                                    just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
                                    StoreOrigin::Named,
                                    EnforceDefineSemantics::Set,
                                )
                                .is_just();
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        869,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
            break;
        }
    }
}

pub static OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_add_data_property_name_collision_deprecated_map_test_test_info() {
    *OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestAddDataPropertyNameCollisionDeprecatedMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddDataPropertyNameCollisionDeprecatedMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    835,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                835,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                835,
            ),
            UniquePtrObjectTestAddDataPropertyNameCollisionDeprecatedMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest>>(TestFactoryImplVtable::<ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest>::new_object_test_add_data_property_name_collision_deprecated_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_ADD_DATA_PROPERTY_NAME_COLLISION_DEPRECATED_MAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestAddDataPropertyNameCollisionDeprecatedMapTestVtable {
        destroy: ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest::destroy,
        delete: |p0| unsafe {
            ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestAddDataPropertyNameCollisionDeprecatedMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn v8_str(isolate: *mut Isolate, str_: *const i8) -> DirectHandle<String> {
    DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        str_,
        AllocationType::Young,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestLookupIteratorWithStringLookupStartObjectTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestLookupIteratorWithStringLookupStartObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Factory* factory = i_isolate()->factory();
        let ii = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let str_ = v8_str(ii, c"some boom".as_ptr());
        let length_str = v8_str(ii, c"length".as_ptr());
        // Various "abc".blah like lookups.
        rt::check!(
            !{
                rt::local!(t, LookupIterator);
                LookupIterator::construct(
                    t,
                    ii,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle(str_),
                    DirectHandle::<Name>::from_direct_handle(v8_str(ii, c"abc".as_ptr())),
                    LookupIteratorConfiguration::DEFAULT,
                );
                !!LookupIterator::is_found(t)
            },
            v8_fatal,
            c"!LookupIterator(ii, str, v8_str(ii, \"abc\")).IsFound()"
        );
        rt::check!(
            !{
                rt::local!(t, LookupIterator);
                LookupIterator::construct(
                    t,
                    ii,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle(str_),
                    DirectHandle::<Name>::from_direct_handle(v8_str(ii, c"-10".as_ptr())),
                    LookupIteratorConfiguration::DEFAULT,
                );
                !!LookupIterator::is_found(t)
            },
            v8_fatal,
            c"!LookupIterator(ii, str, v8_str(ii, \"-10\")).IsFound()"
        );
        {
            // Various operations with "abc".length.
            rt::local!(
                it = LookupIterator::construct(
                    ii,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle(str_),
                    DirectHandle::<Name>::from_direct_handle(length_str),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            check!(LookupIterator::is_found(it), c"it.IsFound()");
            check_eq!(
                9,
                Smi::to_int(Object::get_property(it, false).to_handle_checked().deref_object()),
                c"9 == Smi::ToInt(*Object::GetProperty(&it).ToHandleChecked())"
            );
            // Try to set property using both throwing and non-throwing modes.
            check_eq_4!(false, Maybe::<bool>::from_just_mut(&mut Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            check!(Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            Isolate::clear_exception(ii);
        }
        {
            // Various operations with other named properties.
            rt::local!(
                it = LookupIterator::construct(
                    ii,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle(str_),
                    DirectHandle::<Name>::from_direct_handle(v8_str(ii, c"blah".as_ptr())),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            check!(!LookupIterator::is_found(it), c"!it.IsFound()");
            check!(
                is_undefined_object(Object::get_property(it, false).to_handle_checked().deref_object()),
                c"IsUndefined(*Object::GetProperty(&it).ToHandleChecked())"
            );
            // Try to set property using both throwing and non-throwing modes.
            check_eq_4!(false, Maybe::<bool>::from_just_mut(&mut Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            check!(Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            Isolate::clear_exception(ii);
        }
        {
            // Various operations with indexed properties.
            rt::local!(
                it = LookupIterator::construct_with_index(
                    ii,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle(str_),
                    1,
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            check!(LookupIterator::is_found(it), c"it.IsFound()");
            check!(
                String::equals(
                    v8_str(ii, c"o".as_ptr()).arrow().arrow().arrow(),
                    cast::<TaggedObject, Tagged<String>, String, Object>(
                        Object::get_property(it, false).to_handle_checked().deref_object()
                    )
                ),
                c"v8_str(ii, \"o\")->Equals( Cast<String>(*Object::GetProperty(&it).ToHandleChecked()))"
            );
            // Try to set property using both throwing and non-throwing modes.
            check_eq_4!(false, Maybe::<bool>::from_just_mut(&mut Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            check!(Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            Isolate::clear_exception(ii);
        }
        let mut i: usize = 0;
        while i < rt::len(NON_EXISTENT_INDICES.p()) {
            {
                // Various operations with indexed properties.
                rt::local!(
                    it = LookupIterator::construct_with_index(
                        ii,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle(str_),
                        *(NON_EXISTENT_INDICES.p() as *const i32).add(i) as usize,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                check!(!LookupIterator::is_found(it), c"!it.IsFound()");
                check!(
                    is_undefined_object(Object::get_property(it, false).to_handle_checked().deref_object()),
                    c"IsUndefined(*Object::GetProperty(&it).ToHandleChecked())"
                );
                // Try to set property using both throwing and non-throwing modes.
                check_eq_4!(false, Maybe::<bool>::from_just_mut(&mut Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
                check!(Object::set_property(it, DirectHandle::<Object>::from_direct_handle(v8_str(ii, c"15".as_ptr())), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)).is_nothing(), c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
                Isolate::clear_exception(ii);
            }
            i += 1;
        }
    }
}

pub static OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_test_lookup_iterator_with_string_lookup_start_object_test_test_info() {
    *OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestLookupIteratorWithStringLookupStartObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupIteratorWithStringLookupStartObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    880,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                880,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                880,
            ),
            UniquePtrObjectTestLookupIteratorWithStringLookupStartObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestLookupIteratorWithStringLookupStartObjectTest>>(TestFactoryImplVtable::<ObjectTestLookupIteratorWithStringLookupStartObjectTest>::new_object_test_lookup_iterator_with_string_lookup_start_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static NON_EXISTENT_INDICES: rt::Const<[i32; 2]> = rt::Const::new([153, (String::MAX_LENGTH + 1) as i32]);

impl ObjectTestLookupIteratorWithStringLookupStartObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_LOOKUP_ITERATOR_WITH_STRING_LOOKUP_START_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestLookupIteratorWithStringLookupStartObjectTestVtable {
        destroy: ObjectTestLookupIteratorWithStringLookupStartObjectTest::destroy,
        delete: |p0| unsafe {
            ObjectTestLookupIteratorWithStringLookupStartObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestLookupIteratorWithStringLookupStartObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestJSObjectCopyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestJSObjectCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let constructor =
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
        let obj = Factory::new_js_object(
            factory,
            constructor,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let first = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"first".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ));
        let second = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"second".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ));
        let one = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let two = DirectHandle::<Smi>::with_object_smi(Smi::from_int(2), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        Object::set_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), DirectHandle::<Name>::from_direct_handle(first), DirectHandle::<Object>::from_direct_handle_smi(one), StoreOrigin::MaybeKeyed, nothing_should_throw()).check();
        Object::set_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), DirectHandle::<Name>::from_direct_handle(second), DirectHandle::<Object>::from_direct_handle_smi(two), StoreOrigin::MaybeKeyed, nothing_should_throw()).check();
        Object::set_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), 0, DirectHandle::<Object>::from_direct_handle(first), ShouldThrow::DontThrow).check();
        Object::set_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), 1, DirectHandle::<Object>::from_direct_handle(second), ShouldThrow::DontThrow).check();
        // Make the clone.
        let clone = DirectHandle::<JSObject>::from_handle(Factory::copy_js_object(
            factory,
            DirectHandle::<JSObject>::from_handle(obj),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(clone.is_identical_to::<JSObject>(obj)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        992,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"clone.is_identical_to(obj)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut value1 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), 0).to_handle_checked());
        let mut value2 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), 0).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        998,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        value1 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), 1).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), 1).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1001,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        value1 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), DirectHandle::<Name>::from_direct_handle(first)).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), DirectHandle::<Name>::from_direct_handle(first)).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1005,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        value1 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), DirectHandle::<Name>::from_direct_handle(second)).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), DirectHandle::<Name>::from_direct_handle(second)).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1008,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Flip the values on the clone.
        Object::set_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), DirectHandle::<Name>::from_direct_handle(first), DirectHandle::<Object>::from_direct_handle_smi(two), StoreOrigin::MaybeKeyed, nothing_should_throw()).check();
        Object::set_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), DirectHandle::<Name>::from_direct_handle(second), DirectHandle::<Object>::from_direct_handle_smi(one), StoreOrigin::MaybeKeyed, nothing_should_throw()).check();
        Object::set_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), 0, DirectHandle::<Object>::from_direct_handle(second), ShouldThrow::DontThrow).check();
        Object::set_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), 1, DirectHandle::<Object>::from_direct_handle(first), ShouldThrow::DontThrow).check();
        value1 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), 1).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), 0).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1021,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        value1 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), 0).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), 1).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1024,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        value1 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), DirectHandle::<Name>::from_direct_handle(second)).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), DirectHandle::<Name>::from_direct_handle(first)).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1028,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        value1 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(obj), DirectHandle::<Name>::from_direct_handle(first)).to_handle_checked());
        value2 = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(clone), DirectHandle::<Name>::from_direct_handle(second)).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.deref_object(),
                &value2.deref_object(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1031,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_TEST_JS_OBJECT_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_test_js_object_copy_test_test_info() {
    *OBJECT_TEST_JS_OBJECT_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestJSObjectCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSObjectCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    971,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                971,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                971,
            ),
            UniquePtrObjectTestJSObjectCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestJSObjectCopyTest>>(
                    TestFactoryImplVtable::<ObjectTestJSObjectCopyTest>::new_object_test_js_object_copy_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestJSObjectCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_JS_OBJECT_COPY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: ObjectTestJSObjectCopyTestVtable {
            destroy: ObjectTestJSObjectCopyTest::destroy,
            delete: |p0| unsafe {
                ObjectTestJSObjectCopyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ObjectTestJSObjectCopyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(save_flags = SaveFlags::construct());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).correctness_fuzzer_suppressions, true);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"RunJS(\"1n << (1n << 30n)\")".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Fatal error with no security impact:\n# Aborting on invalid BigInt length".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1041,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::run_js(
                                    this as *mut WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                    c"1n << (1n << 30n)".as_ptr(),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1041,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_object_test_correctness_fuzzer_suppressions_fatal_no_security_impact_test_test_info() {
    *OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CorrectnessFuzzerSuppressionsFatalNoSecurityImpact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1034,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                1034,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                1034,
            ),
            UniquePtrObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest>>(TestFactoryImplVtable::<ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest>::new_object_test_correctness_fuzzer_suppressions_fatal_no_security_impact_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const OBJECT_TEST_CORRECTNESS_FUZZER_SUPPRESSIONS_FATAL_NO_SECURITY_IMPACT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTestVtable {
        destroy: ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest::destroy,
        delete: |p0| unsafe {
            ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectTestCorrectnessFuzzerSuppressionsFatalNoSecurityImpactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
