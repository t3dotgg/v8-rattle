// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/object-unittest.cc

use crate::instance_types;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4c93_44c93, __Cr_unique_ptr_940a_8940a, __Cr_unique_ptr_a417_aa417, __Cr_unique_ptr_dfdd_8dfdd,
    make_unique_T_712, unique_ptr_0971, unique_ptr_0c5c, unique_ptr_22aa, unique_ptr_3178, unique_ptr_4674,
    unique_ptr_4e29, unique_ptr_4f05, unique_ptr_6005, unique_ptr_6225, unique_ptr_66c4, unique_ptr_6826,
    unique_ptr_6b2c, unique_ptr_6f63, unique_ptr_76f1, unique_ptr_787f, unique_ptr_7ea0, unique_ptr_888f,
    unique_ptr_96f0, unique_ptr_DeathTest, unique_ptr_ab88, unique_ptr_c7da, unique_ptr_cd91, unique_ptr_e00a,
    unique_ptr_e575, unique_ptr_ee34, unique_ptr_f4d7, unique_ptr_fb0b, unique_ptr_fcb5, unique_ptr_ffe4,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitField_bool_11_1;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_74a09,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_eb435, base_CmpEQImpl_T_T_424_f628d,
    base_CmpEQImpl_i32_T_443_64a3b, base_CmpNEImpl_T_T_425_42c5b,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    ShouldThrow, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kThrowOnError, new_js_object_type,
    store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, indirect_handle_Isolate_ptr, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, Context_Field, NativeContext};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{Dictionary, NumberDictionary, NumberDictionaryShape};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    FunctionKind, IsAccessorFunction, IsArrowFunction, IsAsyncFunction, IsAsyncGeneratorFunction, IsBaseConstructor,
    IsClassConstructor, IsConciseMethod, IsConstructable, IsDefaultConstructor, IsDerivedConstructor,
    IsFunctionWithoutPrototype, IsGeneratorFunction, function_kind,
};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSFunction};
use crate::src::objects::instance_type::{InstanceType, IsJSFunction_InstanceType, kIsNotStringMask, kStringTag};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object, IsZero};
use crate::src::objects::objects::{IsMinusZero, Object, enforce_define_semantics};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_details::{NONE, PropertyDetails, kInvalidEnumCacheSentinel, property_cell_type};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::test_::shared::copies::src::base::logging::CmpNEImpl_0ad5;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_InstanceType_InstanceType, CmpHelperLE_i32_i32, CmpHelperLT_i32_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, GetTypeId_TestWithNativeContext, internal_GetTypeId_TestWithIsolate_417_06a64,
};
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithContext, SuiteApiResolver_TestWithIsolate,
    TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub unsafe fn IsInStringInstanceTypeList(instance_type: InstanceType) -> bool {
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
                CmpHelperLE_InstanceType_InstanceType(
                    &raw mut gtest_ar,
                    c"InstanceType::FIRST_NONSTRING_TYPE".as_ptr(),
                    c"instance_type".as_ptr(),
                    &instance_types::FIRST_NONSTRING_TYPE,
                    &raw const instance_type,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            35,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            false
        }
    }
}

pub unsafe fn CheckOneInstanceType(instance_type: InstanceType) {
    if IsInStringInstanceTypeList(instance_type) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((instance_type as u32 & kIsNotStringMask) == kStringTag),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<33>(
                            t_1.live(),
                            c"Failing IsString mask check for ".as_ptr() as *const [i8; 33],
                        ),
                        instance_type,
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(instance_type & kIsNotStringMask) == kStringTag".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    } else {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((instance_type as u32 & kIsNotStringMask) == kStringTag),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<34>(
                            t_5.live(),
                            c"Failing !IsString mask check for ".as_ptr() as *const [i8; 34],
                        ),
                        instance_type,
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(instance_type & kIsNotStringMask) == kStringTag".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_InstanceTypeList_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_InstanceTypeList_Test_vtable {
    pub destroy: unsafe fn(*mut Object_InstanceTypeList_Test),
    pub delete: unsafe fn(*mut Object_InstanceTypeList_Test),
    pub SetUp: unsafe fn(*mut Object_InstanceTypeList_Test),
    pub TearDown: unsafe fn(*mut Object_InstanceTypeList_Test),
    pub TestBody: unsafe fn(*mut Object_InstanceTypeList_Test),
    pub Setup: unsafe fn(*mut Object_InstanceTypeList_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Object_InstanceTypeList_Test_VTABLE: rt::Const<(rt::VTable<Object_InstanceTypeList_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Object_InstanceTypeList_Test_vtable {
            destroy: Object_InstanceTypeList_Test::dtor,
            delete: |p0| unsafe {
                Object_InstanceTypeList_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Object_InstanceTypeList_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Object_InstanceTypeList_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Object_InstanceTypeList_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckOneInstanceType(instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SEQ_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::CONS_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SLICED_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::THIN_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SEQ_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::CONS_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SLICED_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::THIN_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE);
        CheckOneInstanceType(instance_types::SYMBOL_TYPE);
        CheckOneInstanceType(instance_types::BIG_INT_BASE_TYPE);
        CheckOneInstanceType(instance_types::HEAP_NUMBER_TYPE);
        CheckOneInstanceType(instance_types::ODDBALL_TYPE);
        CheckOneInstanceType(instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE);
        CheckOneInstanceType(instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE);
        CheckOneInstanceType(instance_types::ASYNC_RESUME_TASK_TYPE);
        CheckOneInstanceType(instance_types::CALLABLE_TASK_TYPE);
        CheckOneInstanceType(instance_types::CALLBACK_TASK_TYPE);
        CheckOneInstanceType(instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE);
        CheckOneInstanceType(instance_types::LOAD_HANDLER_TYPE);
        CheckOneInstanceType(instance_types::STORE_HANDLER_TYPE);
        CheckOneInstanceType(instance_types::ACCESS_CHECK_INFO_TYPE);
        CheckOneInstanceType(instance_types::ACCESSOR_PAIR_TYPE);
        CheckOneInstanceType(instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE);
        CheckOneInstanceType(instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE);
        CheckOneInstanceType(instance_types::ASYNC_GENERATOR_REQUEST_TYPE);
        CheckOneInstanceType(instance_types::BREAK_POINT_TYPE);
        CheckOneInstanceType(instance_types::BREAK_POINT_INFO_TYPE);
        CheckOneInstanceType(instance_types::BYTECODE_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::CALL_SITE_INFO_TYPE);
        CheckOneInstanceType(instance_types::CLASS_BOILERPLATE_TYPE);
        CheckOneInstanceType(instance_types::CLASS_POSITIONS_TYPE);
        CheckOneInstanceType(instance_types::CODE_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE);
        CheckOneInstanceType(instance_types::ENUM_CACHE_TYPE);
        CheckOneInstanceType(instance_types::ERROR_STACK_DATA_TYPE);
        CheckOneInstanceType(instance_types::FEEDBACK_CELL_TYPE);
        CheckOneInstanceType(instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE);
        CheckOneInstanceType(instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE);
        CheckOneInstanceType(instance_types::MODULE_REQUEST_TYPE);
        CheckOneInstanceType(instance_types::PROMISE_CAPABILITY_TYPE);
        CheckOneInstanceType(instance_types::PROMISE_REACTION_TYPE);
        CheckOneInstanceType(instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::PROTOTYPE_INFO_TYPE);
        CheckOneInstanceType(instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE);
        CheckOneInstanceType(instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE);
        CheckOneInstanceType(instance_types::REG_EXP_DATA_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::SCRIPT_TYPE);
        CheckOneInstanceType(instance_types::SCRIPT_OR_MODULE_TYPE);
        CheckOneInstanceType(instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE);
        CheckOneInstanceType(instance_types::STACK_FRAME_INFO_TYPE);
        CheckOneInstanceType(instance_types::STACK_TRACE_INFO_TYPE);
        CheckOneInstanceType(instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE);
        CheckOneInstanceType(instance_types::TUPLE2_TYPE);
        CheckOneInstanceType(instance_types::WASM_EXCEPTION_TAG_TYPE);
        CheckOneInstanceType(instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE);
        CheckOneInstanceType(instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE);
        CheckOneInstanceType(instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE);
        CheckOneInstanceType(instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE);
        CheckOneInstanceType(instance_types::REG_EXP_DATA_TYPE);
        CheckOneInstanceType(instance_types::ATOM_REG_EXP_DATA_TYPE);
        CheckOneInstanceType(instance_types::IR_REG_EXP_DATA_TYPE);
        CheckOneInstanceType(instance_types::WASM_FUNCTION_DATA_TYPE);
        CheckOneInstanceType(instance_types::WASM_CAPI_FUNCTION_DATA_TYPE);
        CheckOneInstanceType(instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE);
        CheckOneInstanceType(instance_types::BYTECODE_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::CODE_TYPE);
        CheckOneInstanceType(instance_types::DEBUG_INFO_TYPE);
        CheckOneInstanceType(instance_types::INTERPRETER_DATA_TYPE);
        CheckOneInstanceType(instance_types::WASM_DISPATCH_TABLE_TYPE);
        CheckOneInstanceType(instance_types::WASM_INTERNAL_FUNCTION_TYPE);
        CheckOneInstanceType(instance_types::WASM_SUSPENDER_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE);
        CheckOneInstanceType(instance_types::PROTECTED_FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::TRUSTED_BYTE_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::TRUSTED_FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::INSTRUCTION_STREAM_TYPE);
        CheckOneInstanceType(instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::TRUSTED_FOREIGN_TYPE);
        CheckOneInstanceType(instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE);
        CheckOneInstanceType(instance_types::WASM_IMPORT_DATA_TYPE);
        CheckOneInstanceType(instance_types::MAP_TYPE);
        CheckOneInstanceType(instance_types::WASM_CUSTOM_MAP_TYPE);
        CheckOneInstanceType(instance_types::FOREIGN_TYPE);
        CheckOneInstanceType(instance_types::FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::HASH_TABLE_TYPE);
        CheckOneInstanceType(instance_types::EPHEMERON_HASH_TABLE_TYPE);
        CheckOneInstanceType(instance_types::GLOBAL_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::NAME_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE);
        CheckOneInstanceType(instance_types::NUMBER_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::REGISTERED_SYMBOL_TABLE_TYPE);
        CheckOneInstanceType(instance_types::SIMPLE_NAME_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::ORDERED_HASH_MAP_TYPE);
        CheckOneInstanceType(instance_types::ORDERED_HASH_SET_TYPE);
        CheckOneInstanceType(instance_types::ORDERED_NAME_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::WEAK_FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::TRANSITION_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::BYTE_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::FIXED_DOUBLE_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE);
        CheckOneInstanceType(instance_types::REG_EXP_MATCH_INFO_TYPE);
        CheckOneInstanceType(instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE);
        CheckOneInstanceType(instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::AWAIT_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::BLOCK_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::CATCH_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::DEBUG_EVALUATE_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::EVAL_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::FUNCTION_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::MODULE_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::NATIVE_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::SCRIPT_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::WITH_CONTEXT_TYPE);
        CheckOneInstanceType(instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOFAN_BITSET_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOFAN_RANGE_TYPE_TYPE);
        CheckOneInstanceType(instance_types::TURBOFAN_UNION_TYPE_TYPE);
        CheckOneInstanceType(instance_types::SMALL_ORDERED_HASH_MAP_TYPE);
        CheckOneInstanceType(instance_types::SMALL_ORDERED_HASH_SET_TYPE);
        CheckOneInstanceType(instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::FUNCTION_TEMPLATE_INFO_TYPE);
        CheckOneInstanceType(instance_types::OBJECT_TEMPLATE_INFO_TYPE);
        CheckOneInstanceType(instance_types::DICTIONARY_TEMPLATE_INFO_TYPE);
        CheckOneInstanceType(instance_types::SOURCE_TEXT_MODULE_TYPE);
        CheckOneInstanceType(instance_types::SYNTHETIC_MODULE_TYPE);
        CheckOneInstanceType(instance_types::ACCESSOR_INFO_TYPE);
        CheckOneInstanceType(instance_types::ALLOCATION_SITE_TYPE);
        CheckOneInstanceType(instance_types::ARRAY_LIST_TYPE);
        CheckOneInstanceType(instance_types::CELL_TYPE);
        CheckOneInstanceType(instance_types::CONTEXT_CELL_TYPE);
        CheckOneInstanceType(instance_types::COVERAGE_INFO_TYPE);
        CheckOneInstanceType(instance_types::CPP_GCMANAGED_BASE_TYPE);
        CheckOneInstanceType(instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::DESCRIPTOR_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::DOUBLE_STRING_CACHE_TYPE);
        CheckOneInstanceType(instance_types::EMBEDDER_DATA_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::FEEDBACK_METADATA_TYPE);
        CheckOneInstanceType(instance_types::FEEDBACK_VECTOR_TYPE);
        CheckOneInstanceType(instance_types::FILLER_TYPE);
        CheckOneInstanceType(instance_types::FREE_SPACE_TYPE);
        CheckOneInstanceType(instance_types::HASH_SEED_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::HOLE_TYPE);
        CheckOneInstanceType(instance_types::INTERCEPTOR_INFO_TYPE);
        CheckOneInstanceType(instance_types::MEGA_DOM_HANDLER_TYPE);
        CheckOneInstanceType(instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE);
        CheckOneInstanceType(instance_types::PREPARSE_DATA_TYPE);
        CheckOneInstanceType(instance_types::PROPERTY_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::PROPERTY_CELL_TYPE);
        CheckOneInstanceType(instance_types::SCOPE_INFO_TYPE);
        CheckOneInstanceType(instance_types::SCRIPT_CONTEXT_TABLE_TYPE);
        CheckOneInstanceType(instance_types::SHARED_FUNCTION_INFO_TYPE);
        CheckOneInstanceType(instance_types::SORT_STATE_TYPE);
        CheckOneInstanceType(instance_types::SWISS_NAME_DICTIONARY_TYPE);
        CheckOneInstanceType(instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE);
        CheckOneInstanceType(instance_types::WASM_CONTINUATION_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_FAST_API_CALL_DATA_TYPE);
        CheckOneInstanceType(instance_types::WASM_FUNC_REF_TYPE);
        CheckOneInstanceType(instance_types::WASM_NULL_TYPE);
        CheckOneInstanceType(instance_types::WASM_RESUME_DATA_TYPE);
        CheckOneInstanceType(instance_types::WASM_STACK_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_STRING_VIEW_ITER_TYPE);
        CheckOneInstanceType(instance_types::WASM_TYPE_INFO_TYPE);
        CheckOneInstanceType(instance_types::WEAK_ARRAY_LIST_TYPE);
        CheckOneInstanceType(instance_types::WEAK_CELL_TYPE);
        CheckOneInstanceType(instance_types::WASM_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::WASM_STRUCT_TYPE);
        CheckOneInstanceType(instance_types::JS_PROXY_TYPE);
        CheckOneInstanceType(instance_types::JS_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_MODULE_NAMESPACE_TYPE);
        CheckOneInstanceType(instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE);
        CheckOneInstanceType(instance_types::JS_GLOBAL_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_GLOBAL_PROXY_TYPE);
        CheckOneInstanceType(instance_types::JS_SPECIAL_API_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_PRIMITIVE_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::JS_API_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_DATA_VIEW_TYPE);
        CheckOneInstanceType(instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE);
        CheckOneInstanceType(instance_types::JS_TYPED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::JS_DETACHED_TYPED_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::JS_ARRAY_BUFFER_TYPE);
        CheckOneInstanceType(instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::JS_CLASS_CONSTRUCTOR_TYPE);
        CheckOneInstanceType(instance_types::JS_BOUND_FUNCTION_TYPE);
        CheckOneInstanceType(instance_types::JS_WRAPPED_FUNCTION_TYPE);
        CheckOneInstanceType(instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_OBJECT_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_PROMISE_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_REG_EXP_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_SET_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_DROP_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_FILTER_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_MAP_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_TAKE_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_ZIP_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE);
        CheckOneInstanceType(instance_types::JS_MAP_KEY_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_MAP_VALUE_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_SET_VALUE_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_DISPOSABLE_STACK_BASE_TYPE);
        CheckOneInstanceType(instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE);
        CheckOneInstanceType(instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE);
        CheckOneInstanceType(instance_types::JS_GENERATOR_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_MAP_TYPE);
        CheckOneInstanceType(instance_types::JS_SET_TYPE);
        CheckOneInstanceType(instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE);
        CheckOneInstanceType(instance_types::JS_PROMISE_TYPE);
        CheckOneInstanceType(instance_types::JS_WEAK_MAP_TYPE);
        CheckOneInstanceType(instance_types::JS_WEAK_SET_TYPE);
        CheckOneInstanceType(instance_types::JS_ARGUMENTS_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_ARRAY_TYPE);
        CheckOneInstanceType(instance_types::JS_ARRAY_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_COLLATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_DATE_TYPE);
        CheckOneInstanceType(instance_types::JS_DATE_TIME_FORMAT_TYPE);
        CheckOneInstanceType(instance_types::JS_DISPLAY_NAMES_TYPE);
        CheckOneInstanceType(instance_types::JS_DURATION_FORMAT_TYPE);
        CheckOneInstanceType(instance_types::JS_ERROR_TYPE);
        CheckOneInstanceType(instance_types::JS_EXTERNAL_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_FINALIZATION_REGISTRY_TYPE);
        CheckOneInstanceType(instance_types::JS_LIST_FORMAT_TYPE);
        CheckOneInstanceType(instance_types::JS_LOCALE_TYPE);
        CheckOneInstanceType(instance_types::JS_MESSAGE_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::JS_NUMBER_FORMAT_TYPE);
        CheckOneInstanceType(instance_types::JS_PLURAL_RULES_TYPE);
        CheckOneInstanceType(instance_types::JS_RAW_JSON_TYPE);
        CheckOneInstanceType(instance_types::JS_REG_EXP_TYPE);
        CheckOneInstanceType(instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_RELATIVE_TIME_FORMAT_TYPE);
        CheckOneInstanceType(instance_types::JS_SEGMENT_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_SEGMENTER_TYPE);
        CheckOneInstanceType(instance_types::JS_SEGMENTS_TYPE);
        CheckOneInstanceType(instance_types::JS_SHADOW_REALM_TYPE);
        CheckOneInstanceType(instance_types::JS_STRING_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_DURATION_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_INSTANT_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE);
        CheckOneInstanceType(instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE);
        CheckOneInstanceType(instance_types::JS_V8_BREAK_ITERATOR_TYPE);
        CheckOneInstanceType(instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::JS_WEAK_REF_TYPE);
        CheckOneInstanceType(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE);
        CheckOneInstanceType(instance_types::WASM_EXCEPTION_PACKAGE_TYPE);
        CheckOneInstanceType(instance_types::WASM_GLOBAL_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_INSTANCE_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_MEMORY_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_MODULE_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_SUSPENDING_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_TABLE_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_TAG_OBJECT_TYPE);
        CheckOneInstanceType(instance_types::WASM_VALUE_OBJECT_TYPE);
    }
}

pub static Object_InstanceTypeList_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Object_InstanceTypeList_Test_test_info_() {
    *Object_InstanceTypeList_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4674);
        string::ctor_0(t_1.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstanceTypeList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_4674::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Object_InstanceTypeList_Test>>(TestFactoryImpl::<
                    Object_InstanceTypeList_Test,
                >::internal_new_4a5af(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Object_InstanceTypeList_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_InstanceTypeListOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_InstanceTypeListOrder_Test_vtable {
    pub destroy: unsafe fn(*mut Object_InstanceTypeListOrder_Test),
    pub delete: unsafe fn(*mut Object_InstanceTypeListOrder_Test),
    pub SetUp: unsafe fn(*mut Object_InstanceTypeListOrder_Test),
    pub TearDown: unsafe fn(*mut Object_InstanceTypeListOrder_Test),
    pub TestBody: unsafe fn(*mut Object_InstanceTypeListOrder_Test),
    pub Setup: unsafe fn(*mut Object_InstanceTypeListOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Object_InstanceTypeListOrder_Test_VTABLE: rt::Const<
    (rt::VTable<Object_InstanceTypeListOrder_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Object_InstanceTypeListOrder_Test_vtable {
        destroy: Object_InstanceTypeListOrder_Test::dtor,
        delete: |p0| unsafe {
            Object_InstanceTypeListOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Object_InstanceTypeListOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Object_InstanceTypeListOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Object_InstanceTypeListOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut current: i32 = 0;
        let mut prev: i32 = -1;
        let mut current_type = current as InstanceType;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_InstanceType_InstanceType(
                &raw mut gtest_ar,
                c"current_type".as_ptr(),
                c"InstanceType::FIRST_TYPE".as_ptr(),
                &raw const current_type,
                &instance_types::FIRST_TYPE,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_InstanceType_InstanceType(
                &raw mut gtest_ar,
                c"current_type".as_ptr(),
                c"InstanceType::INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                &raw const current_type,
                &instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        current_type = instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_10.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_16.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        prev = current;
        current_type = instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_22.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_28.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_34.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_40.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        prev = current;
        current_type = instance_types::SEQ_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_46.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        prev = current;
        current_type = instance_types::CONS_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_52.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_58.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        prev = current;
        current_type = instance_types::SLICED_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_64.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        prev = current;
        current_type = instance_types::THIN_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_67, Message);
                        rt::temp!(t_69, AssertHelper);
                        Message::ctor(t_67.p());
                        let a_68 = t_67.live() as *const Message;
                        AssertHelper::ctor(
                            t_69.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_69.live(), a_68);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_70.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        prev = current;
        current_type = instance_types::SEQ_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_73, Message);
                        rt::temp!(t_75, AssertHelper);
                        Message::ctor(t_73.p());
                        let a_74 = t_73.live() as *const Message;
                        AssertHelper::ctor(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_76.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        prev = current;
        current_type = instance_types::CONS_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor(
                            t_81.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_82.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        prev = current;
        current_type = instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_85, Message);
                        rt::temp!(t_87, AssertHelper);
                        Message::ctor(t_85.p());
                        let a_86 = t_85.live() as *const Message;
                        AssertHelper::ctor(
                            t_87.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_87.live(), a_86);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_88.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        prev = current;
        current_type = instance_types::SLICED_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_91, Message);
                        rt::temp!(t_93, AssertHelper);
                        Message::ctor(t_91.p());
                        let a_92 = t_91.live() as *const Message;
                        AssertHelper::ctor(
                            t_93.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_93.live(), a_92);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_94.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        prev = current;
        current_type = instance_types::THIN_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_97, Message);
                        rt::temp!(t_99, AssertHelper);
                        Message::ctor(t_97.p());
                        let a_98 = t_97.live() as *const Message;
                        AssertHelper::ctor(
                            t_99.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_99.live(), a_98);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_100.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_103, Message);
                        rt::temp!(t_105, AssertHelper);
                        Message::ctor(t_103.p());
                        let a_104 = t_103.live() as *const Message;
                        AssertHelper::ctor(
                            t_105.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_105.live(), a_104);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_106.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        prev = current;
        current_type = instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_109, Message);
                        rt::temp!(t_111, AssertHelper);
                        Message::ctor(t_109.p());
                        let a_110 = t_109.live() as *const Message;
                        AssertHelper::ctor(
                            t_111.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_111.live(), a_110);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_112.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_115, Message);
                        rt::temp!(t_117, AssertHelper);
                        Message::ctor(t_115.p());
                        let a_116 = t_115.live() as *const Message;
                        AssertHelper::ctor(
                            t_117.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_117.live(), a_116);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_118.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_121, Message);
                        rt::temp!(t_123, AssertHelper);
                        Message::ctor(t_121.p());
                        let a_122 = t_121.live() as *const Message;
                        AssertHelper::ctor(
                            t_123.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_123.live(), a_122);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_124.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_127, Message);
                        rt::temp!(t_129, AssertHelper);
                        Message::ctor(t_127.p());
                        let a_128 = t_127.live() as *const Message;
                        AssertHelper::ctor(
                            t_129.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_129.live(), a_128);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_130.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_133, Message);
                        rt::temp!(t_135, AssertHelper);
                        Message::ctor(t_133.p());
                        let a_134 = t_133.live() as *const Message;
                        AssertHelper::ctor(
                            t_135.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_135.live(), a_134);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_136.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_139, Message);
                        rt::temp!(t_141, AssertHelper);
                        Message::ctor(t_139.p());
                        let a_140 = t_139.live() as *const Message;
                        AssertHelper::ctor(
                            t_141.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_141.live(), a_140);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_142, Message);
                    rt::temp!(t_144, AssertHelper);
                    Message::ctor(t_142.p());
                    let a_143 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_142.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_144.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_144.live(), a_143);
                }
            }
        }
        prev = current;
        current_type = instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE;
        current = current_type as i32;
        if current > instance_types::LAST_NAME_TYPE as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(
                    &raw mut gtest_ar,
                    c"prev + 1".as_ptr(),
                    c"current".as_ptr(),
                    &prev.wrapping_add(1),
                    &raw const current,
                );
                let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_145, Message);
                        rt::temp!(t_147, AssertHelper);
                        Message::ctor(t_145.p());
                        let a_146 = t_145.live() as *const Message;
                        AssertHelper::ctor(
                            t_147.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_147.live(), a_146);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"prev".as_ptr(),
                c"current".as_ptr(),
                &raw const prev,
                &raw const current,
            );
            let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<8>(
                                    Message::op_shl_i8_array_ref::<37>(
                                        t_148.live(),
                                        c" INSTANCE_TYPE_LIST is not ordered: ".as_ptr() as *const [i8; 37],
                                    ),
                                    c"last = ".as_ptr() as *const [i8; 8],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        prev = current;
    }
}

pub static Object_InstanceTypeListOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Object_InstanceTypeListOrder_Test_test_info_() {
    *Object_InstanceTypeListOrder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6826);
        string::ctor_0(t_1.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstanceTypeListOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                59,
            ),
            unique_ptr_6826::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Object_InstanceTypeListOrder_Test>>(TestFactoryImpl::<
                    Object_InstanceTypeListOrder_Test,
                >::internal_new_36f86(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Object_InstanceTypeListOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_StructListOrder_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_StructListOrder_Test_vtable {
    pub destroy: unsafe fn(*mut Object_StructListOrder_Test),
    pub delete: unsafe fn(*mut Object_StructListOrder_Test),
    pub SetUp: unsafe fn(*mut Object_StructListOrder_Test),
    pub TearDown: unsafe fn(*mut Object_StructListOrder_Test),
    pub TestBody: unsafe fn(*mut Object_StructListOrder_Test),
    pub Setup: unsafe fn(*mut Object_StructListOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Object_StructListOrder_Test_VTABLE: rt::Const<(rt::VTable<Object_StructListOrder_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Object_StructListOrder_Test_vtable {
            destroy: Object_StructListOrder_Test::dtor,
            delete: |p0| unsafe {
                Object_StructListOrder_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Object_StructListOrder_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Object_StructListOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Object_StructListOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut current = instance_types::FIRST_STRUCT_TYPE as i32;
        let mut prev = current.wrapping_sub(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"prev".as_ptr(), &0, &raw const prev);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut current_type = instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_4.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_7.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        prev = current;
        current_type = instance_types::ASYNC_RESUME_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_10.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        prev = current;
        current_type = instance_types::CALLABLE_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_13.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        prev = current;
        current_type = instance_types::CALLBACK_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_16.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_19.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        prev = current;
        current_type = instance_types::ACCESS_CHECK_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_22.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        prev = current;
        current_type = instance_types::ACCESSOR_PAIR_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_25.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        prev = current;
        current_type = instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_28.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        prev = current;
        current_type = instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_31.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        prev = current;
        current_type = instance_types::ASYNC_GENERATOR_REQUEST_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_34.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        prev = current;
        current_type = instance_types::BREAK_POINT_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_37.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        prev = current;
        current_type = instance_types::BREAK_POINT_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_40.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        prev = current;
        current_type = instance_types::BYTECODE_WRAPPER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_43.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        prev = current;
        current_type = instance_types::CALL_SITE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_46.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        prev = current;
        current_type = instance_types::CLASS_BOILERPLATE_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_49.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        prev = current;
        current_type = instance_types::CLASS_POSITIONS_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_52.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        prev = current;
        current_type = instance_types::CODE_WRAPPER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_55.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        prev = current;
        current_type = instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_58.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        prev = current;
        current_type = instance_types::ENUM_CACHE_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_61.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        prev = current;
        current_type = instance_types::ERROR_STACK_DATA_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_64.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        prev = current;
        current_type = instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_67.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        prev = current;
        current_type = instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_70.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        prev = current;
        current_type = instance_types::MODULE_REQUEST_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_73.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_CAPABILITY_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_76.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROMISE_REACTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_79.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_82.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROTOTYPE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_85.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        prev = current;
        current_type = instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_88.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        prev = current;
        current_type = instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_91.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        prev = current;
        current_type = instance_types::REG_EXP_DATA_WRAPPER_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_94.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        prev = current;
        current_type = instance_types::SCRIPT_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_97.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        prev = current;
        current_type = instance_types::SCRIPT_OR_MODULE_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_100.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        prev = current;
        current_type = instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_103.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        prev = current;
        current_type = instance_types::STACK_FRAME_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_106.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        prev = current;
        current_type = instance_types::STACK_TRACE_INFO_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_109.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        prev = current;
        current_type = instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_112.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        prev = current;
        current_type = instance_types::TUPLE2_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_115.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        prev = current;
        current_type = instance_types::WASM_EXCEPTION_TAG_TYPE;
        current = current_type as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"prev + 1".as_ptr(),
                c"current".as_ptr(),
                &prev.wrapping_add(1),
                &raw const current,
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = Message::op_shl_InstanceType(
                        Message::op_shl_i8_array_ref::<16>(
                            Message::op_shl_InstanceType(
                                Message::op_shl_i8_array_ref::<9>(
                                    Message::op_shl_i8_array_ref::<30>(
                                        t_118.live(),
                                        c" STRUCT_LIST is not ordered: ".as_ptr() as *const [i8; 30],
                                    ),
                                    c" last = ".as_ptr() as *const [i8; 9],
                                ),
                                prev as InstanceType,
                            ),
                            c" vs. current = ".as_ptr() as *const [i8; 16],
                        ),
                        current_type,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        prev = current;
    }
}

pub static Object_StructListOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Object_StructListOrder_Test_test_info_() {
    *Object_StructListOrder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f63);
        string::ctor_0(t_1.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StructListOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_6f63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Object_StructListOrder_Test>>(TestFactoryImpl::<
                    Object_StructListOrder_Test,
                >::internal_new_f81f6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Object_StructListOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithIsolate_DictionaryGrowth_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithIsolate_DictionaryGrowth_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectWithIsolate_DictionaryGrowth_Test),
    pub delete: unsafe fn(*mut ObjectWithIsolate_DictionaryGrowth_Test),
    pub SetUp: unsafe fn(*mut ObjectWithIsolate_DictionaryGrowth_Test),
    pub TearDown: unsafe fn(*mut ObjectWithIsolate_DictionaryGrowth_Test),
    pub TestBody: unsafe fn(*mut ObjectWithIsolate_DictionaryGrowth_Test),
    pub Setup: unsafe fn(*mut ObjectWithIsolate_DictionaryGrowth_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectWithIsolate_DictionaryGrowth_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectWithIsolate_DictionaryGrowth_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectWithIsolate_DictionaryGrowth_Test_vtable {
        destroy: ObjectWithIsolate_DictionaryGrowth_Test::dtor,
        delete: |p0| unsafe {
            ObjectWithIsolate_DictionaryGrowth_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectWithIsolate_DictionaryGrowth_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectWithIsolate_DictionaryGrowth_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectWithIsolate_DictionaryGrowth_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut dict = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )) as *mut FactoryBase<Factory>),
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        // This test documents the expected growth behavior of a dictionary getting
        // elements added to it one by one.
        let mut i: u32 = 1;
        // 3 elements fit into the initial capacity.
        while i <= 3 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                4,
                HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
            );
            rt::check!(_cmp, V8_Fatal, c"4 == dict->Capacity()");
            i = i.wrapping_add(1);
        }
        // 4th element triggers growth.
        while i <= 5 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                8,
                HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
            );
            rt::check!(_cmp, V8_Fatal, c"8 == dict->Capacity()");
            i = i.wrapping_add(1);
        }
        // 6th element triggers growth.
        while i <= 11 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                16,
                HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
            );
            rt::check!(_cmp, V8_Fatal, c"16 == dict->Capacity()");
            i = i.wrapping_add(1);
        }
        // 12th element triggers growth.
        while i <= 21 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                32,
                HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
            );
            rt::check!(_cmp, V8_Fatal, c"32 == dict->Capacity()");
            i = i.wrapping_add(1);
        }
        // 22nd element triggers growth.
        while i <= 43 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                64,
                HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
            );
            rt::check!(_cmp, V8_Fatal, c"64 == dict->Capacity()");
            i = i.wrapping_add(1);
        }
        // 44th element triggers growth.
        while i <= 50 {
            dict = Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                i,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                128,
                HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
            );
            rt::check!(_cmp, V8_Fatal, c"128 == dict->Capacity()");
            i = i.wrapping_add(1);
        }
        // If we grow by larger chunks, the next (sufficiently big) power of 2 is
        // chosen as the capacity.
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        dict =
            HashTable::<NumberDictionary, NumberDictionaryShape>::EnsureCapacity_Isolate_Handle_Handle_NumberDictionary(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                65,
                allocation_type::kYoung,
            );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            128,
            HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == dict->Capacity()");
        dict = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        dict =
            HashTable::<NumberDictionary, NumberDictionaryShape>::EnsureCapacity_Isolate_Handle_Handle_NumberDictionary(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dict,
                30,
                allocation_type::kYoung,
            );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            64,
            HashTableBase::Capacity(dict.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == dict->Capacity()");
    }
}

pub static ObjectWithIsolate_DictionaryGrowth_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectWithIsolate_DictionaryGrowth_Test_test_info_() {
    *ObjectWithIsolate_DictionaryGrowth_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ee34);
            string::ctor_0(t_1.p(), c"ObjectWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DictionaryGrowth".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    105,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    105,
                ),
                unique_ptr_ee34::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectWithIsolate_DictionaryGrowth_Test>>(
                        TestFactoryImpl::<ObjectWithIsolate_DictionaryGrowth_Test>::internal_new_1f2db(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectWithIsolate_DictionaryGrowth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ContextMaps_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ContextMaps_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_ContextMaps_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_ContextMaps_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_ContextMaps_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_ContextMaps_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_ContextMaps_Test),
    pub Setup: unsafe fn(*mut TestWithNativeContext_ContextMaps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_ContextMaps_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_ContextMaps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_ContextMaps_Test_vtable {
        destroy: TestWithNativeContext_ContextMaps_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_ContextMaps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_ContextMaps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_ContextMaps_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let VerifyFunctionPrototypeMap = TestWithNativeContext_ContextMaps_Test_TestBody_Lambda { this_: this };
        TestWithNativeContext_ContextMaps_Test_TestBody_Lambda::call(
            &raw const VerifyFunctionPrototypeMap,
            Context::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            Context::STRING_FUNCTION_INDEX as i32,
        );
        TestWithNativeContext_ContextMaps_Test_TestBody_Lambda::call(
            &raw const VerifyFunctionPrototypeMap,
            Context::REGEXP_PROTOTYPE_MAP_INDEX as i32,
            Context::REGEXP_FUNCTION_INDEX as i32,
        );
        TestWithNativeContext_ContextMaps_Test_TestBody_Lambda::call(
            &raw const VerifyFunctionPrototypeMap,
            Context::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            Context::OBJECT_FUNCTION_INDEX as i32,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_ContextMaps_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_ContextMaps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_ContextMaps_Test_test_info_() {
    *TestWithNativeContext_ContextMaps_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ffe4);
            string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ContextMaps".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver::<TestWithNativeContext>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    161,
                ),
                SuiteApiResolver::<TestWithNativeContext>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    161,
                ),
                unique_ptr_ffe4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithNativeContext_ContextMaps_Test>>(
                        TestFactoryImpl::<TestWithNativeContext_ContextMaps_Test>::internal_new_5facb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TestWithNativeContext_ContextMaps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_ContextMaps_Test_TestBody_Lambda {
    pub this_: *mut TestWithNativeContext_ContextMaps_Test,
}

impl TestWithNativeContext_ContextMaps_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, stored_map_context_index: i32, stored_ctor_context_index: i32) {
        let context = DirectHandle::<Context>::new_T_669::<NativeContext>(TestWithNativeContext::native_context::<
            WithDefaultPlatformMixin<Test>,
        >(
            (*this).this_ as *const TestWithNativeContext,
        ));
        let this_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                Context::GetNoCell(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    stored_map_context_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                Context::GetNoCell(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    stored_ctor_context_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let proto = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                Map::prototype(
                    JSFunction::initial_map(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let that_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSReceiver::HasFastProperties(
                    proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        176,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proto->HasFastProperties()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<Map, Map>(
                &raw mut gtest_ar,
                c"*this_map".as_ptr(),
                c"*that_map".as_ptr(),
                &this_map.internal_op_deref_const_6bcd5(),
                &that_map.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_InitialObjects_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_InitialObjects_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_InitialObjects_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_InitialObjects_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_InitialObjects_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_InitialObjects_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_InitialObjects_Test),
    pub Setup: unsafe fn(*mut TestWithNativeContext_InitialObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_InitialObjects_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_InitialObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_InitialObjects_Test_vtable {
        destroy: TestWithNativeContext_InitialObjects_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_InitialObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_InitialObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_InitialObjects_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Initial ArrayIterator prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<JSObject, JSObject>(
                &raw mut gtest_ar,
                c"native_context()->initial_array_iterator_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"[][Symbol.iterator]().__proto__\")".as_ptr(),
                &Context::initial_array_iterator_prototype(
                    TestWithNativeContext::native_context::<WithDefaultPlatformMixin<Test>>(
                        this as *const TestWithNativeContext,
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
                &TestWithNativeContext::RunJS::<JSObject, WithDefaultPlatformMixin<Test>, 0>(
                    this as *mut TestWithNativeContext,
                    c"[][Symbol.iterator]().__proto__".as_ptr(),
                )
                .internal_op_deref_const_a21ff(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Initial Array prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<JSObject, JSObject>(
                &raw mut gtest_ar,
                c"native_context()->initial_array_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"Array.prototype\")".as_ptr(),
                &Context::initial_array_prototype(
                    TestWithNativeContext::native_context::<WithDefaultPlatformMixin<Test>>(
                        this as *const TestWithNativeContext,
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
                &TestWithNativeContext::RunJS::<JSObject, WithDefaultPlatformMixin<Test>, 0>(
                    this as *mut TestWithNativeContext,
                    c"Array.prototype".as_ptr(),
                )
                .internal_op_deref_const_a21ff(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Initial Generator prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<JSObject, JSObject>(
                &raw mut gtest_ar,
                c"native_context()->initial_generator_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"(function*(){}).__proto__.prototype\")".as_ptr(),
                &Context::initial_generator_prototype(
                    TestWithNativeContext::native_context::<WithDefaultPlatformMixin<Test>>(
                        this as *const TestWithNativeContext,
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
                &TestWithNativeContext::RunJS::<JSObject, WithDefaultPlatformMixin<Test>, 0>(
                    this as *mut TestWithNativeContext,
                    c"(function*(){}).__proto__.prototype".as_ptr(),
                )
                .internal_op_deref_const_a21ff(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Initial Iterator prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<JSObject, JSObject>(
                &raw mut gtest_ar,
                c"native_context()->initial_iterator_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"[][Symbol.iterator]().__proto__.__proto__\")".as_ptr(),
                &Context::initial_iterator_prototype(
                    TestWithNativeContext::native_context::<WithDefaultPlatformMixin<Test>>(
                        this as *const TestWithNativeContext,
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
                &TestWithNativeContext::RunJS::<JSObject, WithDefaultPlatformMixin<Test>, 0>(
                    this as *mut TestWithNativeContext,
                    c"[][Symbol.iterator]().__proto__.__proto__".as_ptr(),
                )
                .internal_op_deref_const_a21ff(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Initial Object prototype.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<JSObject, JSObject>(
                &raw mut gtest_ar,
                c"native_context()->initial_object_prototype()".as_ptr(),
                c"*RunJS<JSObject>(\"Object.prototype\")".as_ptr(),
                &Context::initial_object_prototype(
                    TestWithNativeContext::native_context::<WithDefaultPlatformMixin<Test>>(
                        this as *const TestWithNativeContext,
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Context,
                ),
                &TestWithNativeContext::RunJS::<JSObject, WithDefaultPlatformMixin<Test>, 0>(
                    this as *mut TestWithNativeContext,
                    c"Object.prototype".as_ptr(),
                )
                .internal_op_deref_const_a21ff(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_InitialObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_InitialObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_InitialObjects_Test_test_info_() {
    *TestWithNativeContext_InitialObjects_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4e29);
            string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InitialObjects".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver::<TestWithNativeContext>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    188,
                ),
                SuiteApiResolver::<TestWithNativeContext>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    188,
                ),
                unique_ptr_4e29::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithNativeContext_InitialObjects_Test>>(
                        TestFactoryImpl::<TestWithNativeContext_InitialObjects_Test>::internal_new_72ff9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TestWithNativeContext_InitialObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_EmptyFunctionScopeInfo_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_EmptyFunctionScopeInfo_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_EmptyFunctionScopeInfo_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_EmptyFunctionScopeInfo_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_EmptyFunctionScopeInfo_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_EmptyFunctionScopeInfo_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_EmptyFunctionScopeInfo_Test),
    pub Setup:
        unsafe fn(*mut TestWithNativeContext_EmptyFunctionScopeInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_EmptyFunctionScopeInfo_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_EmptyFunctionScopeInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_EmptyFunctionScopeInfo_Test_vtable {
        destroy: TestWithNativeContext_EmptyFunctionScopeInfo_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_EmptyFunctionScopeInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_EmptyFunctionScopeInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_EmptyFunctionScopeInfo_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Check that the empty_function has a properly set up ScopeInfo.
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(TestWithNativeContext::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(
            this as *mut TestWithNativeContext,
            c"(function(){})".as_ptr(),
        ));
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::scope_info(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let empty_function_scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::scope_info(
                JSFunction::shared(
                    Isolate::empty_function(TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const TestWithNativeContext,
                    ))
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
                .op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Flags_Flags(
                &raw mut gtest_ar,
                c"scope_info->flags()".as_ptr(),
                c"empty_function_scope_info->flags()".as_ptr(),
                &ScopeInfo::flags(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &ScopeInfo::flags(empty_function_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"scope_info->ParameterCount()".as_ptr(),
                c"empty_function_scope_info->ParameterCount()".as_ptr(),
                &ScopeInfo::ParameterCount(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &ScopeInfo::ParameterCount(
                    empty_function_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"scope_info->ContextLocalCount()".as_ptr(),
                c"empty_function_scope_info->ContextLocalCount()".as_ptr(),
                &ScopeInfo::ContextLocalCount(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &ScopeInfo::ContextLocalCount(
                    empty_function_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_EmptyFunctionScopeInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_EmptyFunctionScopeInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_EmptyFunctionScopeInfo_Test_test_info_() {
    *TestWithNativeContext_EmptyFunctionScopeInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_96f0);
        string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyFunctionScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver::<TestWithNativeContext>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<TestWithNativeContext>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_96f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithNativeContext_EmptyFunctionScopeInfo_Test>>(
                    TestFactoryImpl::<TestWithNativeContext_EmptyFunctionScopeInfo_Test>::internal_new_87b83(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContext_EmptyFunctionScopeInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test),
    pub Setup: unsafe fn(
        *mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_vtable {
        destroy: TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let run = TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda { this_: this };
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"(function(){})".as_ptr(),
            false,
            false,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"(() => {})".as_ptr(),
            false,
            true,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((...a) => {})".as_ptr(),
            false,
            false,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(){})".as_ptr(),
            false,
            true,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(...a) {})".as_ptr(),
            false,
            false,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function() { return arguments; })".as_ptr(),
            true,
            false,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function() { return eval(''); })".as_ptr(),
            true,
            false,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function() { () => { return arguments; }})".as_ptr(),
            true,
            false,
        );
        TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function() { () => { return eval(''); }})".as_ptr(),
            true,
            false,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_test_info_() {
    *TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e00a);
        string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanOnlyAccessFixedFormalParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver::<TestWithNativeContext>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<TestWithNativeContext>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                222,
            ),
            unique_ptr_e00a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test>,
                >(TestFactoryImpl::<
                    TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test,
                >::internal_new_41d35());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda {
    pub this_: *mut TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test,
}

impl TestWithNativeContext_CanOnlyAccessFixedFormalParameters_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const i8, allocates: bool, only_fixed: bool) {
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(TestWithNativeContext::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(
            (*this).this_ as *mut TestWithNativeContext,
            f,
        ));
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::scope_info(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let flags = ScopeInfo::flags(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"allocates".as_ptr(),
                c"ScopeInfo::Flags::AllocatesArgumentsBit::decode(flags)".as_ptr(),
                &raw const allocates,
                &BitField_bool_11_1::base_decode_u32_37bc9::<{ BitField_bool_11_1::base_kMask_6d536 }>(
                    flags.base.to_u32(),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"only_fixed".as_ptr(),
                c"scope_info->CanOnlyAccessFixedFormalParameters()".as_ptr(),
                &raw const only_fixed,
                &ScopeInfo::CanOnlyAccessFixedFormalParameters(
                    scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_UnusedParameters_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_UnusedParameters_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext_UnusedParameters_Test),
    pub delete: unsafe fn(*mut TestWithNativeContext_UnusedParameters_Test),
    pub SetUp: unsafe fn(*mut TestWithNativeContext_UnusedParameters_Test),
    pub TearDown: unsafe fn(*mut TestWithNativeContext_UnusedParameters_Test),
    pub TestBody: unsafe fn(*mut TestWithNativeContext_UnusedParameters_Test),
    pub Setup: unsafe fn(*mut TestWithNativeContext_UnusedParameters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_UnusedParameters_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContext_UnusedParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContext_UnusedParameters_Test_vtable {
        destroy: TestWithNativeContext_UnusedParameters_Test::dtor,
        delete: |p0| unsafe {
            TestWithNativeContext_UnusedParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithNativeContext_UnusedParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithNativeContext_UnusedParameters_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let run = TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda { this_: this };
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(){})".as_ptr(),
            initializer_list::<bool>::new(),
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a) { a })".as_ptr(),
            initializer_list::<bool> { __begin_: &[true] as *const [bool; 1] as *const bool, __size_: 1 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a) { })".as_ptr(),
            initializer_list::<bool> { __begin_: &[false] as *const [bool; 1] as *const bool, __size_: 1 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a, b){})".as_ptr(),
            initializer_list::<bool> { __begin_: &[false, false] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a, b){ a })".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, false] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a, b){ b })".as_ptr(),
            initializer_list::<bool> { __begin_: &[false, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a, b){ a; b })".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        // initializers are non-simple
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a, b = a) {})".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"'use strict'; (function(a = b, b) {})".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"(() => {})".as_ptr(),
            initializer_list::<bool>::new(),
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a) => { a })".as_ptr(),
            initializer_list::<bool> { __begin_: &[true] as *const [bool; 1] as *const bool, __size_: 1 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a) => { })".as_ptr(),
            initializer_list::<bool> { __begin_: &[false] as *const [bool; 1] as *const bool, __size_: 1 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a, b) => {})".as_ptr(),
            initializer_list::<bool> { __begin_: &[false, false] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a, b) => { a })".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, false] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a, b) => { b })".as_ptr(),
            initializer_list::<bool> { __begin_: &[false, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a, b) => { a; b })".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        // initializers, rest params are non-simple
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a, b = a) => {})".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((a = b, b) => {})".as_ptr(),
            initializer_list::<bool> { __begin_: &[true, true] as *const [bool; 2] as *const bool, __size_: 2 },
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((...a) => { })".as_ptr(),
            initializer_list::<bool>::new(),
        );
        TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda::call(
            &raw const run,
            c"((...a) => { a })".as_ptr(),
            initializer_list::<bool>::new(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContext_UnusedParameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithNativeContext_UnusedParameters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithNativeContext_UnusedParameters_Test_test_info_() {
    *TestWithNativeContext_UnusedParameters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6005);
        string::ctor_0(t_1.p(), c"TestWithNativeContext".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver::<TestWithNativeContext>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<TestWithNativeContext>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_6005::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithNativeContext_UnusedParameters_Test>>(
                    TestFactoryImpl::<TestWithNativeContext_UnusedParameters_Test>::internal_new_55564(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithNativeContext_UnusedParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda {
    pub this_: *mut TestWithNativeContext_UnusedParameters_Test,
}

impl TestWithNativeContext_UnusedParameters_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const i8, used_bits: initializer_list<bool>) {
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(TestWithNativeContext::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(
            (*this).this_ as *mut TestWithNativeContext,
            f,
        ));
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::scope_info(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = CmpEQImpl_i32_usize(
            ScopeInfo::ParameterCount(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            used_bits.size(),
        );
        rt::check!(_cmp, V8_Fatal, c"scope_info->ParameterCount() == used_bits.size()");
        let bits = ScopeInfo::unused_parameter_bits(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        for i in 0..32u32 {
            let unused = (bits.wrapping_shr(i) & 1) != 0;
            if (i as usize) < used_bits.size() {
                let _cmp = CmpEQImpl_bool_bool(*used_bits.begin().offset(i as isize), !unused);
                rt::check!(_cmp, V8_Fatal, c"used_bits.begin()[i] == !unused");
            } else {
                rt::check!(!unused, V8_Fatal, c"!unused");
            }
        }
    }
}

pub unsafe fn CheckObject(isolate: *mut Isolate, obj: DirectHandle<Object>, string: *const i8) {
    let print_string = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
        isolate,
        indirect_handle_Isolate_ptr::<String_>(Object::NoSideEffectsToString(isolate, obj), isolate),
        allocation_type::kYoung,
    ));
    rt::check!(
        String_::IsOneByteEqualTo(
            print_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string)
        ),
        V8_Fatal,
        c"print_string->IsOneByteEqualTo(string)"
    );
}

pub unsafe fn CheckSmi(isolate: *mut Isolate, value: i32, string: *const i8) {
    let handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value).base),
        isolate,
    );
    CheckObject(isolate, handle, string);
}

pub unsafe fn CheckString(isolate: *mut Isolate, value: *const i8, string: *const i8) {
    let handle = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        ),
    );
    CheckObject(isolate, DirectHandle::<Object>::new_T_669::<String_>(handle), string);
}

pub unsafe fn CheckNumber(isolate: *mut Isolate, value: f64, string: *const i8) {
    let number = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value),
    );
    rt::check!(IsNumber(number.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*number)");
    CheckObject(isolate, number, string);
}

pub unsafe fn CheckBoolean(isolate: *mut Isolate, value: bool, string: *const i8) {
    CheckObject(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
            FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                value,
            ),
        ),
        string,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_NoSideEffectsToString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_NoSideEffectsToString_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_NoSideEffectsToString_Test),
    pub delete: unsafe fn(*mut ObjectTest_NoSideEffectsToString_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_NoSideEffectsToString_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_NoSideEffectsToString_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_NoSideEffectsToString_Test),
    pub Setup: unsafe fn(*mut ObjectTest_NoSideEffectsToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_NoSideEffectsToString_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_NoSideEffectsToString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_NoSideEffectsToString_Test_vtable {
        destroy: ObjectTest_NoSideEffectsToString_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_NoSideEffectsToString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_NoSideEffectsToString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_NoSideEffectsToString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_NoSideEffectsToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        CheckString(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"fisk hest".as_ptr(),
            c"fisk hest".as_ptr(),
        );
        CheckNumber(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            42.3,
            c"42.3".as_ptr(),
        );
        CheckSmi(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            42,
            c"42".as_ptr(),
        );
        CheckBoolean(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            true,
            c"true".as_ptr(),
        );
        CheckBoolean(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            false,
            c"false".as_ptr(),
        );
        CheckBoolean(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            false,
            c"false".as_ptr(),
        );
        let smi_42 = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(
                BigInt::FromNumber(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    smi_42,
                )
                .ToHandleChecked(),
            ),
            c"42".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            ),
            c"undefined".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
            ),
            c"null".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_error_to_string_fd363(factory as *mut FactoryBase<Factory>),
            ),
            c"[object Error]".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_unscopables_symbol_9c9d0(factory as *mut FactoryBase<Factory>),
            ),
            c"Symbol(Symbol.unscopables)".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                    factory,
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
                    ),
                    DirectHandle::<Object>::new(),
                ),
            ),
            c"Error".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                    factory,
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    DirectHandle::<String_>::internal_new_T_674_f08ef(
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            factory as *mut FactoryBase<Factory>,
                            c"fisk hest".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    ),
                    DirectHandle::<Object>::new(),
                ),
            ),
            c"Error: fisk hest".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(Factory::NewJSObject(
                factory,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            )),
            c"#<Object>".as_ptr(),
        );
        CheckObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSProxy>(Factory::NewJSProxy(
                factory,
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(Factory::NewJSObject(
                    factory,
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    allocation_type::kYoung,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                )),
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(Factory::NewJSObject(
                    factory,
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    allocation_type::kYoung,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                )),
                false,
            )),
            c"#<Object>".as_ptr(),
        );
    }
}

pub static ObjectTest_NoSideEffectsToString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_NoSideEffectsToString_Test_test_info_() {
    *ObjectTest_NoSideEffectsToString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab88);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoSideEffectsToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_ab88::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ObjectTest_NoSideEffectsToString_Test>>(TestFactoryImpl::<
                        ObjectTest_NoSideEffectsToString_Test,
                    >::internal_new_7917e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_NoSideEffectsToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test),
    pub delete: unsafe fn(*mut ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test),
    pub Setup:
        unsafe fn(*mut ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_vtable {
        destroy: ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let target = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            target,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
            ),
            NONE,
        );
        let proxy = DirectHandle::<JSProxy>::internal_new_T_674_f08ef(Factory::NewJSProxy(
            factory,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(target),
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(Factory::NewJSObject(
                factory,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            )),
            false,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::NoSideEffectsToMaybeString(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        DirectHandle::<Object>::new_T_669::<JSProxy>(proxy),
                    )
                    .is_null(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        365,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Object::NoSideEffectsToMaybeString(i_isolate(), proxy).is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_test_info_() {
    *ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0971);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoSideEffectsToMaybeStringWithProxy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_0971::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test>>(
                    TestFactoryImpl::<ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test>::internal_new_9aa3d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_NoSideEffectsToMaybeStringWithProxy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_EnumCache_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_EnumCache_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_EnumCache_Test),
    pub delete: unsafe fn(*mut ObjectTest_EnumCache_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_EnumCache_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_EnumCache_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_EnumCache_Test),
    pub Setup: unsafe fn(*mut ObjectTest_EnumCache_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_EnumCache_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_EnumCache_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_EnumCache_Test_vtable {
            destroy: ObjectTest_EnumCache_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_EnumCache_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_EnumCache_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_EnumCache_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ObjectTest_EnumCache_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // Create a nice transition tree:
        // (a) --> (b) --> (c)   shared DescriptorArray 1
        //          |
        //          +---> (cc)   shared DescriptorArray 2
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function O(a) { this.a = 1 };a = new O();b = new O();b.b = 2;c = new O();c.b = 2;c.c = 3;cc = new O();cc.b = 2;cc.cc = 4;".as_ptr());
        let a = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(
                            &crate::include::v8_context::Context::Global(
                                Local::<crate::include::v8_context::Context>::op_arrow(&WithContextMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::context::<
                                    WithDefaultPlatformMixin<Test>,
                                >(
                                    this as *const WithContextMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >,
                                )),
                            ),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"a".as_ptr(),
                        )),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let b = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(
                            &crate::include::v8_context::Context::Global(
                                Local::<crate::include::v8_context::Context>::op_arrow(&WithContextMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::context::<
                                    WithDefaultPlatformMixin<Test>,
                                >(
                                    this as *const WithContextMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >,
                                )),
                            ),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"b".as_ptr(),
                        )),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let c = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(
                            &crate::include::v8_context::Context::Global(
                                Local::<crate::include::v8_context::Context>::op_arrow(&WithContextMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::context::<
                                    WithDefaultPlatformMixin<Test>,
                                >(
                                    this as *const WithContextMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >,
                                )),
                            ),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"c".as_ptr(),
                        )),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let cc = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(
                            &crate::include::v8_context::Context::Global(
                                Local::<crate::include::v8_context::Context>::op_arrow(&WithContextMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::context::<
                                    WithDefaultPlatformMixin<Test>,
                                >(
                                    this as *const WithContextMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >,
                                )),
                            ),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"cc".as_ptr(),
                        )),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Check the transition tree.
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<DescriptorArray, DescriptorArray>(
            Map::instance_descriptors(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            Map::instance_descriptors(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->instance_descriptors() == b->map()->instance_descriptors()");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<DescriptorArray, DescriptorArray>(
            Map::instance_descriptors(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            Map::instance_descriptors(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors() == c->map()->instance_descriptors()");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<DescriptorArray>(
            Map::instance_descriptors(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            Map::instance_descriptors(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->instance_descriptors() != cc->map()->instance_descriptors()");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<DescriptorArray>(
            Map::instance_descriptors(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            Map::instance_descriptors(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors() != cc->map()->instance_descriptors()");
        // Check that the EnumLength is unset.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->EnumLength() == kInvalidEnumCacheSentinel");
        // Check that the EnumCache is empty.
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        // The EnumCache is shared on the DescriptorArray, creating it on {cc} has no
        // effect on the other maps.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var s = 0; for (let key in cc) { s += cc[key] };".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->EnumLength() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->instance_descriptors()->enum_cache() == *factory->empty_enum_cache()");
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache != *factory->empty_enum_cache()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->keys()->length().value() == 3u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->indices()->length().value() == 3u");
        // Initializing the EnumCache for the topmost map {a} will not create the
        // cache for the other maps.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var s = 0; for (let key in a) { s += a[key] };".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->EnumLength() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->EnumLength() == 3");
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache != *factory->empty_enum_cache()");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->keys()->length().value() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->indices()->length().value() == 1u");
        // Creating the EnumCache for {c} will create a new EnumCache on the shared
        // DescriptorArray.
        let mut previous_enum_cache = DirectHandle::<EnumCache>::internal_new_T_Isolate_ptr_439a9(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut previous_keys = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            EnumCache::keys(previous_enum_cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut previous_indices = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            EnumCache::indices(previous_enum_cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var s = 0; for (let key in c) { s += c[key] };".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->EnumLength() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            kInvalidEnumCacheSentinel,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->EnumLength() == kInvalidEnumCacheSentinel");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->EnumLength() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->EnumLength() == 3");
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache != *factory->empty_enum_cache()");
        // The keys and indices caches are updated.
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            enum_cache,
            previous_enum_cache.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache == *previous_enum_cache");
        let _cmp =
            CmpNEImpl_0ad5(EnumCache::keys(enum_cache.op_arrow()), previous_keys.internal_op_deref_const_6bcd5());
        rt::check!(_cmp, V8_Fatal, c"enum_cache->keys() != *previous_keys");
        let _cmp =
            CmpNEImpl_0ad5(EnumCache::indices(enum_cache.op_arrow()), previous_indices.internal_op_deref_const_6bcd5());
        rt::check!(_cmp, V8_Fatal, c"enum_cache->indices() != *previous_indices");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                previous_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"previous_keys->length().value() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                previous_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"previous_indices->length().value() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->keys()->length().value() == 3u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->indices()->length().value() == 3u");
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != enum_cache");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            previous_enum_cache.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != *previous_enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
        // {b} can reuse the existing EnumCache, hence we only need to set the correct
        // EnumLength on the map without modifying the cache itself.
        previous_enum_cache = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        previous_keys = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
            EnumCache::keys(previous_enum_cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        previous_indices = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
            EnumCache::indices(previous_enum_cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var s = 0; for (let key in b) { s += b[key] };".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->EnumLength() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->EnumLength() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->EnumLength() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::EnumLength(
                HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->EnumLength() == 3");
        let enum_cache = DescriptorArray::enum_cache(
            Map::instance_descriptors(
                HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            enum_cache,
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache != *factory->empty_enum_cache()");
        // The keys and indices caches are not updated.
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            enum_cache,
            previous_enum_cache.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache == *previous_enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<FixedArray, FixedArray>(
            EnumCache::keys(enum_cache.op_arrow()),
            previous_keys.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->keys() == *previous_keys");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<FixedArray, FixedArray>(
            EnumCache::indices(enum_cache.op_arrow()),
            previous_indices.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->indices() == *previous_indices");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::keys(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->keys()->length().value() == 3u");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                EnumCache::indices(enum_cache.op_arrow()).op_arrow() as *const FixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"enum_cache->indices()->length().value() == 3u");
        // The enum cache is shared on the descriptor array of maps {a}, {b} and
        // {c} only.
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            FactoryBase::<Factory>::internal_empty_enum_cache_9d199(factory as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != *factory->empty_enum_cache()");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != enum_cache");
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(cc.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            previous_enum_cache.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"cc->map()->instance_descriptors()->enum_cache() != *previous_enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"a->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"b->map()->instance_descriptors()->enum_cache() == enum_cache");
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<EnumCache, EnumCache>(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(
                    HeapObject::map(c.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            enum_cache,
        );
        rt::check!(_cmp, V8_Fatal, c"c->map()->instance_descriptors()->enum_cache() == enum_cache");
    }
}

pub static ObjectTest_EnumCache_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_EnumCache_Test_test_info_() {
    *ObjectTest_EnumCache_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c5c);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnumCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                368,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                368,
            ),
            unique_ptr_0c5c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_EnumCache_Test>>(TestFactoryImpl::<
                    ObjectTest_EnumCache_Test,
                >::internal_new_05158(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_EnumCache_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_ObjectMethodsThatTruncateMinusZero_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_ObjectMethodsThatTruncateMinusZero_Test),
    pub delete: unsafe fn(*mut ObjectTest_ObjectMethodsThatTruncateMinusZero_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_ObjectMethodsThatTruncateMinusZero_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_ObjectMethodsThatTruncateMinusZero_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_ObjectMethodsThatTruncateMinusZero_Test),
    pub Setup:
        unsafe fn(*mut ObjectTest_ObjectMethodsThatTruncateMinusZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_vtable {
        destroy: ObjectTest_ObjectMethodsThatTruncateMinusZero_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_ObjectMethodsThatTruncateMinusZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_ObjectMethodsThatTruncateMinusZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_ObjectMethodsThatTruncateMinusZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let minus_zero = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -1.0 * 0.0),
        );
        rt::check!(IsMinusZero(minus_zero.internal_op_deref_const_2e33d()), V8_Fatal, c"IsMinusZero(*minus_zero)");
        let mut result = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            Object::ToInteger_Object_Handle(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                minus_zero,
            )
            .ToHandleChecked(),
        );
        rt::check!(IsZero(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsZero(*result)");
        result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::ToLength(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Object>::internal_new_T_674_f08ef(minus_zero),
            )
            .ToHandleChecked(),
        );
        rt::check!(IsZero(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsZero(*result)");
        // Choose an error message template, doesn't matter which.
        result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::ToIndex_Object_Handle(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                minus_zero,
                message_template::kInvalidAtomicAccessIndex,
            )
            .ToHandleChecked(),
        );
        rt::check!(IsZero(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsZero(*result)");
    }
}

pub static ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_test_info_() {
    *ObjectTest_ObjectMethodsThatTruncateMinusZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_940a_8940a);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectMethodsThatTruncateMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                546,
            ),
            __Cr_unique_ptr_940a_8940a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_ObjectMethodsThatTruncateMinusZero_Test>>(
                    TestFactoryImpl::<ObjectTest_ObjectMethodsThatTruncateMinusZero_Test>::internal_new_ac30b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_ObjectMethodsThatTruncateMinusZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_ToUint32_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_ToUint32_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_ToUint32_Test),
    pub delete: unsafe fn(*mut ObjectTest_ToUint32_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_ToUint32_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_ToUint32_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_ToUint32_Test),
    pub Setup: unsafe fn(*mut ObjectTest_ToUint32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_ToUint32_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_ToUint32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_ToUint32_Test_vtable {
            destroy: ObjectTest_ToUint32_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_ToUint32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_ToUint32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_ToUint32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ObjectTest_ToUint32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let pos_smi = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let pos_res = Object::ToUint32_Object_DirectHandle(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            pos_smi,
        )
        .ToHandleChecked();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSmi_Tagged_Object(
                    pos_res.internal_op_deref_const_8c205().base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        572,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSmi(*pos_res)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"42.0".as_ptr(),
                c"Object::NumberValue(*pos_res)".as_ptr(),
                &42.0,
                &Object::NumberValue_Tagged_Number(pos_res.internal_op_deref_const_8c205()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let neg_smi = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-37).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let neg_res = Object::ToUint32_Object_DirectHandle(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            neg_smi,
        )
        .ToHandleChecked();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"4294967259.0".as_ptr(),
                c"Object::NumberValue(*neg_res)".as_ptr(),
                &4294967259.0,
                &Object::NumberValue_Tagged_Number(neg_res.internal_op_deref_const_8c205()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        578,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let neg_str = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"-37".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let str_res = Object::ToUint32_Object_DirectHandle(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            neg_str,
        )
        .ToHandleChecked();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"4294967259.0".as_ptr(),
                c"Object::NumberValue(*str_res)".as_ptr(),
                &4294967259.0,
                &Object::NumberValue_Tagged_Number(str_res.internal_op_deref_const_8c205()),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        583,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static ObjectTest_ToUint32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_ToUint32_Test_test_info_() {
    *ObjectTest_ToUint32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b2c);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                566,
            ),
            unique_ptr_6b2c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_ToUint32_Test>>(TestFactoryImpl::<
                    ObjectTest_ToUint32_Test,
                >::internal_new_99d64(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_ToUint32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsArrowFunction(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kArrowFunction | function_kind::kAsyncArrowFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsArrowFunction_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsArrowFunction_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsArrowFunction_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsArrowFunction_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsArrowFunction_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsArrowFunction_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsArrowFunction_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsArrowFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsArrowFunction_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_IsArrowFunction_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_IsArrowFunction_Test_vtable {
            destroy: ObjectTest_IsArrowFunction_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_IsArrowFunction_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_IsArrowFunction_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_IsArrowFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsArrowFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsArrowFunction(kind), IsArrowFunction(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsArrowFunction(kind) == IsArrowFunction(kind)");
        }
    }
}

pub static ObjectTest_IsArrowFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsArrowFunction_Test_test_info_() {
    *ObjectTest_IsArrowFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb0b);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsArrowFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                604,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                604,
            ),
            unique_ptr_fb0b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsArrowFunction_Test>>(TestFactoryImpl::<
                    ObjectTest_IsArrowFunction_Test,
                >::internal_new_4522b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsArrowFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsAsyncGeneratorFunction(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kAsyncConciseGeneratorMethod
        | function_kind::kStaticAsyncConciseGeneratorMethod
        | function_kind::kAsyncGeneratorFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsAsyncGeneratorFunction_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsAsyncGeneratorFunction_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsAsyncGeneratorFunction_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsAsyncGeneratorFunction_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsAsyncGeneratorFunction_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsAsyncGeneratorFunction_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsAsyncGeneratorFunction_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsAsyncGeneratorFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsAsyncGeneratorFunction_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsAsyncGeneratorFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsAsyncGeneratorFunction_Test_vtable {
        destroy: ObjectTest_IsAsyncGeneratorFunction_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsAsyncGeneratorFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsAsyncGeneratorFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsAsyncGeneratorFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsAsyncGeneratorFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsAsyncGeneratorFunction(kind), IsAsyncGeneratorFunction(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsAsyncGeneratorFunction(kind) == IsAsyncGeneratorFunction(kind)");
        }
    }
}

pub static ObjectTest_IsAsyncGeneratorFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsAsyncGeneratorFunction_Test_test_info_() {
    *ObjectTest_IsAsyncGeneratorFunction_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7ea0);
            string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsAsyncGeneratorFunction".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    616,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    616,
                ),
                unique_ptr_7ea0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsAsyncGeneratorFunction_Test>>(
                        TestFactoryImpl::<ObjectTest_IsAsyncGeneratorFunction_Test>::internal_new_57a21(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectTest_IsAsyncGeneratorFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsGeneratorFunction(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kConciseGeneratorMethod
        | function_kind::kStaticConciseGeneratorMethod
        | function_kind::kAsyncConciseGeneratorMethod
        | function_kind::kStaticAsyncConciseGeneratorMethod
        | function_kind::kGeneratorFunction
        | function_kind::kAsyncGeneratorFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsGeneratorFunction_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsGeneratorFunction_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsGeneratorFunction_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsGeneratorFunction_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsGeneratorFunction_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsGeneratorFunction_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsGeneratorFunction_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsGeneratorFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsGeneratorFunction_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsGeneratorFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsGeneratorFunction_Test_vtable {
        destroy: ObjectTest_IsGeneratorFunction_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsGeneratorFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsGeneratorFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsGeneratorFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsGeneratorFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsGeneratorFunction(kind), IsGeneratorFunction(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsGeneratorFunction(kind) == IsGeneratorFunction(kind)");
        }
    }
}

pub static ObjectTest_IsGeneratorFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsGeneratorFunction_Test_test_info_() {
    *ObjectTest_IsGeneratorFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a417_aa417);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsGeneratorFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                631,
            ),
            __Cr_unique_ptr_a417_aa417::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ObjectTest_IsGeneratorFunction_Test>>(TestFactoryImpl::<
                        ObjectTest_IsGeneratorFunction_Test,
                    >::internal_new_785e3(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsGeneratorFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsAsyncFunction(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kAsyncFunction
        | function_kind::kAsyncArrowFunction
        | function_kind::kAsyncConciseMethod
        | function_kind::kStaticAsyncConciseMethod
        | function_kind::kAsyncConciseGeneratorMethod
        | function_kind::kStaticAsyncConciseGeneratorMethod
        | function_kind::kAsyncGeneratorFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsAsyncFunction_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsAsyncFunction_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsAsyncFunction_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsAsyncFunction_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsAsyncFunction_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsAsyncFunction_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsAsyncFunction_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsAsyncFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsAsyncFunction_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_IsAsyncFunction_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_IsAsyncFunction_Test_vtable {
            destroy: ObjectTest_IsAsyncFunction_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_IsAsyncFunction_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_IsAsyncFunction_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_IsAsyncFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsAsyncFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsAsyncFunction(kind), IsAsyncFunction(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsAsyncFunction(kind) == IsAsyncFunction(kind)");
        }
    }
}

pub static ObjectTest_IsAsyncFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsAsyncFunction_Test_test_info_() {
    *ObjectTest_IsAsyncFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7da);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsAsyncFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                647,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                647,
            ),
            unique_ptr_c7da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsAsyncFunction_Test>>(TestFactoryImpl::<
                    ObjectTest_IsAsyncFunction_Test,
                >::internal_new_1b29b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsAsyncFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsConciseMethod(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kConciseMethod
        | function_kind::kStaticConciseMethod
        | function_kind::kConciseGeneratorMethod
        | function_kind::kStaticConciseGeneratorMethod
        | function_kind::kAsyncConciseMethod
        | function_kind::kStaticAsyncConciseMethod
        | function_kind::kAsyncConciseGeneratorMethod
        | function_kind::kStaticAsyncConciseGeneratorMethod
        | function_kind::kClassMembersInitializerFunction
        | function_kind::kClassMembersInitializerFunctionPrecededByStatic
        | function_kind::kClassStaticInitializerFunction
        | function_kind::kClassStaticInitializerFunctionPrecededByMember => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsConciseMethod_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsConciseMethod_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsConciseMethod_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsConciseMethod_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsConciseMethod_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsConciseMethod_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsConciseMethod_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsConciseMethod_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsConciseMethod_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_IsConciseMethod_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_IsConciseMethod_Test_vtable {
            destroy: ObjectTest_IsConciseMethod_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_IsConciseMethod_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_IsConciseMethod_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_IsConciseMethod_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsConciseMethod_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsConciseMethod(kind), IsConciseMethod(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsConciseMethod(kind) == IsConciseMethod(kind)");
        }
    }
}

pub static ObjectTest_IsConciseMethod_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsConciseMethod_Test_test_info_() {
    *ObjectTest_IsConciseMethod_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4c93_44c93);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsConciseMethod".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                668,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                668,
            ),
            __Cr_unique_ptr_4c93_44c93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsConciseMethod_Test>>(TestFactoryImpl::<
                    ObjectTest_IsConciseMethod_Test,
                >::internal_new_b5192(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsConciseMethod_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsAccessorFunction(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kGetterFunction
        | function_kind::kStaticGetterFunction
        | function_kind::kSetterFunction
        | function_kind::kStaticSetterFunction => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsAccessorFunction_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsAccessorFunction_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsAccessorFunction_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsAccessorFunction_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsAccessorFunction_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsAccessorFunction_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsAccessorFunction_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsAccessorFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsAccessorFunction_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsAccessorFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsAccessorFunction_Test_vtable {
        destroy: ObjectTest_IsAccessorFunction_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsAccessorFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsAccessorFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsAccessorFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsAccessorFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsAccessorFunction(kind), IsAccessorFunction(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsAccessorFunction(kind) == IsAccessorFunction(kind)");
        }
    }
}

pub static ObjectTest_IsAccessorFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsAccessorFunction_Test_test_info_() {
    *ObjectTest_IsAccessorFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3178);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsAccessorFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                681,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                681,
            ),
            unique_ptr_3178::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsAccessorFunction_Test>>(TestFactoryImpl::<
                    ObjectTest_IsAccessorFunction_Test,
                >::internal_new_c9115(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsAccessorFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsDefaultConstructor(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kDefaultBaseConstructor | function_kind::kDefaultDerivedConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsDefaultConstructor_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsDefaultConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsDefaultConstructor_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsDefaultConstructor_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsDefaultConstructor_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsDefaultConstructor_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsDefaultConstructor_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsDefaultConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsDefaultConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsDefaultConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsDefaultConstructor_Test_vtable {
        destroy: ObjectTest_IsDefaultConstructor_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsDefaultConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsDefaultConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsDefaultConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsDefaultConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsDefaultConstructor(kind), IsDefaultConstructor(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsDefaultConstructor(kind) == IsDefaultConstructor(kind)");
        }
    }
}

pub static ObjectTest_IsDefaultConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsDefaultConstructor_Test_test_info_() {
    *ObjectTest_IsDefaultConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76f1);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsDefaultConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                692,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                692,
            ),
            unique_ptr_76f1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ObjectTest_IsDefaultConstructor_Test>>(TestFactoryImpl::<
                        ObjectTest_IsDefaultConstructor_Test,
                    >::internal_new_bfde1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsDefaultConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsBaseConstructor(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kBaseConstructor | function_kind::kDefaultBaseConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsBaseConstructor_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsBaseConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsBaseConstructor_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsBaseConstructor_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsBaseConstructor_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsBaseConstructor_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsBaseConstructor_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsBaseConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsBaseConstructor_Test_VTABLE: rt::Const<
    (rt::VTable<ObjectTest_IsBaseConstructor_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsBaseConstructor_Test_vtable {
        destroy: ObjectTest_IsBaseConstructor_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsBaseConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsBaseConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsBaseConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsBaseConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsBaseConstructor(kind), IsBaseConstructor(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsBaseConstructor(kind) == IsBaseConstructor(kind)");
        }
    }
}

pub static ObjectTest_IsBaseConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsBaseConstructor_Test_test_info_() {
    *ObjectTest_IsBaseConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4d7);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsBaseConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                703,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                703,
            ),
            unique_ptr_f4d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsBaseConstructor_Test>>(TestFactoryImpl::<
                    ObjectTest_IsBaseConstructor_Test,
                >::internal_new_987a3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsBaseConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsDerivedConstructor(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kDefaultDerivedConstructor | function_kind::kDerivedConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsDerivedConstructor_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsDerivedConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsDerivedConstructor_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsDerivedConstructor_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsDerivedConstructor_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsDerivedConstructor_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsDerivedConstructor_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsDerivedConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsDerivedConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsDerivedConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsDerivedConstructor_Test_vtable {
        destroy: ObjectTest_IsDerivedConstructor_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsDerivedConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsDerivedConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsDerivedConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsDerivedConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsDerivedConstructor(kind), IsDerivedConstructor(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsDerivedConstructor(kind) == IsDerivedConstructor(kind)");
        }
    }
}

pub static ObjectTest_IsDerivedConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsDerivedConstructor_Test_test_info_() {
    *ObjectTest_IsDerivedConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6225);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsDerivedConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                714,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                714,
            ),
            unique_ptr_6225::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ObjectTest_IsDerivedConstructor_Test>>(TestFactoryImpl::<
                        ObjectTest_IsDerivedConstructor_Test,
                    >::internal_new_1f0dd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsDerivedConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsClassConstructor(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kBaseConstructor
        | function_kind::kDefaultBaseConstructor
        | function_kind::kDefaultDerivedConstructor
        | function_kind::kDerivedConstructor => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsClassConstructor_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsClassConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsClassConstructor_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsClassConstructor_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsClassConstructor_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsClassConstructor_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsClassConstructor_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsClassConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsClassConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsClassConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsClassConstructor_Test_vtable {
        destroy: ObjectTest_IsClassConstructor_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsClassConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsClassConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsClassConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsClassConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsClassConstructor(kind), IsClassConstructor(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsClassConstructor(kind) == IsClassConstructor(kind)");
        }
    }
}

pub static ObjectTest_IsClassConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsClassConstructor_Test_test_info_() {
    *ObjectTest_IsClassConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_888f);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsClassConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                727,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                727,
            ),
            unique_ptr_888f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsClassConstructor_Test>>(TestFactoryImpl::<
                    ObjectTest_IsClassConstructor_Test,
                >::internal_new_9e019(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsClassConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsConstructable(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kGetterFunction
        | function_kind::kStaticGetterFunction
        | function_kind::kSetterFunction
        | function_kind::kStaticSetterFunction
        | function_kind::kArrowFunction
        | function_kind::kAsyncArrowFunction
        | function_kind::kAsyncFunction
        | function_kind::kAsyncConciseMethod
        | function_kind::kStaticAsyncConciseMethod
        | function_kind::kAsyncConciseGeneratorMethod
        | function_kind::kStaticAsyncConciseGeneratorMethod
        | function_kind::kAsyncGeneratorFunction
        | function_kind::kGeneratorFunction
        | function_kind::kConciseGeneratorMethod
        | function_kind::kStaticConciseGeneratorMethod
        | function_kind::kConciseMethod
        | function_kind::kStaticConciseMethod
        | function_kind::kClassMembersInitializerFunction
        | function_kind::kClassMembersInitializerFunctionPrecededByStatic
        | function_kind::kClassStaticInitializerFunction
        | function_kind::kClassStaticInitializerFunctionPrecededByMember => false,
        _ => true,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsConstructable_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsConstructable_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsConstructable_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsConstructable_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsConstructable_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsConstructable_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsConstructable_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsConstructable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsConstructable_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_IsConstructable_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_IsConstructable_Test_vtable {
            destroy: ObjectTest_IsConstructable_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_IsConstructable_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_IsConstructable_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_IsConstructable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsConstructable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp = CmpEQImpl_bool_bool(FunctionKindIsConstructable(kind), IsConstructable(kind));
            rt::check!(_cmp, V8_Fatal, c"FunctionKindIsConstructable(kind) == IsConstructable(kind)");
        }
    }
}

pub static ObjectTest_IsConstructable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsConstructable_Test_test_info_() {
    *ObjectTest_IsConstructable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e575);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsConstructable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                757,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                757,
            ),
            unique_ptr_e575::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsConstructable_Test>>(TestFactoryImpl::<
                    ObjectTest_IsConstructable_Test,
                >::internal_new_c565b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsConstructable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn FunctionKindIsFunctionWithoutPrototype(kind: FunctionKind) -> bool {
    IsArrowFunction(kind) || IsConciseMethod(kind) || IsAccessorFunction(kind)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsFunctionWithoutPrototype_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_IsFunctionWithoutPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_IsFunctionWithoutPrototype_Test),
    pub delete: unsafe fn(*mut ObjectTest_IsFunctionWithoutPrototype_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_IsFunctionWithoutPrototype_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_IsFunctionWithoutPrototype_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_IsFunctionWithoutPrototype_Test),
    pub Setup: unsafe fn(*mut ObjectTest_IsFunctionWithoutPrototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_IsFunctionWithoutPrototype_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_IsFunctionWithoutPrototype_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_IsFunctionWithoutPrototype_Test_vtable {
        destroy: ObjectTest_IsFunctionWithoutPrototype_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_IsFunctionWithoutPrototype_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_IsFunctionWithoutPrototype_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_IsFunctionWithoutPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_IsFunctionWithoutPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..function_kind::kLastFunctionKind as u32 {
            let kind = i as FunctionKind;
            let _cmp =
                CmpEQImpl_bool_bool(FunctionKindIsFunctionWithoutPrototype(kind), IsFunctionWithoutPrototype(kind));
            rt::check!(
                _cmp,
                V8_Fatal,
                c"FunctionKindIsFunctionWithoutPrototype(kind) == IsFunctionWithoutPrototype(kind)"
            );
        }
    }
}

pub static ObjectTest_IsFunctionWithoutPrototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_IsFunctionWithoutPrototype_Test_test_info_() {
    *ObjectTest_IsFunctionWithoutPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd91);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsFunctionWithoutPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                763,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                763,
            ),
            unique_ptr_cd91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_IsFunctionWithoutPrototype_Test>>(
                    TestFactoryImpl::<ObjectTest_IsFunctionWithoutPrototype_Test>::internal_new_15bb9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_IsFunctionWithoutPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_ConstructorInstanceTypes_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_ConstructorInstanceTypes_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_ConstructorInstanceTypes_Test),
    pub delete: unsafe fn(*mut ObjectTest_ConstructorInstanceTypes_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_ConstructorInstanceTypes_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_ConstructorInstanceTypes_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_ConstructorInstanceTypes_Test),
    pub Setup: unsafe fn(*mut ObjectTest_ConstructorInstanceTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_ConstructorInstanceTypes_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_ConstructorInstanceTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_ConstructorInstanceTypes_Test_vtable {
        destroy: ObjectTest_ConstructorInstanceTypes_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_ConstructorInstanceTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_ConstructorInstanceTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_ConstructorInstanceTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_ConstructorInstanceTypes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        for i in 0..Context::NATIVE_CONTEXT_SLOTS as i32 {
            let value =
                Context::GetNoCell(context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context, i);
            if !IsJSFunction(value) {
                continue;
            }
            let instance_type = Map::instance_type(
                HeapObject::map(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const HeapObject,
                )
                .op_arrow(),
            );
            match i as Context_Field {
                Context::ARRAY_FUNCTION_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == JS_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::REGEXP_FUNCTION_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == JS_REG_EXP_CONSTRUCTOR_TYPE");
                }
                Context::PROMISE_FUNCTION_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == JS_PROMISE_CONSTRUCTOR_TYPE");
                }
                Context::UINT8_ARRAY_FUN_INDEX => {
                    let _cmp =
                        base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::INT8_ARRAY_FUN_INDEX => {
                    let _cmp =
                        base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::UINT16_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::INT16_ARRAY_FUN_INDEX => {
                    let _cmp =
                        base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::UINT32_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::INT32_ARRAY_FUN_INDEX => {
                    let _cmp =
                        base_CmpEQImpl_T_T_424_eb435(instance_type, instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE);
                    rt::check!(_cmp, V8_Fatal, c"instance_type == INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::BIGUINT64_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::BIGINT64_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::UINT8_CLAMPED_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::FLOAT32_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::FLOAT64_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                Context::FLOAT16_ARRAY_FUN_INDEX => {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        instance_type,
                        instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
                    );
                    rt::check!(_cmp, V8_Fatal, c"instance_type == FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE");
                }
                _ => {
                    // All the other functions must have the default instance type.
                    rt::check!(
                        IsJSFunction_InstanceType(instance_type),
                        V8_Fatal,
                        c"InstanceTypeChecker::IsJSFunction(instance_type)"
                    );
                }
            }
        }
    }
}

pub static ObjectTest_ConstructorInstanceTypes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_ConstructorInstanceTypes_Test_test_info_() {
    *ObjectTest_ConstructorInstanceTypes_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_66c4);
            string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ConstructorInstanceTypes".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    767,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                    767,
                ),
                unique_ptr_66c4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_ConstructorInstanceTypes_Test>>(
                        TestFactoryImpl::<ObjectTest_ConstructorInstanceTypes_Test>::internal_new_0246a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectTest_ConstructorInstanceTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_AddDataPropertyNameCollision_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_AddDataPropertyNameCollision_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollision_Test),
    pub delete: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollision_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollision_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollision_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollision_Test),
    pub Setup: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollision_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_AddDataPropertyNameCollision_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_AddDataPropertyNameCollision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_AddDataPropertyNameCollision_Test_vtable {
        destroy: ObjectTest_AddDataPropertyNameCollision_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_AddDataPropertyNameCollision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_AddDataPropertyNameCollision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_AddDataPropertyNameCollision_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_AddDataPropertyNameCollision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<11>(
            factory,
            c"key_string".as_ptr() as *const [i8; 11],
            allocation_type::kYoung,
        ));
        let value1 = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(0).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let value2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"corrupt".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::local!(outer_it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            outer_it,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        {
            rt::local!(inner_it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                inner_it,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                LookupIterator::OWN_SKIP_INTERCEPTOR,
            );
            rt::check!(Object::AddDataProperty(inner_it, value1, NONE, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).v8_IsJust_const_90e4f(), V8_Fatal, c"Object::AddDataProperty(&inner_it, value1, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"Object::AddDataProperty(&outer_it, value2, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/objects/object-unittest.cc".as_ptr(), 832, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::AddDataProperty(
                                    outer_it,
                                    value2,
                                    NONE,
                                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                                    store_origin::kNamed,
                                    enforce_define_semantics::kSet,
                                )
                                .v8_IsJust_const_90e4f();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        832,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static ObjectTest_AddDataPropertyNameCollision_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_AddDataPropertyNameCollision_Test_test_info_() {
    *ObjectTest_AddDataPropertyNameCollision_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_22aa);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddDataPropertyNameCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                805,
            ),
            unique_ptr_22aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_AddDataPropertyNameCollision_Test>>(
                    TestFactoryImpl::<ObjectTest_AddDataPropertyNameCollision_Test>::internal_new_51b44(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_AddDataPropertyNameCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test),
    pub delete: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test),
    pub Setup: unsafe fn(
        *mut ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_vtable {
        destroy: ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        // Create two identical maps
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"a = {'regular_prop':5};b = {'regular_prop':5};".as_ptr(),
        );
        let a = DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSObject,
        >(
            Utils::OpenHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(
                            &crate::include::v8_context::Context::Global(
                                Local::<crate::include::v8_context::Context>::op_arrow(&WithContextMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::context::<
                                    WithDefaultPlatformMixin<Test>,
                                >(
                                    this as *const WithContextMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >,
                                )),
                            ),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"a".as_ptr(),
                        )),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let b = DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSObject,
        >(
            Utils::OpenHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(
                            &crate::include::v8_context::Context::Global(
                                Local::<crate::include::v8_context::Context>::op_arrow(&WithContextMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::context::<
                                    WithDefaultPlatformMixin<Test>,
                                >(
                                    this as *const WithContextMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >,
                                )),
                            ),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"b".as_ptr(),
                        )),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        rt::check!(
            HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .op_eq::<1>(
                    HeapObject::map(b.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .base
                        .base
                ),
            V8_Fatal,
            c"a->map() == b->map()"
        );
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<15>(
            factory,
            c"corrupted_prop".as_ptr() as *const [i8; 15],
            allocation_type::kYoung,
        ));
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"corrupt".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(a),
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(a),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        // Transition `a`'s map to deprecated
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"a.corrupted_prop = 1;b.regular_prop = 5.5;".as_ptr(),
        );
        rt::check!(
            Map::is_deprecated(
                HeapObject::map(a.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow()
            ),
            V8_Fatal,
            c"a->map()->is_deprecated()"
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"Object::AddDataProperty(&it, value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/objects/object-unittest.cc".as_ptr(), 869, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Object::AddDataProperty(
                                    it,
                                    value,
                                    NONE,
                                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                                    store_origin::kNamed,
                                    enforce_define_semantics::kSet,
                                )
                                .v8_IsJust_const_90e4f();
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        869,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_test_info_() {
    *ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f05);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddDataPropertyNameCollisionDeprecatedMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                835,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                835,
            ),
            unique_ptr_4f05::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test>,
                >(TestFactoryImpl::<
                    ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test,
                >::internal_new_80a9e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_AddDataPropertyNameCollisionDeprecatedMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn v8_str(isolate: *mut Isolate, str_: *const i8) -> DirectHandle<String_> {
    DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str_,
            allocation_type::kYoung,
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_LookupIteratorWithStringLookupStartObject_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_LookupIteratorWithStringLookupStartObject_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_LookupIteratorWithStringLookupStartObject_Test),
    pub delete: unsafe fn(*mut ObjectTest_LookupIteratorWithStringLookupStartObject_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_LookupIteratorWithStringLookupStartObject_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_LookupIteratorWithStringLookupStartObject_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_LookupIteratorWithStringLookupStartObject_Test),
    pub Setup: unsafe fn(
        *mut ObjectTest_LookupIteratorWithStringLookupStartObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_LookupIteratorWithStringLookupStartObject_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_LookupIteratorWithStringLookupStartObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_LookupIteratorWithStringLookupStartObject_Test_vtable {
        destroy: ObjectTest_LookupIteratorWithStringLookupStartObject_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_LookupIteratorWithStringLookupStartObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_LookupIteratorWithStringLookupStartObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_LookupIteratorWithStringLookupStartObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_LookupIteratorWithStringLookupStartObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // Factory* factory = i_isolate()->factory();
        let ii = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let str_ = v8_str(ii, c"some boom".as_ptr());
        let length_str = v8_str(ii, c"length".as_ptr());
        // Various "abc".blah like lookups.
        rt::check!(
            !{
                rt::local!(t_1, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                    t_1,
                    ii,
                    DirectHandle::<JSAny>::new_T_669::<String_>(str_),
                    DirectHandle::<Name>::new_T_669::<String_>(v8_str(ii, c"abc".as_ptr())),
                    LookupIterator::DEFAULT,
                );
                LookupIterator::IsFound(t_1)
            },
            V8_Fatal,
            c"!LookupIterator(ii, str, v8_str(ii, \"abc\")).IsFound()"
        );
        rt::check!(
            !{
                rt::local!(t_2, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                    t_2,
                    ii,
                    DirectHandle::<JSAny>::new_T_669::<String_>(str_),
                    DirectHandle::<Name>::new_T_669::<String_>(v8_str(ii, c"-10".as_ptr())),
                    LookupIterator::DEFAULT,
                );
                LookupIterator::IsFound(t_2)
            },
            V8_Fatal,
            c"!LookupIterator(ii, str, v8_str(ii, \"-10\")).IsFound()"
        );
        {
            // Various operations with "abc".length.
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                ii,
                DirectHandle::<JSAny>::new_T_669::<String_>(str_),
                DirectHandle::<Name>::new_T_669::<String_>(length_str),
                LookupIterator::DEFAULT,
            );
            rt::check!(LookupIterator::IsFound(it), V8_Fatal, c"it.IsFound()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                9,
                Smi::ToInt(Object::GetProperty(it, false).ToHandleChecked().internal_op_deref_const_2e33d()),
            );
            rt::check!(_cmp, V8_Fatal, c"9 == Smi::ToInt(*Object::GetProperty(&it).ToHandleChecked())");
            // Try to set property using both throwing and non-throwing modes.
            let _cmp = CmpEQImpl_bool_bool(
                false,
                Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetProperty(
                    it,
                    DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())),
                    store_origin::kMaybeKeyed,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            rt::check!(Object::SetProperty(it, DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())), store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).v8_IsNothing_const_179c1(), V8_Fatal, c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            Isolate::clear_exception(ii);
        }
        {
            // Various operations with other named properties.
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                ii,
                DirectHandle::<JSAny>::new_T_669::<String_>(str_),
                DirectHandle::<Name>::new_T_669::<String_>(v8_str(ii, c"blah".as_ptr())),
                LookupIterator::DEFAULT,
            );
            rt::check!(!LookupIterator::IsFound(it), V8_Fatal, c"!it.IsFound()");
            rt::check!(
                IsUndefined(Object::GetProperty(it, false).ToHandleChecked().internal_op_deref_const_2e33d()),
                V8_Fatal,
                c"IsUndefined(*Object::GetProperty(&it).ToHandleChecked())"
            );
            // Try to set property using both throwing and non-throwing modes.
            let _cmp = CmpEQImpl_bool_bool(
                false,
                Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetProperty(
                    it,
                    DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())),
                    store_origin::kMaybeKeyed,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            rt::check!(Object::SetProperty(it, DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())), store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).v8_IsNothing_const_179c1(), V8_Fatal, c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            Isolate::clear_exception(ii);
        }
        {
            // Various operations with indexed properties.
            rt::local!(it, LookupIterator);
            LookupIterator::ctor(it, ii, DirectHandle::<JSAny>::new_T_669::<String_>(str_), 1, LookupIterator::DEFAULT);
            rt::check!(LookupIterator::IsFound(it), V8_Fatal, c"it.IsFound()");
            rt::check!(
                String_::Equals(
                    v8_str(ii, c"o".as_ptr()).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Object::GetProperty(it, false).ToHandleChecked().internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug()
                    )
                ),
                V8_Fatal,
                c"v8_str(ii, \"o\")->Equals( Cast<String>(*Object::GetProperty(&it).ToHandleChecked()))"
            );
            // Try to set property using both throwing and non-throwing modes.
            let _cmp = CmpEQImpl_bool_bool(
                false,
                Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetProperty(
                    it,
                    DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())),
                    store_origin::kMaybeKeyed,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
            rt::check!(Object::SetProperty(it, DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())), store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).v8_IsNothing_const_179c1(), V8_Fatal, c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
            Isolate::clear_exception(ii);
        }
        let mut i: usize = 0;
        while i < rt::len(ObjectTest_LookupIteratorWithStringLookupStartObject_Test_TestBody_non_existent_indices.p()) {
            {
                // Various operations with indexed properties.
                rt::local!(it, LookupIterator);
                LookupIterator::ctor(
                    it,
                    ii,
                    DirectHandle::<JSAny>::new_T_669::<String_>(str_),
                    *(ObjectTest_LookupIteratorWithStringLookupStartObject_Test_TestBody_non_existent_indices.p()
                        as *const i32)
                        .add(i) as usize,
                    LookupIterator::DEFAULT,
                );
                rt::check!(!LookupIterator::IsFound(it), V8_Fatal, c"!it.IsFound()");
                rt::check!(
                    IsUndefined(Object::GetProperty(it, false).ToHandleChecked().internal_op_deref_const_2e33d()),
                    V8_Fatal,
                    c"IsUndefined(*Object::GetProperty(&it).ToHandleChecked())"
                );
                // Try to set property using both throwing and non-throwing modes.
                let _cmp = CmpEQImpl_bool_bool(
                    false,
                    Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetProperty(
                        it,
                        DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())),
                        store_origin::kMaybeKeyed,
                        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                    )),
                );
                rt::check!(_cmp, V8_Fatal, c"false == Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kDontThrow)) .FromJust()");
                rt::check!(Object::SetProperty(it, DirectHandle::<Object>::new_T_669::<String_>(v8_str(ii, c"15".as_ptr())), store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).v8_IsNothing_const_179c1(), V8_Fatal, c"Object::SetProperty(&it, v8_str(ii, \"15\"), StoreOrigin::kMaybeKeyed, Just(kThrowOnError)) .IsNothing()");
                Isolate::clear_exception(ii);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ObjectTest_LookupIteratorWithStringLookupStartObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectTest_LookupIteratorWithStringLookupStartObject_Test_test_info_() {
    *ObjectTest_LookupIteratorWithStringLookupStartObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fcb5);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupIteratorWithStringLookupStartObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                880,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                880,
            ),
            unique_ptr_fcb5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ObjectTest_LookupIteratorWithStringLookupStartObject_Test>,
                >(TestFactoryImpl::<
                    ObjectTest_LookupIteratorWithStringLookupStartObject_Test,
                >::internal_new_3b7fa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_LookupIteratorWithStringLookupStartObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static ObjectTest_LookupIteratorWithStringLookupStartObject_Test_TestBody_non_existent_indices: rt::Const<
    [i32; 2],
> = rt::Const::new([153, (String_::kMaxLength + 1) as i32]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_JSObjectCopy_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_JSObjectCopy_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_JSObjectCopy_Test),
    pub delete: unsafe fn(*mut ObjectTest_JSObjectCopy_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_JSObjectCopy_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_JSObjectCopy_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_JSObjectCopy_Test),
    pub Setup: unsafe fn(*mut ObjectTest_JSObjectCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_JSObjectCopy_Test_VTABLE: rt::Const<(rt::VTable<ObjectTest_JSObjectCopy_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectTest_JSObjectCopy_Test_vtable {
            destroy: ObjectTest_JSObjectCopy_Test::dtor,
            delete: |p0| unsafe {
                ObjectTest_JSObjectCopy_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ObjectTest_JSObjectCopy_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectTest_JSObjectCopy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ObjectTest_JSObjectCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let constructor =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let obj = Factory::NewJSObject(
            factory,
            constructor,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let first = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"first".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ));
        let second = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"second".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ));
        let one = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
            Smi::FromInt(1),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let two = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
            Smi::FromInt(2),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        Object::SetProperty_Isolate_ptr(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
            DirectHandle::<Name>::new_T_669::<String_>(first),
            DirectHandle::<Object>::new_T_669::<Smi>(one),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        Object::SetProperty_Isolate_ptr(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
            DirectHandle::<Name>::new_T_669::<String_>(second),
            DirectHandle::<Object>::new_T_669::<Smi>(two),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        Object::SetElement(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
            0,
            DirectHandle::<Object>::new_T_669::<String_>(first),
            kDontThrow,
        )
        .Check();
        Object::SetElement(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
            1,
            DirectHandle::<Object>::new_T_669::<String_>(second),
            kDontThrow,
        )
        .Check();
        // Make the clone.
        let clone = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::CopyJSObject(
            factory,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(clone.is_identical_to::<JSObject>(obj)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        992,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"clone.is_identical_to(obj)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                0,
            )
            .ToHandleChecked(),
        );
        let mut value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                0,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        998,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                1,
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                1,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1001,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                DirectHandle::<Name>::new_T_669::<String_>(first),
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                DirectHandle::<Name>::new_T_669::<String_>(first),
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1005,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                DirectHandle::<Name>::new_T_669::<String_>(second),
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                DirectHandle::<Name>::new_T_669::<String_>(second),
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1008,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Flip the values on the clone.
        Object::SetProperty_Isolate_ptr(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
            DirectHandle::<Name>::new_T_669::<String_>(first),
            DirectHandle::<Object>::new_T_669::<Smi>(two),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        Object::SetProperty_Isolate_ptr(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
            DirectHandle::<Name>::new_T_669::<String_>(second),
            DirectHandle::<Object>::new_T_669::<Smi>(one),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        Object::SetElement(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
            0,
            DirectHandle::<Object>::new_T_669::<String_>(second),
            kDontThrow,
        )
        .Check();
        Object::SetElement(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
            1,
            DirectHandle::<Object>::new_T_669::<String_>(first),
            kDontThrow,
        )
        .Check();
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                1,
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                0,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1021,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                0,
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                1,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1024,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                DirectHandle::<Name>::new_T_669::<String_>(second),
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                DirectHandle::<Name>::new_T_669::<String_>(first),
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1028,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        value1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(obj),
                DirectHandle::<Name>::new_T_669::<String_>(first),
            )
            .ToHandleChecked(),
        );
        value2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(clone),
                DirectHandle::<Name>::new_T_669::<String_>(second),
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_Tagged_Object(
                &raw mut gtest_ar,
                c"*value1".as_ptr(),
                c"*value2".as_ptr(),
                &value1.internal_op_deref_const_1a7e3(),
                &value2.internal_op_deref_const_1a7e3(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1031,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static ObjectTest_JSObjectCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectTest_JSObjectCopy_Test_test_info_() {
    *ObjectTest_JSObjectCopy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_787f);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                971,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                971,
            ),
            unique_ptr_787f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectTest_JSObjectCopy_Test>>(TestFactoryImpl::<
                    ObjectTest_JSObjectCopy_Test,
                >::internal_new_cd440(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_JSObjectCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test),
    pub delete: unsafe fn(*mut ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test),
    pub SetUp: unsafe fn(*mut ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test),
    pub TearDown: unsafe fn(*mut ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test),
    pub TestBody: unsafe fn(*mut ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test),
    pub Setup: unsafe fn(
        *mut ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_vtable {
        destroy: ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test::dtor,
        delete: |p0| unsafe {
            ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).correctness_fuzzer_suppressions, true);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"RunJS(\"1n << (1n << 30n)\")".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_1.p(),
                                c"Fatal error with no security impact:\n# Aborting on invalid BigInt length".as_ptr(),
                            );
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    c"1n << (1n << 30n)".as_ptr(),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                        1041,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_test_info_() {
    *ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dfdd_8dfdd);
        string::ctor_0(t_1.p(), c"ObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CorrectnessFuzzerSuppressionsFatalNoSecurityImpact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                1034,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/object-unittest.cc".as_ptr(),
                1034,
            ),
            __Cr_unique_ptr_dfdd_8dfdd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test>,
                >(TestFactoryImpl::<
                    ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test,
                >::internal_new_d83b7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectTest_CorrectnessFuzzerSuppressionsFatalNoSecurityImpact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
